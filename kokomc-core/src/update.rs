//! Check GitHub for a newer release of the launcher itself.

use crate::download::Downloader;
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

/// The release tarball name for this CPU.
pub fn tarball_name(ver: &str) -> Option<String> {
    let arch = match std::env::consts::ARCH {
        "x86_64" => "x86_64",
        "aarch64" => "aarch64",
        _ => return None,
    };
    Some(format!("kokomc-{ver}-linux-{arch}.tar.gz"))
}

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
        .get_text(&latest_url())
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

#[cfg(target_os = "linux")]
fn find_file(root: &std::path::Path, name: &str, depth: u8) -> Option<std::path::PathBuf> {
    if depth == 0 {
        return None;
    }
    for e in std::fs::read_dir(root).ok()?.flatten() {
        let p = e.path();
        if p.is_dir() {
            if let Some(f) = find_file(&p, name, depth - 1) {
                return Some(f);
            }
        } else if e.file_name() == name {
            return Some(p);
        }
    }
    None
}

/// Download and apply the newest release over the running binaries.
/// Linux tarball installs only; other platforms get the release page to
/// download by hand. Verifies the tarball against the release's SHA256SUMS
/// before touching anything.
#[cfg(target_os = "linux")]
pub async fn apply(dl: &Downloader, current: &str, channel: &str) -> Result<String, CoreError> {
    use crate::download::{Hash, Job};
    use std::fs;

    let info = check(dl, current, channel).await?;
    if !info.newer {
        return Ok(format!("koko {current} is already the latest release"));
    }
    let ver = info.tag.trim_start_matches('v');
    let base = download_base(&info.tag);
    let sums = dl
        .get_text(&format!("{base}/SHA256SUMS"))
        .await
        .map_err(|e| CoreError::Invalid(format!("could not fetch SHA256SUMS: {e}")))?;
    let tarname = tarball_name(ver).ok_or_else(|| {
        CoreError::Invalid("no release build for this CPU, download from the release page".into())
    })?;
    let want = find_sha(&sums, &tarname)
        .ok_or_else(|| CoreError::Invalid(format!("{tarname} not in SHA256SUMS")))?;

    let tmp = std::env::temp_dir().join(format!("koko-self-update-{ver}"));
    fs::create_dir_all(&tmp)?;
    let tarpath = tmp.join(&tarname);
    let mut job = Job::new(format!("{base}/{tarname}"), &tarpath);
    job.hash = Some(Hash::Sha256(want));
    dl.run(vec![job], None)
        .await
        .map_err(|e| CoreError::Invalid(format!("download failed: {e}")))?;

    let root = tmp.join("x");
    let f = fs::File::open(&tarpath)?;
    tar::Archive::new(flate2::read::GzDecoder::new(f))
        .unpack(&root)
        .map_err(CoreError::Io)?;

    let exe = std::env::current_exe()?;
    let dir = exe
        .parent()
        .ok_or_else(|| CoreError::Invalid("cannot find the install folder".into()))?
        .to_path_buf();
    // Packaged installs (deb, rpm) live in folders only root can write; the
    // package manager owns those, so say so instead of failing halfway.
    let probe = dir.join(".koko-write-test");
    if fs::write(&probe, b"").is_err() {
        return Err(CoreError::Invalid(format!(
            "{} is not writable, so kokomc cannot replace itself here. Update with your package manager or download {} from {}",
            dir.display(),
            info.tag,
            info.url
        )));
    }
    let _ = fs::remove_file(&probe);

    // Every replacement is verified before anything is swapped.
    let mut plan = Vec::new();
    for name in ["kokomc"] {
        let target = dir.join(name);
        if !target.exists() {
            continue;
        }
        let new = find_file(&root, name, 4)
            .ok_or_else(|| CoreError::Invalid(format!("{name} not in the tarball")))?;
        plan.push((target, new, name));
    }
    if plan.is_empty() {
        return Err(CoreError::Invalid(
            "found no installed binaries to replace".into(),
        ));
    }
    // The CLI can say its own version without a display: it must report the
    // release we just downloaded, which also catches a wrong-CPU build.
    if let Some((_, new, _)) = plan.iter().find(|(_, _, n)| *n == "koko") {
        use std::os::unix::fs::PermissionsExt;
        fs::set_permissions(new, fs::Permissions::from_mode(0o755))?;
        let out = std::process::Command::new(new).arg("--version").output()?;
        let said = String::from_utf8_lossy(&out.stdout);
        if !out.status.success() || !said.contains(ver) {
            return Err(CoreError::Invalid(format!(
                "the downloaded koko does not report {ver} (it said {:?}); nothing was replaced",
                said.lines().next().unwrap_or("")
            )));
        }
    }

    // Swap with a backup of each old binary; undo everything if one fails.
    // Replacing by rename leaves a running process untouched, so a launch in
    // progress keeps going on the old copy.
    let mut swapped: Vec<(std::path::PathBuf, std::path::PathBuf)> = Vec::new();
    let mut done = Vec::new();
    for (target, new, _) in &plan {
        let backup = target.with_extension("koko-old");
        let step = (|| -> Result<(), CoreError> {
            fs::copy(target, &backup)?;
            staged_replace(new, target)?;
            Ok(())
        })();
        match step {
            Ok(()) => {
                swapped.push((target.clone(), backup));
                done.push(target.display().to_string());
            }
            Err(e) => {
                for (t, b) in &swapped {
                    let _ = fs::rename(b, t);
                }
                let _ = fs::remove_file(&backup);
                return Err(CoreError::Invalid(format!(
                    "update failed on {}, previous version restored: {e}",
                    target.display()
                )));
            }
        }
    }
    for (_, b) in &swapped {
        let _ = fs::remove_file(b);
    }
    fs::remove_dir_all(&tmp).ok();
    Ok(format!(
        "updated to {} ({}); it takes effect the next time you start kokomc",
        info.tag,
        done.join(", ")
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
        Ok(format!("koko {current} is already the latest release"))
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
    fn tarball_name_follows_the_cpu() {
        let n = tarball_name("0.1.7").unwrap();
        assert!(n.starts_with("kokomc-0.1.7-linux-"));
        assert!(n.ends_with(".tar.gz"));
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
}
