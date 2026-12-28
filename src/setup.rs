//! What every game's set-up uses: where the player's data is configured, and writing that down.
use anyhow::{Context, Result};
use std::fs;
use std::path::{Path, PathBuf};

/// The folder written in `private/data-path.txt`, if one is.
pub fn configured_base(root: &Path) -> Option<PathBuf> {
    let text = fs::read_to_string(root.join("private/data-path.txt")).ok()?;
    let path = PathBuf::from(text.trim());
    (!text.trim().is_empty()).then(|| {
        if path.is_absolute() {
            path
        } else {
            root.join(path)
        }
    })
}

/// Whether the configured data can be played: there is a configured folder, and the running game
/// finds in it what it needs.
pub fn configured_ok(root: &Path) -> bool {
    configured_base(root).is_some_and(|base| crate::games::active().rules.data_ready.is_none_or(|ready| ready(&base)))
}

/// A name in `dir` that nothing else is using.
pub fn unique(dir: &Path, prefix: &str) -> PathBuf {
    let nanos = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |d| d.as_nanos());
    dir.join(format!("{prefix}{:x}{:x}", nanos, std::process::id()))
}

/// Write `text` to `path` through a temporary file and rename, so readers never see half a file.
#[cfg_attr(not(target_os = "macos"), allow(dead_code))]
pub fn save_text(path: &Path, text: &str) -> Result<()> {
    let temp = unique(path.parent().context("no parent folder")?, ".tmp-");
    fs::write(&temp, text)?;
    fs::rename(&temp, path).inspect_err(|_| {
        let _ = fs::remove_file(&temp);
    })?;
    Ok(())
}
