//! Crash report bundles: logs and configs zipped up for sharing, with
//! secrets and the user's home path redacted first.

use crate::{instance::Instance, CoreError};
use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};

/// Remove what should never leave the machine:
/// - launch arguments that carry tokens (`--accessToken abc...`)
/// - bearer-looking strings after `token` markers
/// - the user's home directory path (reveals the account name)
pub fn redact(text: &str, home: &Path) -> String {
    let mut out = String::with_capacity(text.len());
    for line in text.lines() {
        let mut l = line.to_string();
        for marker in ["--accessToken ", "--sessionId ", "--session ", "Bearer "] {
            let mut from = 0;
            while let Some(rel) = l.get(from..).and_then(|s| s.find(marker)) {
                let start = from + rel + marker.len();
                let end = l[start..]
                    .find(char::is_whitespace)
                    .map_or(l.len(), |w| start + w);
                if end > start {
                    l.replace_range(start..end, "***");
                    from = start + 3;
                } else {
                    from = start;
                }
            }
        }
        let home_s = home.to_string_lossy().into_owned();
        if !home_s.is_empty() && home_s != "/" {
            l = l.replace(&home_s, "~");
        }
        out.push_str(&l);
        out.push('\n');
    }
    out
}

/// Zip the newest logs, crash reports and the instance config into `out`.
/// Everything written is redacted first. Returns the zip path.
pub fn crash_bundle(inst: &Instance, out: &Path, home: &Path) -> Result<PathBuf, CoreError> {
    // Built beside the chosen path and moved onto it only once it is whole: a bundle that
    // stopped halfway would otherwise be a file with a real name that will not open.
    crate::staging::write_whole(out, |stage| {
        let opts = zip::write::SimpleFileOptions::default();
        let mut zip = zip::ZipWriter::new(fs::File::create(stage)?);

        let mut put = |name: &str, text: &str| -> Result<(), CoreError> {
            zip.start_file(name, opts)
                .map_err(|e| CoreError::Invalid(e.to_string()))?;
            zip.write_all(text.as_bytes())?;
            Ok(())
        };

        put(
            "instance.cfg",
            &redact(&fs::read_to_string(inst.dir.join("instance.cfg"))?, home),
        )?;

        let logs = crate::logs::list_logs(inst);
        for l in logs.iter().take(3) {
            if let Ok(text) = crate::logs::read_log_tail(&l.path, 1 << 20, 4000) {
                put(&format!("logs/{}", l.name), &redact(&text, home))?;
            }
        }

        let crashes = inst.game_dir().join("crash-reports");
        let mut reports: Vec<PathBuf> = fs::read_dir(crashes)
            .into_iter()
            .flatten()
            .flatten()
            .map(|e| e.path())
            .filter(|p| p.extension().is_some_and(|x| x == "txt"))
            .collect();
        reports.sort();
        for r in reports.iter().rev().take(3) {
            let name = r.file_name().map(|n| n.to_string_lossy().into_owned());
            if let Ok(text) = fs::read_to_string(r) {
                let name = name.unwrap_or_else(|| "crash.txt".into());
                put(&format!("crash-reports/{name}"), &redact(&text, home))?;
            }
        }

        zip.finish()
            .map_err(|e| CoreError::Invalid(e.to_string()))?;
        Ok(())
    })?;
    Ok(out.to_path_buf())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn redaction_masks_tokens_and_home() {
        let home = Path::new("/home/person");
        let text = "args: --accessToken abcdef123 --uuid u1\nfile at /home/person/.koko\nBearer tok_xyz done";
        let r = redact(text, home);
        assert!(!r.contains("abcdef123"));
        assert!(!r.contains("tok_xyz"));
        assert!(!r.contains("/home/person"));
        assert!(r.contains("--accessToken ***"));
        assert!(r.contains("~/.koko"));
        assert!(r.contains("--uuid u1"));
    }
}
