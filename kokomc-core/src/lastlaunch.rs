//! What the launcher did last time it ran a game.
//!
//! The activity page used to forget this when the window closed, so after a crash and a
//! restart it said "nothing running" with no sign of what happened and no way to try again.
//! This keeps the last launch on disk instead. It lives in its own file under `cache` rather
//! than in settings, so writing it can never race a settings save.

use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(default)]
pub struct LastLaunch {
    /// Instance id, as it was launched.
    pub instance: String,
    /// How it ended: `running`, `exited with code N`, `stopped`, or a short reason.
    pub outcome: String,
    /// When the record was written, in the launcher's own clock format.
    pub at: String,
    /// The same moment in seconds since the Unix epoch. Zero on records written before
    /// this existed, which is why `at` is kept: a clock time with no date cannot say how
    /// old it is.
    pub at_secs: u64,
}

fn path(root: &Path) -> PathBuf {
    root.join("cache").join("last_launch.json")
}

impl LastLaunch {
    pub fn load(root: &Path) -> LastLaunch {
        std::fs::read_to_string(path(root))
            .ok()
            .and_then(|t| serde_json::from_str(&t).ok())
            .unwrap_or_default()
    }

    /// Write it out. A failure here never breaks a launch, so it is not reported.
    pub fn save(&self, root: &Path) {
        let p = path(root);
        if let Some(dir) = p.parent() {
            let _ = std::fs::create_dir_all(dir);
        }
        if let Ok(text) = serde_json::to_string_pretty(self) {
            let _ = std::fs::write(p, text);
        }
    }

    pub fn record(root: &Path, instance: &str, outcome: &str, at: &str) {
        LastLaunch {
            instance: instance.to_string(),
            outcome: outcome.to_string(),
            at: at.to_string(),
            at_secs: crate::instance::now(),
        }
        .save(root);
    }

    /// How long ago this was, as words: "just now", "12 min ago", "at 21:44",
    /// "yesterday at 21:44", "3 days ago". The activity page said "at 21:44" for a launch
    /// from three days earlier, which reads as if it just happened.
    pub fn when(&self, now_secs: u64) -> String {
        if self.at_secs == 0 {
            return format!("at {}", self.at);
        }
        let d = now_secs.saturating_sub(self.at_secs);
        if d < 60 {
            "just now".to_string()
        } else if d < 3_600 {
            format!("{} min ago", d / 60)
        } else if d < 86_400 {
            format!("at {}", self.at)
        } else if d < 172_800 {
            format!("yesterday at {}", self.at)
        } else {
            format!("{} days ago", d / 86_400)
        }
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used)]
mod tests {
    use super::LastLaunch;

    fn scratch(name: &str) -> std::path::PathBuf {
        let dir = std::env::temp_dir().join(format!("kokomc-lastlaunch-{name}"));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        dir
    }

    #[test]
    fn a_record_survives_a_restart() {
        let dir = scratch("roundtrip");
        LastLaunch::record(&dir, "skyfactory", "exited with code 255", "21:44");
        let back = LastLaunch::load(&dir);
        assert_eq!(back.instance, "skyfactory");
        assert_eq!(back.outcome, "exited with code 255");
        assert_eq!(back.at, "21:44");
    }

    #[test]
    fn age_is_written_as_words() {
        use super::LastLaunch;
        let mut l = LastLaunch {
            instance: "survival".into(),
            outcome: "crashed".into(),
            at: "21:44".into(),
            at_secs: 1_000_000,
        };
        assert_eq!(l.when(1_000_000), "just now");
        assert_eq!(l.when(1_000_059), "just now");
        assert_eq!(l.when(1_000_060), "1 min ago");
        assert_eq!(l.when(1_003_599), "59 min ago");
        assert_eq!(l.when(1_003_600), "at 21:44");
        assert_eq!(l.when(1_086_399), "at 21:44");
        assert_eq!(l.when(1_086_400), "yesterday at 21:44");
        assert_eq!(l.when(1_172_800), "2 days ago");
        assert_eq!(l.when(1_259_200), "3 days ago");
        // A record from before the field existed still says something usable.
        l.at_secs = 0;
        assert_eq!(l.when(1_000_000), "at 21:44");
    }

    #[test]
    fn nothing_saved_reads_as_empty() {
        let dir = scratch("empty");
        assert_eq!(LastLaunch::load(&dir), LastLaunch::default());
    }

    #[test]
    fn a_broken_file_reads_as_empty_instead_of_failing() {
        let dir = scratch("broken");
        std::fs::create_dir_all(dir.join("cache")).unwrap();
        std::fs::write(dir.join("cache").join("last_launch.json"), "not json").unwrap();
        assert_eq!(LastLaunch::load(&dir), LastLaunch::default());
    }
}
