//! Log files of an instance: listing and tail reading.

use crate::{instance::Instance, CoreError};
use std::fs;
use std::io::{Read, Seek, SeekFrom};
use std::path::{Path, PathBuf};
use std::time::SystemTime;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LogFile {
    pub name: String,
    pub path: PathBuf,
    pub size_bytes: u64,
    pub modified: u64,
}

fn secs(t: std::io::Result<SystemTime>) -> u64 {
    t.ok()
        .and_then(|t| t.duration_since(SystemTime::UNIX_EPOCH).ok())
        .map_or(0, |d| d.as_secs())
}

/// Plain-text `.log` files under `logs/` plus crash reports under
/// `crash-reports/`, newest first. Compressed (`.log.gz`) history files are
/// skipped. Crash reports are named `crash-reports/<file>` so a crash is
/// findable from the logs view even when latest.log only has early boot lines.
pub fn list_logs(inst: &Instance) -> Vec<LogFile> {
    let mut out: Vec<LogFile> = read_text_files(&inst.game_dir().join("logs"), "log", "");
    out.extend(read_text_files(
        &inst.game_dir().join("crash-reports"),
        "txt",
        "crash-reports/",
    ));
    out.sort_by_key(|x| std::cmp::Reverse(x.modified));
    out
}

fn read_text_files(dir: &Path, ext: &str, name_prefix: &str) -> Vec<LogFile> {
    fs::read_dir(dir)
        .into_iter()
        .flatten()
        .flatten()
        .filter(|e| e.path().extension().is_some_and(|x| x == ext))
        .filter_map(|e| {
            let m = e.metadata().ok()?;
            Some(LogFile {
                name: format!("{name_prefix}{}", e.file_name().to_string_lossy()),
                path: e.path(),
                size_bytes: m.len(),
                modified: secs(m.modified()),
            })
        })
        .collect()
}

/// Last `max_bytes` of a log file decoded as lossy UTF-8, capped at
/// `max_lines` trailing lines.
pub fn read_log_tail(path: &Path, max_bytes: u64, max_lines: usize) -> Result<String, CoreError> {
    let mut f = fs::File::open(path)?;
    let len = f.metadata()?.len();
    if len > max_bytes {
        f.seek(SeekFrom::End(-(max_bytes as i64)))?;
    }
    let mut buf = Vec::new();
    f.take(max_bytes).read_to_end(&mut buf)?;
    let text = String::from_utf8_lossy(&buf);
    let lines: Vec<&str> = text.lines().collect();
    let start = lines.len().saturating_sub(max_lines);
    Ok(lines[start..].join("\n"))
}

/// Severity of a log line, read from the usual `[12:00:00] [Thread/WARN]` or `WARN` markers.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Level {
    Info,
    Warn,
    Error,
}

impl Level {
    pub fn parse(s: &str) -> Option<Level> {
        match s.to_ascii_lowercase().as_str() {
            "info" | "all" => Some(Level::Info),
            "warn" | "warning" => Some(Level::Warn),
            "error" | "fatal" => Some(Level::Error),
            _ => None,
        }
    }
}

pub fn line_level(line: &str) -> Level {
    if line.contains("/ERROR]")
        || line.contains("/FATAL]")
        || line.contains(" ERROR ")
        || line.starts_with("Exception")
        || line.contains("Exception in thread")
        || line.trim_start().starts_with("Caused by:")
    {
        Level::Error
    } else if line.contains("/WARN]") || line.contains(" WARN ") {
        Level::Warn
    } else {
        Level::Info
    }
}

/// Keep lines at or above `min` that contain `needle` (case-insensitive). Stack-trace lines
/// (`at ...`, tab-indented) follow the level of the line above them, so an error keeps its trace.
pub fn filter_lines(text: &str, min: Level, needle: Option<&str>) -> Vec<String> {
    let needle = needle.map(str::to_lowercase);
    let mut current = Level::Info;
    let mut out = Vec::new();
    for line in text.lines() {
        let continuation = line.starts_with('\t') || line.trim_start().starts_with("at ");
        if !continuation {
            current = line_level(line);
        }
        if current < min {
            continue;
        }
        if let Some(n) = &needle {
            if !line.to_lowercase().contains(n) {
                continue;
            }
        }
        out.push(line.to_string());
    }
    out
}

#[cfg(test)]
mod filter_tests {
    use super::*;

    const LOG: &str = "[12:00:00] [main/INFO]: starting\n[12:00:01] [main/WARN]: slow tick\n[12:00:02] [Render thread/ERROR]: boom\n\tat net.minecraft.Foo.bar(Foo.java:1)\n[12:00:03] [main/INFO]: done";

    #[test]
    fn errors_keep_their_stack_trace() {
        let v = filter_lines(LOG, Level::Error, None);
        assert_eq!(v.len(), 2);
        assert!(v[1].contains("Foo.bar"));
    }

    #[test]
    fn warn_includes_errors_and_search_is_case_insensitive() {
        assert_eq!(filter_lines(LOG, Level::Warn, None).len(), 3);
        assert_eq!(filter_lines(LOG, Level::Info, Some("SLOW")).len(), 1);
        assert_eq!(filter_lines(LOG, Level::Info, None).len(), 5);
    }

    #[test]
    fn level_names_parse() {
        assert_eq!(Level::parse("Warning"), Some(Level::Warn));
        assert_eq!(Level::parse("nope"), None);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Write;

    #[test]
    fn tail_keeps_last_lines() {
        let dir = std::env::temp_dir().join(format!("koko-logs-{}", std::process::id()));
        fs::create_dir_all(&dir).unwrap();
        let p = dir.join("latest.log");
        let mut f = fs::File::create(&p).unwrap();
        for i in 0..100 {
            writeln!(f, "line {i}").unwrap();
        }
        drop(f);
        let tail = read_log_tail(&p, 1 << 20, 10).unwrap();
        assert!(tail.contains("line 99"));
        assert!(!tail.contains("line 10"));
        let tail = read_log_tail(&p, 16, 100).unwrap();
        assert!(tail.len() <= 32);
        fs::remove_dir_all(&dir).unwrap();
    }
}

/// `key="value"` inside a log4j tag.
fn xml_attr(tag: &str, key: &str) -> Option<String> {
    let pat = format!("{}=\"", key);
    let i = tag.find(&pat)? + pat.len();
    let j = tag[i..].find('"')? + i;
    Some(tag[i..j].to_string())
}

fn cdata_message(block: &str) -> Option<String> {
    const START: &str = "<log4j:message><![CDATA[";
    const END: &str = "]]></log4j:message>";
    let s = block.find(START)? + START.len();
    let e = block[s..].find(END)? + s;
    Some(block[s..e].trim_matches('\n').to_string())
}

/// Epoch milliseconds as local `[HH:MM:SS]`, empty when the value is not a time.
fn clock(ms: i64) -> String {
    use chrono::{Local, TimeZone};
    Local
        .timestamp_millis_opt(ms)
        .single()
        .map(|d| d.format("[%H:%M:%S]").to_string())
        .unwrap_or_default()
}

/// Turn Forge's log4j XML event dumps into readable lines. A block like
/// `<log4j:Event logger="a.b.C" timestamp="1796339663208" level="INFO" thread="main">`
/// around `<log4j:message><![CDATA[...]]></log4j:message>` becomes
/// `[HH:MM:SS] [C/INFO] ...` in local time. Anything that is not an event
/// block passes through unchanged.
pub fn prettify(text: &str) -> String {
    if !text.contains("<log4j:Event ") {
        return text.to_string();
    }
    let mut out = String::with_capacity(text.len());
    let mut lines = text.lines();
    while let Some(line) = lines.next() {
        let Some(start) = line.find("<log4j:Event ") else {
            out.push_str(line);
            out.push('\n');
            continue;
        };
        let attrs = &line[start..];
        let logger = xml_attr(attrs, "logger").unwrap_or_default();
        let level = xml_attr(attrs, "level").unwrap_or_else(|| "INFO".into());
        let when = xml_attr(attrs, "timestamp")
            .and_then(|v| v.parse::<i64>().ok())
            .map(clock)
            .unwrap_or_default();
        let mut block = String::new();
        for l in lines.by_ref() {
            if l.contains("</log4j:Event>") {
                break;
            }
            block.push_str(l);
            block.push('\n');
        }
        let msg = cdata_message(&block).unwrap_or_else(|| block.trim().to_string());
        let short = logger.rsplit('.').next().unwrap_or(logger.as_str());
        for (n, m) in msg.lines().enumerate() {
            if n == 0 {
                out.push_str(&format!("{} [{}/{}] {}\n", when, short, level, m));
            } else {
                out.push_str(&format!("  {}\n", m));
            }
        }
    }
    out
}

#[cfg(test)]
mod prettify_tests {
    use super::*;

    #[test]
    fn log4j_event_becomes_one_readable_line() {
        let raw = "<log4j:Event logger=\"net.minecraftforge.fml.loading.moddiscovery.ModDiscoverer\" timestamp=\"1796339663208\" level=\"INFO\" thread=\"main\">\n    <log4j:message><![CDATA[Found mod file mixinextras-forge-0.5.4.jar of type GAMELIBRARY with provider net.minecraftforge.fml.loading.moddiscovery.JarInJarDependencyLocator@243f003c]]></log4j:message>\n</log4j:Event>\n";
        let out = prettify(raw);
        assert!(
            out.contains("[ModDiscoverer/INFO] Found mod file mixinextras-forge-0.5.4.jar"),
            "{out}"
        );
        assert!(out.contains('['), "{out}");
        assert!(!out.contains("log4j"), "{out}");
        assert!(!out.contains("1796339663208"), "{out}");
    }

    #[test]
    fn plain_text_passes_through() {
        let raw = "[12:00:00] [main/WARN]: something\nException in thread \"main\" boom\n";
        assert_eq!(prettify(raw), raw);
    }

    #[test]
    fn multiline_message_keeps_extra_lines() {
        let raw = "<log4j:Event logger=\"a.b.C\" timestamp=\"1796339663208\" level=\"WARN\" thread=\"main\">\n<log4j:message><![CDATA[first\nsecond]]></log4j:message>\n</log4j:Event>\n";
        let out = prettify(raw);
        assert!(out.contains("[C/WARN] first"), "{out}");
        assert!(out.contains("second"), "{out}");
    }
}
