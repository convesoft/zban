//! The debug binary opts in to write pauses at startup (`ADR-DEBUG-PAUSE-POINT`).

use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use std::sync::OnceLock;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::Duration;

use crate::error::{Error, Result};

static DIRECTORY: OnceLock<PathBuf> = OnceLock::new();

pub fn set_test_pause_directory(directory: PathBuf) {
    DIRECTORY.set(directory).expect("pause directory set once");
}

/// Publishes `paused` atomically in the configured directory and waits for its
/// removal. The marker contains the path of the staged file or the move source.
// @mara implements ADR-DEBUG-PAUSE-POINT
pub(crate) fn pause(path: &Path) -> Result<()> {
    static STAGED: AtomicU64 = AtomicU64::new(0);
    let Some(directory) = DIRECTORY.get() else {
        return Ok(());
    };
    let paused = directory.join("paused");
    let staged = directory.join(format!(
        ".paused-{}-{}",
        std::process::id(),
        STAGED.fetch_add(1, Ordering::Relaxed)
    ));
    let published = fs::write(&staged, path.as_os_str().as_encoded_bytes())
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
