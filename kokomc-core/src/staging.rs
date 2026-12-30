//! Putting a result in place whole, or not at all.
//!
//! A write that stops halfway is worse than a write that refuses: the folder or zip it leaves
//! behind looks like a real result, so the list draws it like any other and the person finds out
//! later, from a Play button or from a restore that will not open. `restore_instance` already
//! worked this way; this is the same rule, in one place, for the rest.

use crate::CoreError;
use std::path::{Path, PathBuf};

/// A free path beside `dest`, hidden and stamped so two runs never collide and no list picks it up.
pub fn stage_path(dest: &Path, tag: &str) -> PathBuf {
    let parent = dest.parent().unwrap_or_else(|| Path::new("."));
    let name = dest
        .file_name()
        .map(|s| s.to_string_lossy().to_string())
        .unwrap_or_else(|| "result".into());
    parent.join(format!(".{tag}-{name}-{}", crate::instance::now()))
}

/// Build inside a fresh staging folder beside `dest`, and let `fill` move the finished thing into
/// place. The staging folder is removed whatever happens, so a step that stops halfway leaves
/// nothing where the list looks.
pub fn with_staging<T>(
    dest: &Path,
    tag: &str,
    fill: impl FnOnce(&Path) -> Result<T, CoreError>,
) -> Result<T, CoreError> {
    // The destination root has to exist before the finished thing can be moved into it.
    std::fs::create_dir_all(dest)?;
    let stage = stage_path(dest, tag);
    let _ = std::fs::remove_dir_all(&stage);
    std::fs::create_dir_all(&stage)?;
    let res = fill(&stage);
    let _ = std::fs::remove_dir_all(&stage);
    res
}

/// Write `dest` whole: `fill` writes the staging file, which is renamed onto `dest` only when
/// `fill` succeeds. A failed write leaves no file at `dest` at all.
pub fn write_whole(
    dest: &Path,
    fill: impl FnOnce(&Path) -> Result<(), CoreError>,
) -> Result<(), CoreError> {
    if let Some(parent) = dest.parent() {
        std::fs::create_dir_all(parent)?;
    }
    let stage = stage_path(dest, "part");
    let _ = std::fs::remove_file(&stage);
    match fill(&stage) {
        Ok(()) => {
            if let Err(e) = std::fs::rename(&stage, dest) {
                let _ = std::fs::remove_file(&stage);
                return Err(e.into());
            }
            Ok(())
        }
        Err(e) => {
            let _ = std::fs::remove_file(&stage);
            Err(e)
        }
    }
}
