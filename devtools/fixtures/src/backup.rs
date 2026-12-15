//! `export-backup`: a backup of a fictional store (ADR-036), timed and read back whole.
//! `restore-backup`: one rebuilt as a restore does it, timed, and
//! removed again or moved into place.

use crate::stats::ms;
use anyhow::{Context, Result, bail};
use sealwax_infrastructure::backup::archive::ArchiveReader;
use sealwax_infrastructure::backup::export::{self, ExportError, Progress, Request};
use sealwax_infrastructure::backup::place;
use sealwax_infrastructure::backup::restore::{self, RestoreError};
use sealwax_infrastructure::backup::seal::{self, Passphrase};
use sealwax_infrastructure::blobs::BlobStore;
use sealwax_infrastructure::cancel::Cancel;
use sealwax_infrastructure::store::SCHEMA_VERSION;
use sealwax_infrastructure::xdg::SealwaxDirs;
use std::fs::File;
use std::io::BufReader;
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

/// Backs up the store in `root` (`SealwaxDirs::under`) to `out`. With `cancel_after` it cancels
/// after that time instead and says how long the export took to stop.
pub fn export_backup(
    root: &Path,
    out: PathBuf,
    passphrase: &str,
    cancel_after: Option<Duration>,
) -> Result<()> {
    let dirs = SealwaxDirs::under(root);
    let passphrase = Passphrase::new(passphrase.to_owned());
    let request = Request {
        blobs: BlobStore::open(&dirs.blobs_dir())?,
        dirs,
        target: out.clone(),
        passphrase: passphrase.clone(),
    };
    let cancel = Cancel::default();
    let timer = cancel_later(&cancel, cancel_after);
    let started = Instant::now();
    let (mut writing, mut finishing) = (None, None);
    let result = export::run(&request, &cancel, &mut |progress| match progress {
        Progress::Copying => {}
        Progress::Writing { .. } => drop(writing.get_or_insert_with(|| started.elapsed())),
        Progress::Finishing => finishing = Some(started.elapsed()),
    });
    let ended = Instant::now();
    let exported = match (result, timer) {
        (Err(ExportError::Cancelled), Some(timer)) => {
            let asked = timer.join().ok().context("the timer failed")?;
            println!("cancelled; stopped after {:.0} ms", ms(ended - asked));
            return Ok(());
        }
        (result, _) => result?,
    };
    let total = ended - started;
    let (writing, finishing) = (writing.unwrap_or(total), finishing.unwrap_or(total));
    println!(
        "{} messages, {} files, {} missing, {} damaged, {} bytes",
        exported.messages, exported.blobs, exported.missing, exported.damaged, exported.bytes
    );
    println!(
        "copy, list and lock {:.0} ms; write {:.0} ms; finish {:.0} ms; total {:.0} ms",
        ms(writing),
        ms(finishing - writing),
        ms(total - finishing),
        ms(total)
    );

    let started = Instant::now();
    let plain = seal::open(BufReader::new(File::open(&out)?), &passphrase)?;
    let mut archive = ArchiveReader::new(plain, SCHEMA_VERSION as u32)?;
    let mut files = 0_u64;
    while archive.next()?.is_some() {
        files += 1;
    }
    if archive.end().is_none_or(|end| end.blobs != exported.blobs) {
        bail!("the backup doesn't hold what was exported");
    }
    println!("read back {files} files in {:.0} ms", ms(started.elapsed()));
    Ok(())
}

type Timer = std::thread::JoinHandle<Instant>;

/// Cancels after `after`, when there is one; answers when that was.
fn cancel_later(cancel: &Cancel, after: Option<Duration>) -> Option<Timer> {
    let cancel = cancel.clone();
    after.map(|after| {
        std::thread::spawn(move || {
            std::thread::sleep(after);
            cancel.cancel();
            Instant::now()
        })
    })
}

/// What becomes of a backup that was read.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Place {
    /// It is removed.
    Never,
    /// It is moved into the empty profile's place.
    Now,
    /// The next start of Sealwax does that.
    Start,
}

/// Reads the backup `file` into the private folder of the profile in `root`, says what it holds
/// and removes it again, or puts it where `place` says. With `cancel_after` it says how long stopping took instead.
pub fn restore_backup(
    root: &Path,
    file: PathBuf,
    passphrase: &str,
    cancel_after: Option<Duration>,
    place: Place,
) -> Result<()> {
    let request = restore::Request {
        dirs: SealwaxDirs::under(root),
        source: file,
        passphrase: Passphrase::new(passphrase.to_owned()),
    };
    let cancel = Cancel::default();
    let timer = cancel_later(&cancel, cancel_after);
    let started = Instant::now();
    let (mut reading, mut checking) = (None, None);
    let result = restore::run(&request, &cancel, &mut |progress| match progress {
        restore::Progress::Reading { .. } => {
            reading.get_or_insert_with(|| started.elapsed());
        }
        restore::Progress::Checking => checking = Some(started.elapsed()),
    });
    let ended = Instant::now();
    let mut prepared = match (result, timer) {
        (Err(RestoreError::Cancelled), Some(timer)) => {
            let asked = timer.join().ok().context("the timer failed")?;
            println!("cancelled; stopped after {:.0} ms", ms(ended - asked));
            return Ok(());
        }
        (result, _) => result?,
    };
    let total = ended - started;
    let (reading, checking) = (reading.unwrap_or(total), checking.unwrap_or(total));
    let review = &prepared.review;
    println!(
        "{} messages, {} files ({} bytes), {} missing, {} held, {} back to drafts",
        review.messages,
        review.blobs,
        review.blob_bytes,
        review.missing,
        review.held,
        review.back_to_drafts
    );
    println!(
        "unlock {:.0} ms; unpack {:.0} ms; rebuild, check and sync {:.0} ms; total {:.0} ms",
        ms(reading),
        ms(checking - reading),
        ms(total - checking),
        ms(total)
    );
    let started = Instant::now();
    if place != Place::Never {
        let waiting = prepared.make_ready()?;
        println!("made ready in {:.0} ms", ms(started.elapsed()));
        drop((prepared, waiting));
        if place == Place::Now {
            let started = Instant::now();
            let placed = place::finish(&request.dirs)?;
            println!("{placed:?} in {:.0} ms", ms(started.elapsed()));
        }
        return Ok(());
    }
    drop(prepared);
    println!("removed in {:.0} ms", ms(started.elapsed()));
    Ok(())
}
