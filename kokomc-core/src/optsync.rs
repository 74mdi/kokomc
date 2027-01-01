//! Sync selected options.txt keys between instances, with a backup first.

use crate::{instance::Instance, CoreError};
use std::fs;

/// Sensible defaults: keybinds, resource-pack order, video basics.
pub const DEFAULT_KEYS: &[&str] = &[
    "fov",
    "guiScale",
    "renderDistance",
    "resourcePacks",
    "incompatibleResourcePacks",
];

fn parse(text: &str) -> Vec<(String, String)> {
    text.lines()
        .filter_map(|l| l.split_once(':'))
        .map(|(k, v)| (k.trim().to_string(), v.trim().to_string()))
        .filter(|(k, _)| !k.is_empty())
        .collect()
}

/// Keys a pattern selects: exact name, or `key_key.` style prefix when the
/// pattern ends in a dot (covers every keybind with `key_key.`).
fn matches(key: &str, pattern: &str) -> bool {
    if let Some(prefix) = pattern.strip_suffix('*') {
        key.starts_with(prefix)
    } else {
        key == pattern
    }
}

/// Merge the chosen keys from `from` into `to`. Returns (merged text, applied keys).
pub fn merge(from_text: &str, to_text: &str, patterns: &[String]) -> (String, Vec<String>) {
    let from = parse(from_text);
    let mut to = parse(to_text);
    let mut applied = Vec::new();
    for (k, v) in &from {
        if !patterns.iter().any(|p| matches(k, p)) {
            continue;
        }
        applied.push(k.clone());
        match to.iter_mut().find(|(tk, _)| tk == k) {
            Some(slot) => slot.1 = v.clone(),
            None => to.push((k.clone(), v.clone())),
        }
    }
    let mut out: Vec<String> = to.into_iter().map(|(k, v)| format!("{k}:{v}")).collect();
    out.sort();
    (out.join("\n") + "\n", applied)
}

/// Sync `patterns` (or the defaults, plus every `key_key.*` keybind) from one
/// instance's options.txt to another's. Backs up the target first. Returns
/// the applied keys.
pub fn sync(from: &Instance, to: &Instance, patterns: &[String]) -> Result<Vec<String>, CoreError> {
    let mut pats: Vec<String> = if patterns.is_empty() {
        let mut v: Vec<String> = DEFAULT_KEYS.iter().map(|s| s.to_string()).collect();
        v.push("key_key.*".to_string());
        v
    } else {
        patterns.to_vec()
    };
    pats.sort();
    pats.dedup();

    let from_file = options_file(from);
    let to_file = options_file(to);
    let from_text = match fs::read_to_string(&from_file) {
        Ok(text) => text,
        // A missing source is not a filesystem error to hand to a person: the path and the OS
        // sentence say where a file would have been, not how to get one. Found on the 0.1.177
        // survey, where `sync-options held held` printed the path and "os error 2".
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => {
            return Err(CoreError::Invalid(missing_options_line(&from.config.name)))
        }
        Err(e) => return Err(CoreError::Invalid(format!("{}: {e}", from_file.display()))),
    };
    let to_text = fs::read_to_string(&to_file).unwrap_or_default();
    let (merged, applied) = merge(&from_text, &to_text, &pats);
    if applied.is_empty() {
        return Ok(applied);
    }
    if !to_text.is_empty() {
        fs::write(to_file.with_extension("txt.bak"), &to_text)?;
    }
    fs::write(&to_file, merged)?;
    Ok(applied)
}

fn options_file(inst: &Instance) -> std::path::PathBuf {
    inst.game_dir().join("options.txt")
}

/// The options.txt path for an instance.
pub fn path_of(inst: &Instance) -> std::path::PathBuf {
    options_file(inst)
}

/// What to say when the instance being copied from has no options.txt yet.
pub fn missing_options_line(instance: &str) -> String {
    format!(
        "{instance} has no options.txt yet, so there is nothing to copy from. Start the game once and it writes one"
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn merges_only_selected_keys() {
        let from = "fov:1.0\nguiScale:3\nkey_key.jump:key.keyboard.space\nsnooper:false\n";
        let to = "fov:0.5\ngamma:0.8\n";
        let pats = vec!["fov".to_string(), "key_key.*".to_string()];
        let (merged, applied) = merge(from, to, &pats);
        assert_eq!(applied, vec!["fov".to_string(), "key_key.jump".to_string()]);
        assert!(merged.contains("fov:1.0"));
        assert!(merged.contains("key_key.jump:key.keyboard.space"));
        assert!(merged.contains("gamma:0.8")); // untouched
        assert!(!merged.contains("snooper"));
        assert!(!merged.contains("guiScale"));
    }

    #[test]
    fn a_missing_source_says_how_to_get_one() {
        let s = missing_options_line("held");
        assert!(s.starts_with("held has no options.txt yet"), "{s}");
        assert!(s.contains("Start the game once"), "{s}");
        assert!(
            !s.contains('/') && !s.contains("os error"),
            "no path and no OS sentence in what a person reads: {s}"
        );
    }

    #[test]
    fn adds_missing_keys_to_empty_target() {
        let (merged, applied) = merge("fov:1.0\n", "", &["fov".to_string()]);
        assert_eq!(applied, vec!["fov".to_string()]);
        assert_eq!(merged, "fov:1.0\n");
    }
}
