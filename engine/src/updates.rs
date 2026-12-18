//! Check for Updates (ADR-021 amendment, 2026-10-20): one GET of GitHub's answer for Sealwax's
//! latest release, made only when the user runs the command. It carries nothing about the user:
//! a generic User-Agent, no cookies, no query, no Referer; rustls with the platform verifier and
//! no proxy, as the sign-in's requests. Only the answer's `tag_name` is read.
//!
//! Update Now (ADR-021 amendment, 2026-12-18): the same kind of requests download the release's
//! package and its signature, only when the user presses the button; the signature is checked
//! before the package goes to `pkexec` and the package's helper
//! ([`sealwax_infrastructure::update_install`]), which checks it again as root.

use crate::api::{Event, RequestId, UpdateError, UpdateNowError, UpdateStep};
use crate::net::Trust;
use sealwax_domain::updates::{self, PACKAGE, REPOSITORY, SIGNATURE, Version};
use sealwax_infrastructure::update_install::{Installer, MAX_PACKAGE, MAX_SIGNATURE};
use std::os::unix::fs::DirBuilderExt;
use std::path::{Path, PathBuf};
use std::sync::{Mutex, PoisonError};
use std::time::Duration;
use tokio::io::AsyncWriteExt;

/// GitHub's latest release of Sealwax: drafts and pre-releases are never it.
pub fn latest_release_url() -> String {
    format!("https://api.github.com/repos/{REPOSITORY}/releases/latest")
}

const TIMEOUT: Duration = Duration::from_secs(20);
/// The largest answer read; a release's holds its notes and its files' list.
const MAX_ANSWER: usize = 512 * 1024;

#[derive(serde::Deserialize)]
struct Release {
    tag_name: String,
}

/// `url` when it is HTTPS, or plain HTTP to this computer for the tests; whether it is HTTPS.
fn checked(url: &str) -> Result<(url::Url, bool), UpdateError> {
    let url = url::Url::parse(url).map_err(|_| UpdateError::Unreadable)?;
    let loopback = match url.host() {
        Some(url::Host::Ipv4(address)) => address.is_loopback(),
        Some(url::Host::Ipv6(address)) => address.is_loopback(),
        _ => false,
    };
    let https = url.scheme() == "https";
    if !https && !(url.scheme() == "http" && loopback) {
        return Err(UpdateError::Unreadable);
    }
    Ok((url, https))
}

/// A client that sends nothing about the user. A download may take long, so it gives up only
/// when the server goes quiet.
fn client(https: bool, download: bool) -> Result<reqwest::Client, UpdateError> {
    let tls = Trust::Platform
        .client_config()
        .map_err(|_| UpdateError::Offline)?;
    let builder = reqwest::Client::builder()
        .user_agent("Sealwax")
        .https_only(https)
        .no_proxy()
        .referer(false)
        // GitHub sends a release's files from another host of its own.
        .redirect(reqwest::redirect::Policy::limited(if download {
            5
        } else {
            3
        }))
        .tls_backend_preconfigured((*tls).clone())
        .connect_timeout(TIMEOUT);
    let builder = if download {
        builder.read_timeout(TIMEOUT)
    } else {
        builder.timeout(TIMEOUT)
    };
    builder.build().map_err(|_| UpdateError::Offline)
}

/// The version of the latest release `url` names. `url` is HTTPS, or plain HTTP to this
/// computer for the tests.
pub async fn latest(url: &str) -> Result<Version, UpdateError> {
    let (url, https) = checked(url)?;
    let http = client(https, false)?;
    let mut response = http
        .get(url)
        .header(reqwest::header::ACCEPT, "application/vnd.github+json")
        .send()
        .await
        .map_err(transport)?;
    refused(response.status())?;
    let mut answer = Vec::new();
    while let Some(chunk) = response.chunk().await.map_err(transport)? {
        if answer.len() + chunk.len() > MAX_ANSWER {
            return Err(UpdateError::Unreadable);
        }
        answer.extend_from_slice(&chunk);
    }
    let release: Release = serde_json::from_slice(&answer).map_err(|_| UpdateError::Unreadable)?;
    Version::parse(&release.tag_name).ok_or(UpdateError::Unreadable)
}

/// A status that isn't the answer.
fn refused(status: reqwest::StatusCode) -> Result<(), UpdateError> {
    if status == reqwest::StatusCode::NOT_FOUND {
        return Err(UpdateError::NoRelease);
    }
    if status == reqwest::StatusCode::FORBIDDEN || status == reqwest::StatusCode::TOO_MANY_REQUESTS
    {
        return Err(UpdateError::Busy);
    }
    if !status.is_success() {
        tracing::info!(status = status.as_u16(), "GitHub didn't send the release");
        return Err(UpdateError::Unreadable);
    }
    Ok(())
}

/// Where Update Now downloads from.
#[derive(Debug, Clone)]
pub struct Sources {
    pub package: String,
    pub signature: String,
}

impl Sources {
    /// `version`'s GitHub release.
    pub fn release(version: Version) -> Self {
        Self {
            package: updates::package_url(version),
            signature: updates::signature_url(version),
        }
    }
}

/// The update that downloads, which a cancel or a newer one stops.
static DOWNLOADING: Mutex<Option<(RequestId, tokio::task::AbortHandle)>> = Mutex::new(None);
/// The update that installs: its folder stays.
static INSTALLING: Mutex<Option<RequestId>> = Mutex::new(None);

/// How often a download says how far it got.
const PROGRESS_STEP: u64 = 128 * 1024;

/// Starts `request`'s Update Now for `version`, in `folder`, on the engine's runtime.
pub fn start(
    request: RequestId,
    version: Version,
    folder: PathBuf,
    send: impl Fn(Event) + Send + Sync + 'static,
) {
    start_with(
        request,
        Sources::release(version),
        folder,
        Installer::system(),
        send,
    );
}

pub(crate) fn start_with(
    request: RequestId,
    sources: Sources,
    folder: PathBuf,
    installer: Installer,
    send: impl Fn(Event) + Send + Sync + 'static,
) {
    // Held while the task starts, so it can't untrack itself before it is tracked.
    let mut downloading = DOWNLOADING.lock().unwrap_or_else(PoisonError::into_inner);
    if let Some((_, older)) = downloading.take() {
        older.abort();
    }
    let task = tokio::spawn(async move {
        let dir = folder.join(request.to_string());
        let result = update_now(request, &sources, &folder, &dir, &installer, &send).await;
        let _ = tokio::fs::remove_dir_all(&dir).await;
        match &result {
            Ok(()) => tracing::info!("the update is installed"),
            Err(error) => tracing::info!(%error, "the update wasn't installed"),
        }
        send(Event::UpdateInstalled { request, result });
    });
    *downloading = Some((request, task.abort_handle()));
}

/// Stops `request`'s Update Now if it still downloads.
pub fn cancel(request: RequestId) {
    let mut downloading = DOWNLOADING.lock().unwrap_or_else(PoisonError::into_inner);
    if downloading.as_ref().is_some_and(|(id, _)| *id == request)
        && let Some((_, task)) = downloading.take()
    {
        task.abort();
        tracing::info!("the update was cancelled");
    }
}

async fn update_now(
    request: RequestId,
    sources: &Sources,
    folder: &Path,
    dir: &Path,
    installer: &Installer,
    send: &(impl Fn(Event) + Send + Sync),
) -> Result<(), UpdateNowError> {
    if !installer.available() {
        return Err(UpdateNowError::Unavailable);
    }
    prepare(folder, dir).await.map_err(|error| {
        tracing::warn!(%error, "the update's folder couldn't be made");
        UpdateNowError::Disk
    })?;
    let (package, signature) = (dir.join(PACKAGE), dir.join(SIGNATURE));
    download(&sources.signature, &signature, MAX_SIGNATURE, |_, _| {}).await?;
    let step = |received, total| UpdateProgress(request, received, total);
    send(step(0, None).into());
    download(
        &sources.package,
        &package,
        MAX_PACKAGE,
        |received, total| {
            send(step(received, total).into());
        },
    )
    .await?;
    let check = installer.clone();
    let (checked, signed) = (package.clone(), signature.clone());
    tokio::task::spawn_blocking(move || check.verify(&checked, &signed))
        .await
        .map_err(|_| UpdateNowError::Disk)?
        .map_err(UpdateNowError::Install)?;
    // From here on it can't be stopped: pacman mustn't be cut off.
    {
        let mut downloading = DOWNLOADING.lock().unwrap_or_else(PoisonError::into_inner);
        if downloading.as_ref().is_some_and(|(id, _)| *id == request) {
            downloading.take();
        }
        *INSTALLING.lock().unwrap_or_else(PoisonError::into_inner) = Some(request);
    }
    send(Event::UpdateProgress {
        request,
        step: UpdateStep::Installing,
    });
    let install = installer.clone();
    let installed = tokio::task::spawn_blocking(move || install.install(&package, &signature))
        .await
        .map_err(|_| UpdateNowError::Disk);
    INSTALLING
        .lock()
        .unwrap_or_else(PoisonError::into_inner)
        .take();
    installed?.map_err(UpdateNowError::Install)
}

/// A download's progress, as an event.
struct UpdateProgress(RequestId, u64, Option<u64>);

impl From<UpdateProgress> for Event {
    fn from(UpdateProgress(request, received, total): UpdateProgress) -> Event {
        Event::UpdateProgress {
            request,
            step: UpdateStep::Downloading { received, total },
        }
    }
}

/// `dir`, private and empty, in `folder`, from which earlier updates' files are removed (not
/// those of one that installs).
async fn prepare(folder: &Path, dir: &Path) -> std::io::Result<()> {
    let installing = INSTALLING
        .lock()
        .unwrap_or_else(PoisonError::into_inner)
        .map(|request| request.to_string());
    let (folder, dir) = (folder.to_owned(), dir.to_owned());
    tokio::task::spawn_blocking(move || {
        std::fs::DirBuilder::new()
            .mode(0o700)
            .recursive(true)
            .create(&folder)?;
        for entry in std::fs::read_dir(&folder)? {
            let entry = entry?;
            if installing.as_deref() != entry.file_name().to_str() {
                let path = entry.path();
                let _ = std::fs::remove_dir_all(&path).or_else(|_| std::fs::remove_file(&path));
            }
        }
        std::fs::DirBuilder::new().mode(0o700).create(&dir)
    })
    .await
    .map_err(std::io::Error::other)?
}

/// Downloads `url` to `to`, at most `limit` bytes, saying how far it got.
async fn download(
    url: &str,
    to: &Path,
    limit: u64,
    progress: impl Fn(u64, Option<u64>),
) -> Result<(), UpdateNowError> {
    let failed = UpdateNowError::Download;
    let (url, https) = checked(url).map_err(failed)?;
    let http = client(https, true).map_err(failed)?;
    let mut response = http
        .get(url)
        .header(reqwest::header::ACCEPT, "application/octet-stream")
        .send()
        .await
        .map_err(|error| failed(transport(error)))?;
    refused(response.status()).map_err(failed)?;
    let total = response.content_length();
    if total.is_some_and(|total| total > limit) {
        return Err(failed(UpdateError::Unreadable));
    }
    let disk = |error: std::io::Error| {
        tracing::warn!(%error, "the update couldn't be written");
        UpdateNowError::Disk
    };
    let mut file = tokio::fs::File::create(to).await.map_err(disk)?;
    let (mut received, mut said) = (0u64, 0u64);
    while let Some(chunk) = response
        .chunk()
        .await
        .map_err(|error| failed(transport(error)))?
    {
        received += chunk.len() as u64;
        if received > limit {
            return Err(failed(UpdateError::Unreadable));
        }
        file.write_all(&chunk).await.map_err(disk)?;
        if received - said >= PROGRESS_STEP {
            said = received;
            progress(received, total);
        }
    }
    if total.is_some_and(|total| total != received) {
        return Err(failed(UpdateError::Unreadable));
    }
    file.sync_all().await.map_err(disk)?;
    progress(received, total);
    Ok(())
}

/// A request that got no answer: a timeout, a certificate that didn't verify, or no connection.
fn transport(error: reqwest::Error) -> UpdateError {
    if error.is_timeout() {
        return UpdateError::Timeout;
    }
    let invalid = |error: &(dyn std::error::Error + 'static)| {
        matches!(
            error.downcast_ref::<rustls::Error>(),
            Some(rustls::Error::InvalidCertificate(_))
        )
    };
    let mut source = std::error::Error::source(&error);
    while let Some(inner) = source {
        let wrapped = inner
            .downcast_ref::<std::io::Error>()
            .and_then(|io| io.get_ref())
            .is_some_and(|io| invalid(io));
        if invalid(inner) || wrapped {
            return UpdateError::Certificate;
        }
        source = inner.source();
    }
    UpdateError::Offline
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::{Arc, Mutex};
    use tokio::io::{AsyncReadExt, AsyncWriteExt};
    use tokio::net::TcpListener;

    /// A server on 127.0.0.1 that answers one request with `status` and `body`, and keeps the
    /// request it read.
    async fn server(status: &'static str, body: String) -> (String, Arc<Mutex<String>>) {
        let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let url = format!(
            "http://{}/repos/{REPOSITORY}/releases/latest",
            listener.local_addr().unwrap()
        );
        let seen = Arc::new(Mutex::new(String::new()));
        let record = seen.clone();
        tokio::spawn(async move {
            let (mut stream, _) = listener.accept().await.unwrap();
            let mut request = Vec::new();
            let mut buffer = [0; 4096];
            while !request.windows(4).any(|w| w == b"\r\n\r\n") {
                let read = stream.read(&mut buffer).await.unwrap();
                if read == 0 {
                    break;
                }
                request.extend_from_slice(&buffer[..read]);
            }
            *record.lock().unwrap() = String::from_utf8_lossy(&request).into_owned();
            let answer = format!(
                "HTTP/1.1 {status}\r\nContent-Type: application/json\r\nContent-Length: {}\r\n\
                 Connection: close\r\n\r\n{body}",
                body.len()
            );
            stream.write_all(answer.as_bytes()).await.unwrap();
            stream.shutdown().await.ok();
        });
        (url, seen)
    }

    #[tokio::test]
    async fn reads_the_latest_tag_and_sends_nothing_about_the_user() {
        let body = serde_json::json!({
            "tag_name": "v0.6.0",
            "name": "Sealwax 0.6.0",
            "draft": false,
            "prerelease": false,
            "body": "Notes",
            "assets": [{"name": "sealwax-x86_64.pkg.tar.zst"}],
        })
        .to_string();
        let (url, seen) = server("200 OK", body).await;
        assert_eq!(
            latest(&url).await,
            Ok(Version {
                major: 0,
                minor: 6,
                patch: 0
            })
        );
        let request = seen.lock().unwrap().to_ascii_lowercase();
        assert!(
            request.starts_with("get /repos/pixdevsapps/sealwax/releases/latest http/1.1\r\n"),
            "{request}"
        );
        assert!(request.contains("\r\nuser-agent: sealwax\r\n"), "{request}");
        assert!(
            request.contains("\r\naccept: application/vnd.github+json\r\n"),
            "{request}"
        );
        for header in ["cookie", "referer", "authorization"] {
            assert!(!request.contains(&format!("\r\n{header}:")), "{request}");
        }
    }

    #[tokio::test]
    async fn answers_that_name_no_version() {
        let tag = |tag: &str| serde_json::json!({ "tag_name": tag }).to_string();
        for body in [
            tag("v0.6.0; rm -rf ~"),
            tag("nightly"),
            "{}".to_owned(),
            "not json".to_owned(),
        ] {
            let (url, _) = server("200 OK", body.clone()).await;
            assert_eq!(latest(&url).await, Err(UpdateError::Unreadable), "{body}");
        }
        let (url, _) = server("200 OK", " ".repeat(MAX_ANSWER + 1)).await;
        assert_eq!(latest(&url).await, Err(UpdateError::Unreadable));
    }

    #[tokio::test]
    async fn refusals() {
        for (status, error) in [
            ("404 Not Found", UpdateError::NoRelease),
            ("403 Forbidden", UpdateError::Busy),
            ("429 Too Many Requests", UpdateError::Busy),
            ("500 Internal Server Error", UpdateError::Unreadable),
        ] {
            let (url, _) = server(status, "{}".to_owned()).await;
            assert_eq!(latest(&url).await, Err(error), "{status}");
        }
    }

    #[tokio::test]
    async fn nothing_listening() {
        let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let url = format!("http://{}/", listener.local_addr().unwrap());
        drop(listener);
        assert_eq!(latest(&url).await, Err(UpdateError::Offline));
    }

    /// The real answer: `cargo test -p sealwax-engine updates::tests::github -- --ignored`.
    #[tokio::test]
    #[ignore = "reaches api.github.com"]
    async fn github() {
        let latest = latest(&latest_release_url()).await.unwrap();
        println!("the latest release is {latest}");
    }

    /// A server on 127.0.0.1 that answers each request by its path: `(path, head, body)`, the
    /// head being the status and any headers of its own. A body of `None` sends the head and
    /// then nothing, forever. Other paths get 404.
    async fn files(routes: Vec<(&'static str, String, Option<Vec<u8>>)>) -> String {
        let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let base = format!("http://{}", listener.local_addr().unwrap());
        let routes = Arc::new(routes);
        tokio::spawn(async move {
            loop {
                let Ok((mut stream, _)) = listener.accept().await else {
                    return;
                };
                let routes = routes.clone();
                tokio::spawn(async move {
                    let mut request = Vec::new();
                    let mut buffer = [0; 4096];
                    while !request.windows(4).any(|w| w == b"\r\n\r\n") {
                        match stream.read(&mut buffer).await {
                            Ok(0) | Err(_) => return,
                            Ok(read) => request.extend_from_slice(&buffer[..read]),
                        }
                    }
                    let line = String::from_utf8_lossy(&request).into_owned();
                    let path = line.split(' ').nth(1).unwrap_or("").to_owned();
                    let route = routes.iter().find(|(name, _, _)| *name == path);
                    let (head, body) = match route {
                        Some((_, head, body)) => (head.clone(), body.clone()),
                        None => ("404 Not Found".to_owned(), Some(Vec::new())),
                    };
                    let length = body.as_ref().map_or(1 << 20, Vec::len);
                    let answer = format!(
                        "HTTP/1.1 {head}\r\nContent-Length: {length}\r\nConnection: close\r\n\r\n"
                    );
                    if stream.write_all(answer.as_bytes()).await.is_err() {
                        return;
                    }
                    match body {
                        Some(body) => {
                            let _ = stream.write_all(&body).await;
                            stream.shutdown().await.ok();
                        }
                        None => tokio::time::sleep(Duration::from_secs(3600)).await,
                    }
                });
            }
        });
        base
    }

    fn ok() -> String {
        "200 OK".to_owned()
    }

    #[tokio::test]
    async fn a_download_is_kept_and_says_how_far_it_got() {
        let body = vec![7u8; 300 * 1024];
        let base = files(vec![
            ("/package", ok(), Some(body.clone())),
            (
                "/moved",
                "302 Found\r\nLocation: /package".to_owned(),
                Some(Vec::new()),
            ),
        ])
        .await;
        let dir = tempfile::tempdir().unwrap();
        let to = dir.path().join("package");
        let said = Mutex::new(Vec::new());
        let progress = |received, total| said.lock().unwrap().push((received, total));
        download(&format!("{base}/package"), &to, MAX_PACKAGE, progress)
            .await
            .unwrap();
        assert_eq!(std::fs::read(&to).unwrap(), body);
        let said = said.into_inner().unwrap();
        let length = body.len() as u64;
        assert_eq!(said.last(), Some(&(length, Some(length))));
        assert!(said.len() >= 2, "{said:?}");
        assert!(
            said.windows(2).all(|pair| pair[0].0 <= pair[1].0),
            "{said:?}"
        );
        std::fs::remove_file(&to).unwrap();
        download(&format!("{base}/moved"), &to, MAX_PACKAGE, |_, _| {})
            .await
            .unwrap();
        assert_eq!(
            std::fs::read(&to).unwrap(),
            body,
            "the redirect is followed"
        );
    }

    #[tokio::test]
    async fn a_download_that_isnt_the_file() {
        let base = files(vec![
            ("/large", ok(), Some(vec![0; 2048])),
            (
                "/busy",
                "429 Too Many Requests".to_owned(),
                Some(Vec::new()),
            ),
            (
                "/broken",
                "500 Internal Server Error".to_owned(),
                Some(Vec::new()),
            ),
        ])
        .await;
        let dir = tempfile::tempdir().unwrap();
        let to = dir.path().join("file");
        for (path, limit, error) in [
            ("/large", 1024, UpdateError::Unreadable),
            ("/missing", MAX_PACKAGE, UpdateError::NoRelease),
            ("/busy", MAX_PACKAGE, UpdateError::Busy),
            ("/broken", MAX_PACKAGE, UpdateError::Unreadable),
        ] {
            assert_eq!(
                download(&format!("{base}{path}"), &to, limit, |_, _| {}).await,
                Err(UpdateNowError::Download(error)),
                "{path}"
            );
        }
        assert_eq!(
            download(
                "http://github.com/PixDevsApps/sealwax/releases/download/v1.0.0/x",
                &to,
                MAX_PACKAGE,
                |_, _| {}
            )
            .await,
            Err(UpdateNowError::Download(UpdateError::Unreadable)),
            "plain HTTP to another computer"
        );
    }

    /// Stand-ins for the installed package's helper, polkit's pkexec and gpgv, in `dir`;
    /// pkexec writes what it was given to `dir/pkexec-ran` and exits with `pkexec`.
    fn installer(dir: &Path, gpgv: i32, pkexec: i32) -> Installer {
        use std::os::unix::fs::PermissionsExt;
        let script = |name: &str, body: String| {
            let path = dir.join(name);
            std::fs::write(&path, format!("#!/bin/sh\n{body}\n")).unwrap();
            std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o755)).unwrap();
            path
        };
        let keyring = dir.join("release-key.gpg");
        std::fs::write(&keyring, b"key").unwrap();
        let ran = dir.join("pkexec-ran");
        Installer {
            program: sealwax_infrastructure::update_install::running_program().unwrap(),
            helper: script("install-update", "exit 0".to_owned()),
            keyring,
            pkexec: script(
                "pkexec",
                format!(
                    "for f in \"$3\" \"$4\"; do test -s \"$f\" || exit 9; done\n\
                     echo \"$@\" > '{}'\nexit {pkexec}",
                    ran.display()
                ),
            ),
            gpgv: script(
                "gpgv",
                format!("echo '[GNUPG:] VALIDSIG ABCD'\nexit {gpgv}"),
            ),
        }
    }

    async fn release() -> Sources {
        let base = files(vec![
            ("/package", ok(), Some(vec![1; 200 * 1024])),
            ("/signature", ok(), Some(vec![2; 300])),
        ])
        .await;
        Sources {
            package: format!("{base}/package"),
            signature: format!("{base}/signature"),
        }
    }

    #[tokio::test]
    async fn update_now_downloads_checks_and_installs() {
        let sources = release().await;
        let scripts = tempfile::tempdir().unwrap();
        let cache = tempfile::tempdir().unwrap();
        let folder = cache.path().join("update");
        std::fs::create_dir_all(folder.join("earlier")).unwrap();
        let dir = folder.join("7");
        let events = Mutex::new(Vec::new());
        let send = |event: Event| events.lock().unwrap().push(event);
        let installer = installer(scripts.path(), 0, 0);
        assert_eq!(
            update_now(7, &sources, &folder, &dir, &installer, &send).await,
            Ok(())
        );
        let ran = std::fs::read_to_string(scripts.path().join("pkexec-ran")).unwrap();
        assert_eq!(
            ran.trim(),
            format!(
                "--disable-internal-agent {} {} {}",
                installer.helper.display(),
                dir.join(PACKAGE).display(),
                dir.join(SIGNATURE).display()
            )
        );
        assert!(
            !folder.join("earlier").exists(),
            "an earlier update's files stay"
        );
        let steps: Vec<_> = events
            .into_inner()
            .unwrap()
            .into_iter()
            .map(|event| match event {
                Event::UpdateProgress { request: 7, step } => step,
                other => panic!("{other:?}"),
            })
            .collect();
        assert_eq!(
            steps.first(),
            Some(&UpdateStep::Downloading {
                received: 0,
                total: None
            })
        );
        assert_eq!(steps.last(), Some(&UpdateStep::Installing));
        assert!(steps.contains(&UpdateStep::Downloading {
            received: 200 * 1024,
            total: Some(200 * 1024)
        }));
    }

    #[tokio::test]
    async fn update_now_asks_for_no_password_for_what_doesnt_verify() {
        use sealwax_infrastructure::update_install::InstallError;
        let sources = release().await;
        let scripts = tempfile::tempdir().unwrap();
        let cache = tempfile::tempdir().unwrap();
        let folder = cache.path().join("update");
        let send = |_: Event| {};
        let unsigned = installer(scripts.path(), 1, 0);
        assert_eq!(
            update_now(1, &sources, &folder, &folder.join("1"), &unsigned, &send).await,
            Err(UpdateNowError::Install(InstallError::Unverified))
        );
        assert!(!scripts.path().join("pkexec-ran").exists());
        let dismissed = installer(scripts.path(), 0, 126);
        assert_eq!(
            update_now(2, &sources, &folder, &folder.join("2"), &dismissed, &send).await,
            Err(UpdateNowError::Install(InstallError::Dismissed))
        );
        let mut elsewhere = installer(scripts.path(), 0, 0);
        elsewhere.program = sealwax_infrastructure::update_install::PROGRAM.into();
        assert_eq!(
            update_now(3, &sources, &folder, &folder.join("3"), &elsewhere, &send).await,
            Err(UpdateNowError::Unavailable)
        );
        let missing = Sources {
            package: format!("{}-missing", sources.package),
            ..sources
        };
        let installer = installer(scripts.path(), 0, 0);
        assert_eq!(
            update_now(4, &missing, &folder, &folder.join("4"), &installer, &send).await,
            Err(UpdateNowError::Download(UpdateError::NoRelease))
        );
    }

    #[tokio::test(flavor = "multi_thread")]
    async fn a_cancel_stops_the_download_without_an_answer() {
        let base = files(vec![
            ("/package", ok(), None),
            ("/signature", ok(), Some(vec![2; 300])),
        ])
        .await;
        let sources = Sources {
            package: format!("{base}/package"),
            signature: format!("{base}/signature"),
        };
        let scripts = tempfile::tempdir().unwrap();
        let cache = tempfile::tempdir().unwrap();
        let (sender, events) = async_channel::unbounded();
        start_with(
            41,
            sources,
            cache.path().join("update"),
            installer(scripts.path(), 0, 0),
            move |event| {
                let _ = sender.try_send(event);
            },
        );
        let first = tokio::time::timeout(Duration::from_secs(10), events.recv())
            .await
            .unwrap()
            .unwrap();
        assert!(
            matches!(first, Event::UpdateProgress { request: 41, .. }),
            "{first:?}"
        );
        cancel(40);
        cancel(41);
        let more = tokio::time::timeout(Duration::from_millis(500), events.recv()).await;
        assert!(
            matches!(more, Err(_) | Ok(Err(_))),
            "an answer came after the cancel: {more:?}"
        );
        assert!(!scripts.path().join("pkexec-ran").exists());
    }

    /// A real release file, through GitHub's redirect to its file host:
    /// `cargo test -p sealwax-engine updates::tests::github_file -- --ignored`.
    #[tokio::test]
    #[ignore = "reaches github.com"]
    async fn github_file() {
        let dir = tempfile::tempdir().unwrap();
        let to = dir.path().join("SHA256SUMS");
        let url = format!("https://github.com/{REPOSITORY}/releases/download/v1.9.1/SHA256SUMS");
        download(&url, &to, MAX_SIGNATURE, |_, _| {}).await.unwrap();
        let sums = std::fs::read_to_string(&to).unwrap();
        assert!(sums.contains(PACKAGE), "{sums}");
    }

    #[tokio::test]
    async fn only_https_or_this_computer() {
        for url in [
            "http://api.github.com/repos/PixDevsApps/sealwax/releases/latest",
            "ftp://127.0.0.1/",
            "not a url",
        ] {
            assert_eq!(latest(url).await, Err(UpdateError::Unreadable), "{url}");
        }
        assert_eq!(
            latest_release_url(),
            "https://api.github.com/repos/PixDevsApps/sealwax/releases/latest"
        );
    }
}
