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
    ///
    /// The day word comes from the calendar, not from dividing elapsed seconds. A launch at 20:35
    /// the evening before last is 38 hours back: under the old arithmetic that was "yesterday",
    /// because anything between 24 and 48 hours was, and a launch late last night was "at 22:00",
    /// which reads as today.
    pub fn when(&self, now_secs: u64) -> String {
        if self.at_secs == 0 {
            return format!("at {}", self.at);
        }
        if self.at_secs > now_secs.saturating_add(60) {
            // A stamp more than a minute ahead has not happened yet: a clock that moved backwards,
            // or a record written by hand. A bare clock time would read as something that already
            // passed, so this says the date it claims. A few seconds ahead is clock noise.
            return match absolute_day(self.at_secs) {
                Some(day) => format!("on {day} at {}", self.at),
                None => format!("at {}", self.at),
            };
        }
        let d = now_secs.saturating_sub(self.at_secs);
        let days = calendar_days_between(self.at_secs, now_secs);
        if days == 0 {
            if d < 60 {
                "just now".to_string()
            } else if d < 3_600 {
                format!("{} min ago", d / 60)
            } else {
                format!("at {}", self.at)
            }
        } else if days == 1 {
            format!("yesterday at {}", self.at)
        } else {
            format!("{days} days ago")
        }
    }
}

/// The date a moment falls on, in the launcher's own clock, as "2026-12-31". Used only for a stamp
/// that is ahead of now, where the clock time alone would be read as the past.
fn absolute_day(secs: u64) -> Option<String> {
    use chrono::TimeZone;
    chrono::Local
        .timestamp_opt(secs as i64, 0)
        .single()
        .map(|t| t.format("%Y-%m-%d").to_string())
}

/// How many calendar days lie between two moments, counted in the launcher's own clock. Elapsed
/// seconds are not days: a launch at 20:35 the evening before last is 38 hours back, and dividing
/// by 86400 calls that "yesterday". A clock this cannot read falls back to whole elapsed days,
/// which never claims a day that has not passed.
fn calendar_days_between(then_secs: u64, now_secs: u64) -> u64 {
    use chrono::TimeZone;
    let day = |s: u64| {
        chrono::Local
            .timestamp_opt(s as i64, 0)
            .single()
            .map(|t| t.date_naive())
    };
    match (day(then_secs), day(now_secs)) {
        (Some(a), Some(b)) => (b - a).num_days().max(0) as u64,
        _ => now_secs.saturating_sub(then_secs) / 86_400,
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
        // 23 h 59 m 59 s later is still the next calendar day, so the day word belongs there too.
        assert_eq!(l.when(1_086_399), "yesterday at 21:44");
        assert_eq!(l.when(1_086_400), "yesterday at 21:44");
        assert_eq!(l.when(1_172_800), "2 days ago");
        assert_eq!(l.when(1_259_200), "3 days ago");
        // A record from before the field existed still says something usable.
        l.at_secs = 0;
        assert_eq!(l.when(1_000_000), "at 21:44");
    }

    /// A moment on the launcher's own clock, as the record stores it: seconds, and the "HH:MM"
    /// the page prints. Built from a calendar date so the cases below read as dates and not as
    /// spans - the day word is a fact about two dates.
    fn at_clock(y: i32, m: u32, d: u32, h: u32, min: u32) -> (u64, String) {
        use chrono::TimeZone;
        let t = chrono::Local
            .with_ymd_and_hms(y, m, d, h, min, 0)
            .single()
            .expect("a real local moment");
        (t.timestamp() as u64, format!("{h:02}:{min:02}"))
    }

    /// A record whose stamp is in the future, or zero, must not produce a negative span. A clock
    /// that moved backwards leaves the stamp ahead of now; an older build left the field at zero.
    /// More than a minute ahead, the date is printed: a bare clock time there reads as the past.
    #[test]
    fn a_stamp_ahead_of_now_or_missing_never_reads_as_the_past() {
        use super::LastLaunch;
        let (stamp, at) = at_clock(2026, 12, 31, 21, 44);
        let mut l = LastLaunch {
            instance: "survival".into(),
            outcome: "crashed".into(),
            at: at.clone(),
            at_secs: stamp,
        };
        // Now is an hour before the record: the clock went backwards, so the date is shown.
        assert_eq!(l.when(stamp - 3_600), "on 2026-12-31 at 21:44");
        // A couple of days ahead is the same answer with its own date.
        assert_eq!(
            record_at(2027, 1, 2, 21, 44).when(at_clock(2026, 12, 31, 9, 0).0),
            "on 2027-01-02 at 21:44"
        );
        // Thirty seconds ahead is clock noise, not a future record.
        assert_eq!(l.when(stamp - 30), "just now");
        // No stamp at all still falls back to the clock time it was written with.
        l.at_secs = 0;
        assert_eq!(l.when(stamp), "at 21:44");
    }

    fn record_at(y: i32, m: u32, d: u32, h: u32, min: u32) -> super::LastLaunch {
        let (stamp, at) = at_clock(y, m, d, h, min);
        super::LastLaunch {
            instance: "survival".into(),
            outcome: "crashed".into(),
            at,
            at_secs: stamp,
        }
    }

    // The day word is a calendar fact, not a division. Each case pins both moments as dates, so
    // the expected word follows from the two dates and not from the hours between them.
    #[test]
    fn a_day_word_follows_the_calendar_not_the_hours() {
        use super::LastLaunch;
        let record = |(stamp, at): (u64, String)| LastLaunch {
            instance: "survival".into(),
            outcome: "crashed".into(),
            at,
            at_secs: stamp,
        };

        // Same day, early and late: the clock time, no day word either way.
        let now = at_clock(2026, 12, 31, 9, 0).0;
        assert_eq!(record(at_clock(2026, 12, 31, 0, 5)).when(now), "at 00:05");
        let now = at_clock(2026, 12, 31, 23, 59).0;
        assert_eq!(record(at_clock(2026, 12, 31, 22, 0)).when(now), "at 22:00");

        // Yesterday at both ends of the day.
        let now = at_clock(2026, 12, 31, 9, 0).0;
        assert_eq!(
            record(at_clock(2026, 12, 30, 23, 59)).when(now),
            "yesterday at 23:59"
        );
        assert_eq!(
            record(at_clock(2026, 12, 30, 0, 1)).when(now),
            "yesterday at 00:01"
        );

        // Two calendar days back, one minute before midnight: 33 hours and a minute.
        assert_eq!(
            record(at_clock(2026, 12, 29, 23, 59)).when(now),
            "2 days ago"
        );

        // The one the activity page got wrong: 41 hours old, and its date is two days back.
        let now = at_clock(2026, 12, 31, 13, 35).0;
        assert_eq!(
            record(at_clock(2026, 12, 29, 20, 35)).when(now),
            "2 days ago"
        );

        // And yesterday late at night, read the next morning: an hour and a half, but a day back.
        let now = at_clock(2026, 12, 31, 7, 0).0;
        assert_eq!(
            record(at_clock(2026, 12, 30, 22, 30)).when(now),
            "yesterday at 22:30"
        );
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
