//! Child processes this process was born with. A Sealwax that takes its own place after a restore
//! (`exec`, ADR-036) keeps its process id, and so also the old one's children: WebKit's, which
//! end once they notice that it has gone. Nobody else waits for them, and until somebody does,
//! the system keeps a line for each.

use std::fs;

/// Waits for the children there are now, on a thread of its own. Call it before this process
/// starts any: those are waited for by whoever started them.
pub fn reap_inherited() {
    let inherited = inherited();
    if inherited.is_empty() {
        return;
    }
    tracing::debug!(count = inherited.len(), "child processes to wait for");
    let reaper = std::thread::Builder::new().name("sealwax-reaper".into());
    let started = reaper.spawn(move || {
        for pid in inherited {
            // SAFETY: waits for one child of ours by its id; no status is asked for. An id that
            // isn't a child's only returns an error.
            unsafe { libc::waitpid(pid, std::ptr::null_mut(), 0) };
        }
    });
    if let Err(error) = started {
        tracing::debug!(%error, "nobody waits for the inherited child processes");
    }
}

/// The main thread's children. A process that has just replaced another has no other thread, and
/// the old one's were handed to this one. None on a kernel that doesn't list them.
fn inherited() -> Vec<libc::pid_t> {
    let own = std::process::id();
    fs::read_to_string(format!("/proc/{own}/task/{own}/children"))
        .unwrap_or_default()
        .split_whitespace()
        .filter_map(|pid| pid.parse().ok())
        .collect()
}
