//! TCP and TLS for the engine's connections. Certificates are verified with rustls and the
//! platform verifier; a testbed CA is trusted through its own constructor that trusts exactly
//! that CA, never by weakening verification (SECURITY.md, Transport). A server on this computer
//! can instead be trusted with one pinned certificate (`pinned`; issue #9, Proton Mail Bridge).

use futures_util::stream::{FuturesUnordered, StreamExt};
use rustls::crypto::CryptoProvider;
use rustls::{ClientConfig, RootCertStore};
use rustls_pki_types::pem::PemObject;
use rustls_pki_types::{CertificateDer, ServerName};
use rustls_platform_verifier::BuilderVerifierExt;
use sealwax_domain::account::{Endpoint, LoginFailure};
use socket2::{SockRef, TcpKeepalive};
use std::collections::VecDeque;
use std::io;
use std::net::SocketAddr;
use std::path::PathBuf;
use std::sync::Arc;
use std::time::Duration;
use tokio::net::TcpStream;
use tokio_rustls::TlsConnector;
use tokio_rustls::client::TlsStream;

mod pinned;
#[cfg(test)]
pub(crate) mod testing;

pub use pinned::{fingerprint, read_certificate};
pub(crate) use pinned::{loopback_peer, pinned_config};

/// Idle time before the first keepalive probe, and the time between probes.
const KEEPALIVE_IDLE: Duration = Duration::from_secs(60);
const KEEPALIVE_INTERVAL: Duration = Duration::from_secs(15);
const KEEPALIVE_RETRIES: u32 = 4;

/// How long a connection attempt to one of a host's addresses goes on alone before the next
/// starts beside it (RFC 8305's Connection Attempt Delay).
const ATTEMPT_DELAY: Duration = Duration::from_millis(250);

/// Which certificates a connection trusts.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Trust {
    /// The system trust store through rustls-platform-verifier: the only choice of release
    /// builds.
    Platform,
    /// Exactly the certificates in this PEM file and nothing else (the testbed CA).
    Roots(PathBuf),
}

#[derive(Debug, thiserror::Error)]
pub enum TrustError {
    #[error("the CA file could not be read")]
    Read(#[source] io::Error),
    #[error("the CA file holds no usable certificate")]
    Certificates,
    #[error("TLS setup: {0}")]
    Tls(#[from] rustls::Error),
}

/// The one TLS crypto provider every connection uses (ADR-034): aws-lc-rs with rustls's default
/// groups and suites, the hybrid post-quantum key exchange X25519MLKEM768 first. Its X25519 half
/// goes in the same hello, so a server without the hybrid answers with X25519 in the same round
/// trip. rustls 0.23.48 put P-384 before X25519; Sealwax keeps X25519 next, as 1.6.6 had it,
/// since servers that take the first of the client's groups would otherwise ask again for P-384
/// (one more round trip; GMX and IONOS do, measured 2026-12-04).
pub fn provider() -> Arc<CryptoProvider> {
    use rustls::crypto::aws_lc_rs::{default_provider, kx_group};
    let mut provider = default_provider();
    provider.kx_groups = vec![
        kx_group::X25519MLKEM768,
        kx_group::X25519,
        kx_group::SECP384R1,
        kx_group::SECP256R1,
    ];
    Arc::new(provider)
}

/// Makes `provider()` the process's default. lettre's STARTTLS builds its own rustls
/// configuration from the default when one is installed (and from aws-lc-rs's own order when
/// not), so this runs before lettre's first; every other configuration names `provider()`.
pub(crate) fn install_default_provider() {
    static ONCE: std::sync::Once = std::sync::Once::new();
    ONCE.call_once(|| {
        // Err only when a default is already installed; nothing else in Sealwax installs one.
        let _ = CryptoProvider::install_default((*provider()).clone());
    });
}

impl Trust {
    /// The rustls configuration of IMAP connections.
    pub fn client_config(&self) -> Result<Arc<ClientConfig>, TrustError> {
        let builder = ClientConfig::builder_with_provider(provider())
            .with_safe_default_protocol_versions()?;
        let config = match self.root_pem()? {
            None => builder.with_platform_verifier()?.with_no_client_auth(),
            Some(pem) => builder
                .with_root_certificates(roots(&pem)?)
                .with_no_client_auth(),
        };
        Ok(Arc::new(config))
    }

    /// The PEM text of `Roots` (also for lettre's own TLS setup); `None` for `Platform`.
    pub(crate) fn root_pem(&self) -> Result<Option<Vec<u8>>, TrustError> {
        match self {
            Trust::Platform => Ok(None),
            Trust::Roots(path) => std::fs::read(path).map(Some).map_err(TrustError::Read),
        }
    }
}

fn roots(pem: &[u8]) -> Result<RootCertStore, TrustError> {
    let mut roots = RootCertStore::empty();
    for cert in CertificateDer::pem_slice_iter(pem) {
        roots
            .add(cert.map_err(|_| TrustError::Certificates)?)
            .map_err(|_| TrustError::Certificates)?;
    }
    if roots.is_empty() {
        return Err(TrustError::Certificates);
    }
    Ok(roots)
}

/// Why a connection couldn't be made. Displays never include server text or names.
#[derive(Debug, thiserror::Error)]
pub enum ConnectError {
    #[error("the host name did not resolve")]
    Resolve(#[source] io::Error),
    #[error("the host refused or could not be reached")]
    Connect(#[source] io::Error),
    #[error("the connection timed out")]
    Timeout,
    #[error("the TLS handshake failed")]
    Tls(#[source] io::Error),
    #[error("the host name is not valid for TLS")]
    ServerName,
    /// A server with a pinned certificate answered from an address that isn't this computer's.
    #[error("the pinned server is not on this computer")]
    NotLoopback,
}

impl ConnectError {
    pub fn failure(&self) -> LoginFailure {
        match self {
            ConnectError::Resolve(_) | ConnectError::Connect(_) => LoginFailure::Unreachable,
            ConnectError::Timeout => LoginFailure::Timeout,
            ConnectError::Tls(error) => tls_failure(error),
            ConnectError::ServerName => LoginFailure::Other,
            ConnectError::NotLoopback => LoginFailure::Certificate,
        }
    }
}

/// A failed handshake: a certificate that didn't verify, or no TLS at all.
pub(crate) fn tls_failure(error: &io::Error) -> LoginFailure {
    match error
        .get_ref()
        .and_then(|inner| inner.downcast_ref::<rustls::Error>())
    {
        Some(rustls::Error::InvalidCertificate(_)) => LoginFailure::Certificate,
        _ if error.kind() == io::ErrorKind::TimedOut => LoginFailure::Timeout,
        _ => LoginFailure::NoTls,
    }
}

/// Resolves `host` and connects to the first address that answers, within `timeout`, with TCP
/// keepalive on and Nagle off.
pub(crate) async fn tcp(
    host: &str,
    port: u16,
    timeout: Duration,
) -> Result<TcpStream, ConnectError> {
    tokio::time::timeout(timeout, async {
        let addresses: Vec<_> = tokio::net::lookup_host((host, port))
            .await
            .map_err(ConnectError::Resolve)?
            .collect();
        let stream = first_to_answer(addresses)
            .await
            .map_err(ConnectError::Connect)?;
        keepalive(&stream).map_err(ConnectError::Connect)?;
        stream.set_nodelay(true).map_err(ConnectError::Connect)?;
        Ok(stream)
    })
    .await
    .map_err(|_| ConnectError::Timeout)?
}

/// Connects to `addresses` in a staggered race (RFC 8305, Happy Eyeballs): the address families
/// take turns, and the next address is tried as soon as an attempt fails, or after
/// [`ATTEMPT_DELAY`] while the earlier attempts go on. An address that never answers, as through
/// a broken IPv6 route, then holds up the others by a quarter second instead of the whole
/// timeout. The first connection made wins and the other attempts are dropped.
async fn first_to_answer(addresses: Vec<SocketAddr>) -> io::Result<TcpStream> {
    let mut queue = interleaved(addresses);
    let mut attempts = FuturesUnordered::new();
    let mut last = None;
    loop {
        if attempts.is_empty() {
            let Some(address) = queue.pop_front() else {
                return Err(
                    last.unwrap_or_else(|| io::Error::new(io::ErrorKind::NotFound, "no address"))
                );
            };
            attempts.push(TcpStream::connect(address));
        }
        tokio::select! {
            Some(result) = attempts.next() => match result {
                Ok(stream) => return Ok(stream),
                Err(error) => {
                    last = Some(error);
                    attempts.extend(queue.pop_front().map(TcpStream::connect));
                }
            },
            () = tokio::time::sleep(ATTEMPT_DELAY), if !queue.is_empty() => {
                attempts.extend(queue.pop_front().map(TcpStream::connect));
            }
        }
    }
}

/// `addresses` in the resolver's order (RFC 6724), the two families taking turns from the
/// first address's (RFC 8305, section 4).
fn interleaved(addresses: Vec<SocketAddr>) -> VecDeque<SocketAddr> {
    let first_v6 = addresses.first().is_some_and(SocketAddr::is_ipv6);
    let (mut first, mut second): (VecDeque<_>, VecDeque<_>) = addresses
        .into_iter()
        .partition(|address| address.is_ipv6() == first_v6);
    let mut order = VecDeque::with_capacity(first.len() + second.len());
    while !first.is_empty() || !second.is_empty() {
        order.extend(first.pop_front());
        order.extend(second.pop_front());
    }
    order
}

fn keepalive(stream: &TcpStream) -> io::Result<()> {
    let keepalive = TcpKeepalive::new()
        .with_time(KEEPALIVE_IDLE)
        .with_interval(KEEPALIVE_INTERVAL)
        .with_retries(KEEPALIVE_RETRIES);
    SockRef::from(stream).set_tcp_keepalive(&keepalive)
}

/// The TLS handshake on `tcp`, verifying the certificate against the endpoint's host with
/// `config`; a server with a pinned certificate ([`Endpoint::pinned`]) must be on this computer
/// and show exactly that certificate.
pub(crate) async fn tls(
    tcp: TcpStream,
    config: Arc<ClientConfig>,
    endpoint: &Endpoint,
    timeout: Duration,
) -> Result<TlsStream<TcpStream>, ConnectError> {
    let config = match endpoint.pinned() {
        Some(pin) => {
            loopback_peer(&tcp)?;
            pinned_config(pin)?
        }
        None => config,
    };
    let name = ServerName::try_from(endpoint.host.clone()).map_err(|_| ConnectError::ServerName)?;
    tokio::time::timeout(timeout, TlsConnector::from(config).connect(name, tcp))
        .await
        .map_err(|_| ConnectError::Timeout)?
        .map_err(ConnectError::Tls)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_provider_prefers_post_quantum_key_exchange() {
        use rustls::NamedGroup;
        let names = |provider: &CryptoProvider| -> Vec<NamedGroup> {
            provider.kx_groups.iter().map(|g| g.name()).collect()
        };
        let groups = names(&provider());
        assert_eq!(
            groups,
            [
                NamedGroup::X25519MLKEM768,
                NamedGroup::X25519,
                NamedGroup::secp384r1,
                NamedGroup::secp256r1
            ]
        );
        // The same groups as rustls's default, in Sealwax's order.
        let mut ours = groups.clone();
        let mut upstream = names(&rustls::crypto::aws_lc_rs::default_provider());
        ours.sort_by_key(|g| u16::from(*g));
        upstream.sort_by_key(|g| u16::from(*g));
        assert_eq!(ours, upstream);
        // lettre's STARTTLS takes the process default.
        install_default_provider();
        let default = CryptoProvider::get_default().unwrap();
        assert_eq!(names(default), groups);
    }

    /// Handshakes with an in-process server: `server` picks the server's key exchange groups.
    async fn handshake(server: Arc<rustls::crypto::CryptoProvider>) -> rustls::ClientConnection {
        let ca = testing::test_ca_with(server);
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let address = listener.local_addr().unwrap();
        let acceptor = tokio_rustls::TlsAcceptor::from(ca.server.clone());
        let served = tokio::spawn(async move {
            let (tcp, _) = listener.accept().await.unwrap();
            acceptor.accept(tcp).await.unwrap();
        });
        let tcp = TcpStream::connect(address).await.unwrap();
        let name = ServerName::try_from("127.0.0.1").unwrap();
        let tls = TlsConnector::from(ca.trust.client_config().unwrap())
            .connect(name, tcp)
            .await
            .unwrap();
        served.await.unwrap();
        tls.into_inner().1
    }

    #[tokio::test]
    async fn a_server_with_post_quantum_key_exchange_gets_it() {
        let client = handshake(provider()).await;
        let group = client.negotiated_key_exchange_group().unwrap().name();
        assert_eq!(group, rustls::NamedGroup::X25519MLKEM768);
        assert_eq!(client.handshake_kind(), Some(rustls::HandshakeKind::Full));
    }

    /// The server's provider with only `groups`, as a server without post-quantum key exchange.
    fn server_with(groups: &[rustls::NamedGroup]) -> Arc<rustls::crypto::CryptoProvider> {
        let mut server = (*provider()).clone();
        server
            .kx_groups
            .retain(|group| groups.contains(&group.name()));
        Arc::new(server)
    }

    #[tokio::test]
    async fn a_server_without_it_takes_x25519_in_the_same_round_trip() {
        use rustls::NamedGroup;
        let client = handshake(server_with(&[NamedGroup::X25519, NamedGroup::secp256r1])).await;
        let group = client.negotiated_key_exchange_group().unwrap().name();
        assert_eq!(group, NamedGroup::X25519);
        // No HelloRetryRequest: the X25519 share went beside the hybrid one.
        assert_eq!(client.handshake_kind(), Some(rustls::HandshakeKind::Full));
    }

    #[tokio::test]
    async fn a_server_with_p256_only_still_connects() {
        use rustls::NamedGroup;
        let client = handshake(server_with(&[NamedGroup::secp256r1])).await;
        let group = client.negotiated_key_exchange_group().unwrap().name();
        assert_eq!(group, NamedGroup::secp256r1);
        assert_eq!(
            client.handshake_kind(),
            Some(rustls::HandshakeKind::FullWithHelloRetryRequest)
        );
    }

    #[test]
    fn the_platform_verifier_builds() {
        Trust::Platform.client_config().unwrap();
    }

    #[test]
    fn roots_need_a_certificate() {
        assert!(matches!(roots(b""), Err(TrustError::Certificates)));
        let missing = Trust::Roots("/nonexistent/ca.pem".into());
        assert!(matches!(missing.client_config(), Err(TrustError::Read(_))));
    }

    #[test]
    fn handshake_errors_are_classified() {
        let certificate = io::Error::new(
            io::ErrorKind::InvalidData,
            rustls::Error::InvalidCertificate(rustls::CertificateError::UnknownIssuer),
        );
        assert_eq!(tls_failure(&certificate), LoginFailure::Certificate);
        let plaintext = io::Error::new(
            io::ErrorKind::InvalidData,
            rustls::Error::InvalidMessage(rustls::InvalidMessage::InvalidContentType),
        );
        assert_eq!(tls_failure(&plaintext), LoginFailure::NoTls);
        assert_eq!(
            ConnectError::Resolve(io::Error::other("x")).failure(),
            LoginFailure::Unreachable
        );
        assert_eq!(ConnectError::Timeout.failure(), LoginFailure::Timeout);
    }

    /// A listener whose accept queue is full and never drained: the kernel drops new SYNs, so a
    /// connect to it hangs as one through a route that drops packets does.
    struct Unanswering {
        listener: tokio::net::TcpListener,
        _queued: Vec<TcpStream>,
    }

    async fn unanswering() -> Unanswering {
        let socket = tokio::net::TcpSocket::new_v4().unwrap();
        socket.bind("127.0.0.1:0".parse().unwrap()).unwrap();
        let listener = socket.listen(0).unwrap();
        let address = listener.local_addr().unwrap();
        let mut queued = Vec::new();
        while let Ok(Ok(stream)) =
            tokio::time::timeout(Duration::from_millis(200), TcpStream::connect(address)).await
        {
            queued.push(stream);
            assert!(queued.len() < 8, "the accept queue doesn't fill");
        }
        Unanswering {
            listener,
            _queued: queued,
        }
    }

    #[test]
    fn the_families_take_turns() {
        let address = |text: &str| text.parse::<SocketAddr>().unwrap();
        let (v6a, v6b, v6c) = (
            address("[2001:db8::1]:993"),
            address("[2001:db8::2]:993"),
            address("[2001:db8::3]:993"),
        );
        let (v4a, v4b) = (address("192.0.2.1:993"), address("192.0.2.2:993"));
        assert_eq!(
            interleaved(vec![v6a, v6b, v6c, v4a, v4b]),
            [v6a, v4a, v6b, v4b, v6c]
        );
        assert_eq!(interleaved(vec![v4a, v6a, v4b]), [v4a, v6a, v4b]);
        assert_eq!(interleaved(vec![v4a, v4b]), [v4a, v4b]);
        assert!(interleaved(Vec::new()).is_empty());
    }

    #[tokio::test]
    async fn an_address_that_never_answers_doesnt_hold_up_the_next() {
        let refused = {
            let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
            listener.local_addr().unwrap()
        };
        let silent = unanswering().await;
        let live = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        let addresses = vec![
            refused,
            silent.listener.local_addr().unwrap(),
            live.local_addr().unwrap(),
        ];
        let stream = tokio::time::timeout(Duration::from_secs(5), first_to_answer(addresses))
            .await
            .expect("the live address answers within the limit")
            .unwrap();
        assert_eq!(stream.peer_addr().unwrap(), live.local_addr().unwrap());
    }

    #[tokio::test]
    async fn a_closed_port_is_unreachable() {
        let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        let port = listener.local_addr().unwrap().port();
        drop(listener);
        let error = tcp("127.0.0.1", port, Duration::from_secs(5))
            .await
            .unwrap_err();
        assert_eq!(error.failure(), LoginFailure::Unreachable);
    }
}
