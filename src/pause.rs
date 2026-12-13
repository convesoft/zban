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

use crate::error::{Error, Result};

/// The directory that `ZBAN_TEST_PAUSE` names, when it is set and not empty.
// @mara enforces ADR-DEBUG-PAUSE-POINT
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
/// written, and waits until it is gone. Fails with `io`, naming `paused`, when
/// the marker cannot be created, removing its own temporary file, or when
/// whether it is gone cannot be told.
// @mara implements ADR-DEBUG-PAUSE-POINT
pub(crate) fn pause(temporary: &Path) -> Result<()> {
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
    let published = fs::write(&staged, temporary.as_os_str().as_encoded_bytes())
        .and_then(|()| fs::rename(&staged, &paused));
    if let Err(error) = published {
        let _ = fs::remove_file(&staged);
        return Err(Error::io(&paused, &error));
    }
    loop {
        match fs::symlink_metadata(&paused) {
            Ok(_) => std::thread::sleep(Duration::from_millis(5)),
            Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(()),
            Err(error) => return Err(Error::io(&paused, &error)),
        }
    }
}
