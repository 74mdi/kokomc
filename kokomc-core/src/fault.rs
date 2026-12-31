//! One line per failure, kept in the data folder.
//!
//! The window is the only place most errors are ever shown, and a window is a poor record: the
//! line scrolls away, the toast lasts two seconds, and the person who wants to report the bug has
//! nothing left to send. This file is that record. It is written from the same place the sentence
//! is made, so an error that reaches a person always leaves a line behind, and an error that a
//! person never sees still leaves one.
//!
//! One line per failure: the local time, the operation in words, and the error in its Display form
//! with its `io: ` and `config: ` prefixes kept, because the machine reading it wants those. The
//! file is capped: past [`MAX_BYTES`] it is renamed to `errors.log.1` and a fresh one starts, so it
//! cannot grow without bound and the most recent run is always the whole of `errors.log`.
//!
//! Nothing here needs a terminal. When one happens to be attached the same line also goes to
//! stderr, which costs nothing when there is none: a GUI process started from a menu has no console
//! on Windows and no stderr a person sees on Wayland, so the file is the one that survives.

use crate::CoreError;
use std::io::Write;
use std::path::{Path, PathBuf};

/// Past this size `errors.log` becomes `errors.log.1` and a new file starts.
pub const MAX_BYTES: u64 = 256 * 1024;

/// Where the fault log lives inside a data folder.
pub fn path(data_dir: &Path) -> PathBuf {
    data_dir.join("errors.log")
}

/// The one line a failure writes, without writing it. Kept separate so a test can read it.
pub fn line(at: &str, operation: &str, error: &CoreError) -> String {
    format!("{at}  {operation}  {error}\n")
}

/// Record one failure. Never fails the caller: a launcher that cannot write its own log has a
/// bigger problem than the error it was trying to report, and refusing to show the error because
/// the log is unwritable would be the worst of both.
pub fn note(data_dir: &Path, operation: &str, error: &CoreError) {
    let text = line(&stamp(), operation, error);
    let p = path(data_dir);
    rotate_if_full(&p);
    if let Some(dir) = p.parent() {
        let _ = std::fs::create_dir_all(dir);
    }
    if let Ok(mut f) = std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(&p)
    {
        let _ = f.write_all(text.as_bytes());
    }
    // A terminal, when one is attached, gets the same line. There is no console window behind a
    // program started from an icon, so this adds nothing on the machines that have none.
    eprint!("kokomc: {text}");
}

/// The same, for a failure that has no [`CoreError`] behind it: a plain sentence.
pub fn note_text(data_dir: &Path, operation: &str, error: &str) {
    let text = format!("{}  {operation}  {error}\n", stamp());
    let p = path(data_dir);
    rotate_if_full(&p);
    if let Some(dir) = p.parent() {
        let _ = std::fs::create_dir_all(dir);
    }
    if let Ok(mut f) = std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(&p)
    {
        let _ = f.write_all(text.as_bytes());
    }
    eprint!("kokomc: {text}");
}

/// A sentence for an error that is not a [`CoreError`]: the words, with the machine's own tail
/// taken off. `No such file or directory (os error 2)` becomes `No such file or directory`, because
/// the number is for a log line and the words are for the person reading the window.
pub fn plain(e: &dyn std::fmt::Display) -> String {
    let s = e.to_string();
    if s.ends_with(')') {
        if let Some(i) = s.rfind(" (os error ") {
            return s[..i].to_string();
        }
    }
    s
}

fn rotate_if_full(p: &Path) {
    if let Ok(meta) = std::fs::metadata(p) {
        if meta.len() > MAX_BYTES {
            let _ = std::fs::rename(p, p.with_extension("log.1"));
        }
    }
}

fn stamp() -> String {
    chrono::Local::now().format("%Y-%m-%d %H:%M:%S").to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn err() -> CoreError {
        CoreError::Io(std::io::Error::from(std::io::ErrorKind::NotFound))
    }

    #[test]
    fn one_line_carries_the_time_the_operation_and_the_error() {
        let text = line(
            "2026-12-31 03:00:00",
            "could not back up the instance",
            &err(),
        );
        assert_eq!(
            text,
            "2026-12-31 03:00:00  could not back up the instance  io: entity not found\n"
        );
        assert_eq!(text.lines().count(), 1);
    }

    #[test]
    fn a_failure_appends_and_keeps_its_prefixes() {
        let d = tempfile::tempdir().unwrap();
        note(d.path(), "could not create", &err());
        note(d.path(), "could not delete it", &err());
        let text = std::fs::read_to_string(path(d.path())).unwrap();
        assert_eq!(text.lines().count(), 2);
        assert!(text.lines().next().unwrap().contains("io: "));
        assert!(text.contains("could not delete it"));
    }

    #[test]
    fn the_folder_is_made_when_it_is_missing() {
        let d = tempfile::tempdir().unwrap();
        let nested = d.path().join("a/b");
        note(&nested, "could not save", &err());
        assert!(path(&nested).exists());
    }

    #[test]
    fn a_full_log_is_moved_aside_and_a_new_one_starts() {
        let d = tempfile::tempdir().unwrap();
        let p = path(d.path());
        std::fs::write(&p, "x".repeat((MAX_BYTES + 1) as usize)).unwrap();
        note(d.path(), "could not save", &err());
        let kept = std::fs::read_to_string(p.with_extension("log.1")).unwrap();
        assert_eq!(kept.len() as u64, MAX_BYTES + 1);
        let fresh = std::fs::read_to_string(&p).unwrap();
        assert_eq!(fresh.lines().count(), 1);
        assert!(fresh.contains("could not save"));
    }

    #[test]
    fn plain_takes_the_machine_tail_off_and_keeps_the_words() {
        let e = std::io::Error::from(std::io::ErrorKind::DirectoryNotEmpty);
        assert_eq!(plain(&e), "directory not empty");
        assert!(!plain(&e).contains("os error"));
        let s = String::from("the lockfile lists 3 mods and the folder has 4");
        assert_eq!(plain(&s), s);
    }
}
