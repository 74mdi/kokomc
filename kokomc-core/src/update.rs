//! Check GitHub for a newer release of the launcher itself.

use crate::download::Downloader;
use crate::settings::NetPurpose;
use crate::CoreError;

const LATEST: &str = "https://api.github.com/repos/74mdi/kokomc/releases?per_page=30";

/// Where the release feed lives. `KOKO_UPDATE_API` overrides it so the whole
/// update path can be exercised against a test release (and a mirror).
fn latest_url() -> String {
    std::env::var("KOKOMC_UPDATE_API").unwrap_or_else(|_| LATEST.to_string())
}

/// Where a release's files are downloaded from. `KOKO_UPDATE_BASE`
/// overrides it (used verbatim, no tag appended).
#[cfg(target_os = "linux")]
fn download_base(tag: &str) -> String {
    std::env::var("KOKOMC_UPDATE_BASE")
        .unwrap_or_else(|_| format!("https://github.com/74mdi/kokomc/releases/download/{tag}"))
}

/// The Linux build's file name in a release. Only x86_64 is built.
pub fn binary_name() -> Option<&'static str> {
    match std::env::consts::ARCH {
        "x86_64" => Some("kokomc-linux-x86_64"),
        _ => None,
    }
}

/// Files that can list the checksum of the Linux build, best first.
pub const SUMS_FILES: [&str; 3] = [
    "SHA256SUMS.txt",
    "SHA256SUMS-linux-x86_64.txt",
    "SHA256SUMS",
];

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ReleaseInfo {
    pub tag: String,
    pub url: String,
    /// True when the release tag is a higher version than `current`.
    pub newer: bool,
}

/// Parse `v0.1.2` or `0.1.2` into comparable parts. Extra parts are ignored.
pub fn version_parts(s: &str) -> Option<(u64, u64, u64)> {
    let s = s.trim().trim_start_matches('v');
    let mut it = s.split('.');
    let a = it.next()?.parse().ok()?;
    let b = it.next().unwrap_or("0").parse().ok()?;
    let c = it.next().unwrap_or("0").parse().ok()?;
    Some((a, b, c))
}

/// Choose the release to follow from the GitHub release list (newest first).
/// `stable` skips pre-releases, `beta` takes the newest of either. Drafts are
/// never taken. A single release object (a test mirror) is used as it is.
pub fn pick_release(v: &serde_json::Value, channel: &str) -> Option<serde_json::Value> {
    match v {
        serde_json::Value::Array(list) => list
            .iter()
            .find(|r| {
                r["draft"].as_bool() != Some(true)
                    && (channel == "beta" || r["prerelease"].as_bool() != Some(true))
            })
            .cloned(),
        serde_json::Value::Object(_) => Some(v.clone()),
        _ => None,
    }
}

pub async fn check(
    dl: &Downloader,
    current: &str,
    channel: &str,
) -> Result<ReleaseInfo, CoreError> {
    let body = dl
        .get_text(&latest_url(), NetPurpose::UpdateCheck)
        .await
        .map_err(|e| CoreError::Invalid(format!("update check failed: {e}")))?;
    let all: serde_json::Value =
        serde_json::from_str(&body).map_err(|e| CoreError::Invalid(e.to_string()))?;
    let v = pick_release(&all, channel).ok_or_else(|| {
        CoreError::Invalid(if channel == "beta" {
            "no release found".to_string()
        } else {
            "no stable release yet (only pre-releases). Use `kokomc update --channel beta` to follow pre-releases".to_string()
        })
    })?;
    let tag = v["tag_name"]
        .as_str()
        .ok_or_else(|| CoreError::Invalid("release has no tag_name".into()))?
        .to_string();
    let url = v["html_url"].as_str().unwrap_or_default().to_string();
    let newer = match (version_parts(&tag), version_parts(current)) {
        (Some(new), Some(cur)) => new > cur,
        _ => false,
    };
    Ok(ReleaseInfo { tag, url, newer })
}

/// Look up the sha256 for `name` in a SHA256SUMS file.
pub fn find_sha(sums: &str, name: &str) -> Option<String> {
    sums.lines().find_map(|l| {
        let mut it = l.split_whitespace();
        let h = it.next()?;
        let f = it.next()?.trim_start_matches('*');
        (f == name).then(|| h.to_string())
    })
}

#[cfg(target_os = "linux")]
fn staged_replace(new: &std::path::Path, target: &std::path::Path) -> Result<(), CoreError> {
    use std::os::unix::fs::PermissionsExt;
    let staged = target.with_extension("koko-new");
    std::fs::copy(new, &staged)?;
    std::fs::set_permissions(&staged, std::fs::Permissions::from_mode(0o755))?;
    std::fs::rename(&staged, target)?;
    Ok(())
}

/// Download the newest release and put it in place of the running program.
/// Linux only; other systems get the release page. The download is checked against the
/// release's checksums and must report the new version before anything is replaced. The
/// old program is kept next to it so `rollback` can bring it back.
#[cfg(target_os = "linux")]
pub async fn apply(dl: &Downloader, current: &str, channel: &str) -> Result<String, CoreError> {
    let exe = std::env::current_exe()?;
    apply_to(dl, current, channel, &exe).await
}

/// Same as `apply`, for any target file (tests use a temporary one).
#[cfg(target_os = "linux")]
pub async fn apply_to(
    dl: &Downloader,
    current: &str,
    channel: &str,
    target: &std::path::Path,
) -> Result<String, CoreError> {
    use crate::download::{Hash, Job};
    use std::fs;

    let info = check(dl, current, channel).await?;
    if !info.newer {
        return Ok(format!("kokomc {current} is already the latest release"));
    }
    let ver = info.tag.trim_start_matches('v').to_string();
    let name = binary_name().ok_or_else(|| {
        CoreError::Invalid(format!(
            "no Linux build for this CPU, download {} from {}",
            info.tag, info.url
        ))
    })?;
    let dir = target
        .parent()
        .ok_or_else(|| CoreError::Invalid("cannot find the install folder".into()))?;
    // Packaged installs (deb, rpm, AppImage) are not ours to write to.
    let probe = dir.join(".kokomc-write-test");
    if fs::write(&probe, b"").is_err() {
        return Err(CoreError::Invalid(format!(
            "{} is not writable, so kokomc cannot replace itself here. Update with your package manager or download {} from {}",
            dir.display(),
            info.tag,
            info.url
        )));
    }
    let _ = fs::remove_file(&probe);

    let base = download_base(&info.tag);
    let mut want = None;
    let mut last = String::from("no checksum file found");
    for f in SUMS_FILES {
        match dl
            .get_text(&format!("{base}/{f}"), NetPurpose::UpdateCheck)
            .await
        {
            Ok(text) => {
                if let Some(h) = find_sha(&text, name) {
                    want = Some(h);
                    break;
                }
                last = format!("{f} does not list {name}");
            }
            Err(e) => last = format!("{f}: {e}"),
        }
    }
    let want = want.ok_or_else(|| {
        CoreError::Invalid(format!("no checksum for {name} in {} ({last})", info.tag))
    })?;

    let tmp = std::env::temp_dir().join(format!("kokomc-update-{ver}"));
    fs::create_dir_all(&tmp)?;
    let fresh = tmp.join(name);
    let mut job = Job::new(format!("{base}/{name}"), &fresh, NetPurpose::UpdateCheck);
    job.hash = Some(Hash::Sha256(want));
    dl.run(vec![job], None)
        .await
        .map_err(|e| CoreError::Invalid(format!("download failed: {e}")))?;

    // The new program must start and say which version it is. This also catches a build for
    // the wrong CPU.
    {
        use std::os::unix::fs::PermissionsExt;
        fs::set_permissions(&fresh, fs::Permissions::from_mode(0o755))?;
    }
    let out = std::process::Command::new(&fresh)
        .arg("--version")
        .output()?;
    let said = String::from_utf8_lossy(&out.stdout);
    if !out.status.success() || !said.contains(&ver) {
        let _ = fs::remove_dir_all(&tmp);
        return Err(CoreError::Invalid(format!(
            "the download does not report {ver} (it said {:?}); nothing was replaced",
            said.lines().next().unwrap_or("")
        )));
    }

    // Replacing by rename leaves a running process alone, so a game in progress is not
    // disturbed. The old file stays as <name>.koko-old.
    let backup = target.with_extension("koko-old");
    let step = (|| -> Result<(), CoreError> {
        fs::copy(target, &backup)?;
        staged_replace(&fresh, target)
    })();
    let _ = fs::remove_dir_all(&tmp);
    if let Err(e) = step {
        if backup.is_file() {
            let _ = fs::rename(&backup, target);
        }
        return Err(CoreError::Invalid(format!(
            "update failed, the previous version is back in place: {e}"
        )));
    }
    Ok(format!(
        "updated to {}. Restart kokomc to use it. Undo with `kokomc update --rollback`.",
        info.tag
    ))
}

/// Put back the program that the last update replaced.
#[cfg(target_os = "linux")]
pub fn rollback(target: &std::path::Path) -> Result<String, CoreError> {
    let backup = target.with_extension("koko-old");
    if !backup.is_file() {
        return Err(CoreError::NotFound("a kept previous version".into()));
    }
    staged_replace(&backup, target)?;
    std::fs::remove_file(&backup)?;
    Ok("the previous version is back. Restart kokomc to use it.".into())
}

#[cfg(not(target_os = "linux"))]
pub fn rollback(_target: &std::path::Path) -> Result<String, CoreError> {
    Err(CoreError::Invalid(
        "rollback is only available where self-update is, on Linux".into(),
    ))
}

#[cfg(not(target_os = "linux"))]
pub async fn apply(dl: &Downloader, current: &str, channel: &str) -> Result<String, CoreError> {
    let info = check(dl, current, channel).await?;
    if info.newer {
        Err(CoreError::Invalid(format!(
            "self-update is only automatic on Linux; download {} from {}",
            info.tag, info.url
        )))
    } else {
        Ok(format!("kokomc {current} is already the latest release"))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sums_lookup() {
        let sums = "aaa111  kokomc-0.1.2-linux-x86_64.tar.gz\nbbb222 *other.deb\n";
        assert_eq!(
            find_sha(sums, "kokomc-0.1.2-linux-x86_64.tar.gz"),
            Some("aaa111".to_string())
        );
        assert_eq!(find_sha(sums, "other.deb"), Some("bbb222".to_string()));
        assert_eq!(find_sha(sums, "missing"), None);
    }

    #[test]
    fn binary_name_matches_the_release_asset() {
        // The release workflow uploads `kokomc-linux-x86_64` and lists it in SHA256SUMS.txt.
        if std::env::consts::ARCH == "x86_64" {
            assert_eq!(binary_name(), Some("kokomc-linux-x86_64"));
        } else {
            assert_eq!(binary_name(), None);
        }
        assert_eq!(SUMS_FILES[0], "SHA256SUMS.txt");
    }

    #[test]
    fn channel_picks_the_right_release() {
        let v: serde_json::Value = serde_json::from_str(
            r#"[{"tag_name":"0.0.6","prerelease":true},{"tag_name":"0.0.5","draft":true},{"tag_name":"0.0.4","prerelease":false},{"tag_name":"0.0.3","prerelease":true}]"#,
        )
        .unwrap();
        assert_eq!(pick_release(&v, "beta").unwrap()["tag_name"], "0.0.6");
        assert_eq!(pick_release(&v, "stable").unwrap()["tag_name"], "0.0.4");
        let only_pre: serde_json::Value =
            serde_json::from_str(r#"[{"tag_name":"0.0.6","prerelease":true}]"#).unwrap();
        assert!(pick_release(&only_pre, "stable").is_none());
        let one: serde_json::Value = serde_json::from_str(r#"{"tag_name":"9.9.9"}"#).unwrap();
        assert_eq!(pick_release(&one, "stable").unwrap()["tag_name"], "9.9.9");
    }

    #[test]
    fn version_compare() {
        assert_eq!(version_parts("v0.1.2"), Some((0, 1, 2)));
        assert_eq!(version_parts("0.1"), Some((0, 1, 0)));
        assert!(version_parts("v0.2.0") > version_parts("0.1.9"));
        assert_eq!(version_parts("nope"), None);
    }

    /// The whole update path against a local mirror: release list, checksums, download,
    /// the version check, the swap, and the rollback. Uses a temporary target file, never
    /// the test program itself.
    #[cfg(target_os = "linux")]
    #[test]
    fn update_and_rollback_against_a_local_mirror() {
        use sha2::{Digest, Sha256};
        use std::io::{Read, Write};
        if binary_name().is_none() {
            return;
        }
        let new_bin = b"#!/bin/sh\necho kokomc 9.9.9\n".to_vec();
        let sum: String = Sha256::digest(&new_bin)
            .iter()
            .map(|b| format!("{b:02x}"))
            .collect();
        let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        let port = listener.local_addr().unwrap().port();
        let list =
            r#"[{"tag_name":"9.9.9","html_url":"http://x/r","prerelease":true}]"#.to_string();
        let sums = format!("{sum}  kokomc-linux-x86_64\n");
        let served = new_bin.clone();
        std::thread::spawn(move || {
            for stream in listener.incoming().flatten().take(8) {
                let mut stream = stream;
                let mut buf = [0u8; 2048];
                let n = stream.read(&mut buf).unwrap_or(0);
                let head = String::from_utf8_lossy(&buf[..n]).to_string();
                let path = head.split_whitespace().nth(1).unwrap_or("/").to_string();
                let (code, body): (&str, Vec<u8>) = if path.starts_with("/api") {
                    ("200 OK", list.clone().into_bytes())
                } else if path.ends_with("/SHA256SUMS.txt") {
                    ("200 OK", sums.clone().into_bytes())
                } else if path.ends_with("/kokomc-linux-x86_64") {
                    ("200 OK", served.clone())
                } else {
                    ("404 Not Found", Vec::new())
                };
                let _ = write!(
                    stream,
                    "HTTP/1.1 {code}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
                    body.len()
                );
                let _ = stream.write_all(&body);
            }
        });
        std::env::set_var("KOKOMC_UPDATE_API", format!("http://127.0.0.1:{port}/api"));
        std::env::set_var(
            "KOKOMC_UPDATE_BASE",
            format!("http://127.0.0.1:{port}/files"),
        );
        let dir = tempfile::tempdir().unwrap();
        let target = dir.path().join("kokomc");
        std::fs::write(&target, b"old program").unwrap();
        let dl = Downloader::new(1, "kokomc-test", crate::settings::NetRules::all()).unwrap();
        let rt = tokio::runtime::Builder::new_current_thread()
            .enable_all()
            .build()
            .unwrap();
        let msg = rt
            .block_on(apply_to(&dl, "0.0.1", "beta", &target))
            .unwrap();
        assert!(msg.contains("9.9.9"), "{msg}");
        assert_eq!(std::fs::read(&target).unwrap(), new_bin);
        assert_eq!(
            std::fs::read(dir.path().join("kokomc.koko-old")).unwrap(),
            b"old program"
        );
        rollback(&target).unwrap();
        assert_eq!(std::fs::read(&target).unwrap(), b"old program");
        assert!(!dir.path().join("kokomc.koko-old").exists());
        assert!(rollback(&target).is_err());
        // Already current: nothing is touched.
        let again = rt
            .block_on(apply_to(&dl, "9.9.9", "beta", &target))
            .unwrap();
        assert!(again.contains("already"), "{again}");
    }
}
