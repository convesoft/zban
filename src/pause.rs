//! The pause point of the write path, for tests, in debug builds only
//! (`ADR-DEBUG-PAUSE-POINT`). [`directory`] is the one place that names the
//! variable `ZBAN_TEST_PAUSE` and the one `cfg(debug_assertions)` boundary: a
//! release build reads no variable, holds no such name and never pauses.

use std::ffi::OsString;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::Duration;

/// The directory that `ZBAN_TEST_PAUSE` names, when it is set and not empty.
#[cfg(debug_assertions)]
fn directory() -> Option<OsString> {
    std::env::var_os("ZBAN_TEST_PAUSE").filter(|value| !value.is_empty())
}

/// In a release build, never.
#[cfg(not(debug_assertions))]
#[inline(always)]
fn directory() -> Option<OsString> {
    None
}

/// The pause point: when `ZBAN_TEST_PAUSE` names a directory, creates `paused`
/// there, whole and holding `temporary`, the path of the temporary file just
/// written, and waits until it is gone.
// @mara implements DES-SHARED-CORE
pub(crate) fn pause(temporary: &Path) -> io::Result<()> {
    static STAGED: AtomicU64 = AtomicU64::new(0);
    let Some(directory) = directory().map(PathBuf::from) else {
        return Ok(());
    };
    let paused = directory.join("paused");
    let staged = directory.join(format!(
        ".paused-{}-{}",
        std::process::id(),
        STAGED.fetch_add(1, Ordering::Relaxed)
    ));
    fs::write(&staged, temporary.as_os_str().as_encoded_bytes())?;
    fs::rename(&staged, &paused)?;
    while fs::symlink_metadata(&paused).is_ok() {
        std::thread::sleep(Duration::from_millis(5));
    }
    Ok(())
}
