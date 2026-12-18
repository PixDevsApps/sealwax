//! Local I/O with std only: store, blobs, configuration, Omarchy readers, logging.
//! No network, no tokio, no GTK.

#![warn(clippy::unwrap_used)]

pub mod accounts;
pub mod backup;
pub mod blobs;
pub mod cancel;
pub mod children;
#[cfg(any(test, feature = "fuzz"))]
#[doc(hidden)]
pub mod fuzz;
pub mod ingest;
pub mod layout;
pub mod logging;
#[cfg(feature = "test-support")]
pub mod loopback;
pub mod omarchy;
pub mod pgp;
pub mod rules;
pub mod sandbox;
pub mod settings_files;
pub mod signatures;
pub mod store;
pub mod unread;
pub mod update_install;
pub mod xdg;
