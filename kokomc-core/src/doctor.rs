//! Health checks behind `kokomc doctor`. Each check reports a plain result and, when it fails, what to do.

use crate::download::Downloader;
use crate::settings::NetPurpose;
use crate::{bedrock::Backend, instance::Instance, java, layout::Layout};
use std::fs;
use std::path::Path;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Level {
    Ok,
    Warn,
    Fail,
}

#[derive(Debug, Clone)]
pub struct Check {
    pub name: &'static str,
    pub level: Level,
    pub detail: String,
    /// What the user can do about it. Empty when the check passed.
    pub fix: String,
}

fn check(name: &'static str, level: Level, detail: impl Into<String>, fix: &str) -> Check {
    Check {
        name,
        level,
        detail: detail.into(),
        fix: fix.to_string(),
    }
}

/// Whether the data folder exists and can be written to.
pub fn data_dir(layout: &Layout) -> Check {
    let root = layout.root();
    if let Err(e) = fs::create_dir_all(root) {
        return check(
            "data folder",
            Level::Fail,
            format!("{}: {e}", root.display()),
            "Pick a folder you own with --data-dir or KOKO_DATA_DIR.",
        );
    }
    let probe = root.join(".koko-write-test");
    match fs::write(&probe, b"x").and_then(|()| fs::remove_file(&probe)) {
        Ok(()) => check("data folder", Level::Ok, root.display().to_string(), ""),
        Err(e) => check(
            "data folder",
            Level::Fail,
            format!("{} is not writable: {e}", root.display()),
            "Fix the folder permissions or choose another folder.",
        ),
    }
}

/// Java installs the launcher can see, and whether the common majors are covered.
pub async fn java_installs(layout: &Layout) -> Check {
    let found = java::detect(layout).await;
    if found.is_empty() {
        return check(
            "java",
            Level::Warn,
            "no Java found",
            "Nothing to do: kokomc downloads the right Java the first time you play. Install one yourself to skip that.",
        );
    }
    let list: Vec<String> = found
        .iter()
        .map(|j| {
            format!(
                "{} ({})",
                j.major,
                if j.managed { "managed" } else { "system" }
            )
        })
        .collect();
    check("java", Level::Ok, list.join(", "), "")
}

/// Instances whose config cannot be read.
pub fn instances(layout: &Layout) -> Check {
    let all = Instance::list(&layout.instances());
    let bad: Vec<String> = all
        .iter()
        .filter_map(|r| r.as_ref().err().map(ToString::to_string))
        .collect();
    if bad.is_empty() {
        check(
            "instances",
            Level::Ok,
            format!("{} readable", all.len()),
            "",
        )
    } else {
        check(
            "instances",
            Level::Fail,
            bad.join("; "),
            "Open the instance folder and repair or delete the instance.cfg that fails to parse.",
        )
    }
}

/// Whether the launcher can reach Mojang's metadata server.
pub async fn network(dl: &Downloader) -> Check {
    // Offline mode is a setting a person turns on, not a fault. Nothing was fetched, so the row says
    // that instead of FAIL with a firewall to check: on 0.1.164 a healthy machine in offline mode
    // printed FAIL and  exited 1 because of the setting it was asked to use.
    if dl.offline() {
        return check(
            "network",
            Level::Warn,
            "offline mode is on, so nothing was fetched",
            "Turn offline mode off in settings to check the network.",
        );
    }
    match dl
        .get_text(
            "https://piston-meta.mojang.com/mc/game/version_manifest_v2.json",
            NetPurpose::VersionManifest,
        )
        .await
    {
        Ok(t) if t.contains("latest") => {
            check("network", Level::Ok, "Mojang metadata reachable", "")
        }
        Ok(_) => check(
            "network",
            Level::Warn,
            "Mojang metadata answered with something unexpected",
            "A proxy or captive portal may be in the way.",
        ),
        Err(e) => check(
            "network",
            Level::Fail,
            e.to_string(),
            "Check your connection, proxy and firewall.",
        ),
    }
}

/// Free space on the filesystem that holds the data folder.
pub fn disk_space(layout: &Layout) -> Check {
    match free_bytes(layout.root()) {
        None => check(
            "disk space",
            Level::Ok,
            "free space not measurable here",
            "",
        ),
        Some(b) if b < (512 << 20) => check(
            "disk space",
            Level::Fail,
            format!("{:.1} GiB free", b as f64 / f64::from(1 << 30)),
            "Almost no room left. Free disk space before playing or downloading.",
        ),
        Some(b) if b < (4 << 30) => check(
            "disk space",
            Level::Warn,
            format!("{:.1} GiB free", b as f64 / f64::from(1 << 30)),
            "Modded instances and Java downloads need a few GiB. Free some space.",
        ),
        Some(b) => check(
            "disk space",
            Level::Ok,
            format!("{:.1} GiB free", b as f64 / f64::from(1 << 30)),
            "",
        ),
    }
}

/// Available bytes on the filesystem holding `p`, from `df -kP`. None where
/// `df` is missing (Windows) or its output is not what POSIX promises.
fn free_bytes(p: &Path) -> Option<u64> {
    let out = std::process::Command::new("df")
        .args(["-kP"])
        .arg(p)
        .output()
        .ok()?;
    let text = String::from_utf8(out.stdout).ok()?;
    let kb: u64 = text
        .lines()
        .last()?
        .split_whitespace()
        .nth(3)?
        .parse()
        .ok()?;
    Some(kb * 1024)
}

/// Mod jars that do not open as valid zip archives.
pub fn corrupt_mods(layout: &Layout) -> Check {
    let mut bad = Vec::new();
    for r in Instance::list(&layout.instances()) {
        let Ok(inst) = r else { continue };
        let Ok(rd) = fs::read_dir(inst.mods_dir()) else {
            continue;
        };
        for e in rd.flatten() {
            let p = e.path();
            let is_jar = p.extension().is_some_and(|x| x == "jar");
            if !is_jar {
                continue;
            }
            let ok = fs::File::open(&p)
                .map_err(|e| e.to_string())
                .and_then(|f| zip::ZipArchive::new(f).map_err(|e| e.to_string()))
                .is_ok();
            if !ok {
                bad.push(format!(
                    "{}/{}",
                    inst.config.name,
                    e.file_name().to_string_lossy()
                ));
            }
        }
    }
    if bad.is_empty() {
        check("mod files", Level::Ok, "all mod jars readable", "")
    } else {
        check(
            "mod files",
            Level::Warn,
            format!("corrupt: {}", bad.join(", ")),
            "Delete the broken jar and install the mod again.",
        )
    }
}

/// Graphics cards visible under /sys/class/drm, or a hint when none are.
pub fn gpu() -> Check {
    let drm = Path::new("/sys/class/drm");
    let mut names = Vec::new();
    if let Ok(rd) = fs::read_dir(drm) {
        for e in rd.flatten() {
            let n = e.file_name().to_string_lossy().into_owned();
            // card0, card1, ... (skip card0-DP-1 style connector entries)
            if n.starts_with("card") && n[4..].chars().all(|c| c.is_ascii_digit()) {
                let uevent = e.path().join("device/uevent");
                if let Ok(text) = fs::read_to_string(uevent) {
                    let driver = text
                        .lines()
                        .find_map(|l| l.strip_prefix("DRIVER="))
                        .unwrap_or("unknown");
                    names.push(format!("{n} ({driver})"));
                }
            }
        }
    }
    names.sort();
    if names.is_empty() {
        check(
            "gpu",
            Level::Warn,
            "no graphics card visible",
            "The game needs working GPU drivers. On a VM or server this warning is expected.",
        )
    } else {
        check("gpu", Level::Ok, names.join(", "), "")
    }
}

pub async fn run_all(layout: &Layout, dl: &Downloader) -> Vec<Check> {
    let mut v = run_basic(layout, dl).await;
    v.extend(bedrock_extra(layout));
    v
}

async fn run_basic(layout: &Layout, dl: &Downloader) -> Vec<Check> {
    vec![
        data_dir(layout),
        disk_space(layout),
        gpu(),
        display(),
        accounts(layout),
        instances(layout),
        corrupt_mods(layout),
        bedrock(layout),
        java_installs(layout).await,
        network(dl).await,
    ]
}

/// Linux only: is there a display for the game window, and which kind.
pub fn display() -> Check {
    display_from(
        std::env::var("WAYLAND_DISPLAY").ok().as_deref(),
        std::env::var("DISPLAY").ok().as_deref(),
    )
}

fn display_from(wayland: Option<&str>, x11: Option<&str>) -> Check {
    if !cfg!(target_os = "linux") {
        return check("display", Level::Ok, "desktop session", "");
    }
    let set = |v: Option<&str>| v.is_some_and(|s| !s.is_empty());
    match (set(wayland), set(x11)) {
        (true, true) => check("display", Level::Ok, "Wayland with XWayland", ""),
        (true, false) => check(
            "display",
            Level::Warn,
            "Wayland without XWayland",
            "Minecraft 1.21 and older run through X11. Install XWayland, or the game window may not open.",
        ),
        (false, true) => check("display", Level::Ok, "X11", ""),
        (false, false) => check(
            "display",
            Level::Warn,
            "no display found",
            "Launching a game needs a desktop session. Headless commands such as `kokomc doctor` still work.",
        ),
    }
}

/// Is there an account to launch with, and is it offline or Microsoft.
pub fn accounts(layout: &Layout) -> Check {
    match crate::accounts::Accounts::load(&layout.accounts_file()) {
        Ok(a) => match a.active_account() {
            Some(r) => check(
                "account",
                Level::Ok,
                format!("{} ({} saved)", r.name, a.accounts.len()),
                "",
            ),
            None => check(
                "account",
                Level::Warn,
                "no account yet",
                "Add a local profile (`kokomc account add-offline NAME`) or sign in with `kokomc login`.",
            ),
        },
        Err(e) => check(
            "account",
            Level::Fail,
            format!("accounts file unreadable: {e}"),
            "Move accounts.json aside and add the account again.",
        ),
    }
}

/// Bedrock support: mcpelauncher presence plus the CPU features it needs.
pub fn bedrock(layout: &Layout) -> Check {
    match crate::bedrock::detect(&layout.root) {
        Some(b) if crate::bedrock::game_ready(&layout.root) => check(
            "bedrock",
            Level::Ok,
            format!("{}, game files imported", b.label()),
            "",
        ),
        Some(b) => check(
            "bedrock",
            Level::Warn,
            format!("{}, no game files yet", b.label()),
            "import your own Minecraft Bedrock APK once: koko bedrock-import PATH.apk",
        ),
        None => {
            let (missing, cpu_ok) = crate::bedrock::cpu_features();
            if !cpu_ok {
                check(
                    "bedrock",
                    Level::Fail,
                    format!("this CPU lacks: {}", missing.join(", ")),
                    "mcpelauncher needs SSSE3/SSE4.1/SSE4.2/POPCNT; Bedrock cannot run here",
                )
            } else {
                check(
                    "bedrock",
                    Level::Warn,
                    "mcpelauncher not set up yet; pressing play on a Bedrock instance downloads it",
                    crate::bedrock::INSTALL_HINT,
                )
            }
        }
    }
}

/// Pull "ES 3.2" or "4.6" out of glxinfo/eglinfo text. Returns (is_es, major, minor).
pub fn parse_gl_version(text: &str) -> Option<(bool, u32, u32)> {
    let num = |l: &str| -> Option<(u32, u32)> {
        let rest = l.split_once(':')?.1;
        let tok = rest
            .split_whitespace()
            .find(|t| t.contains('.') && t.chars().next().is_some_and(|c| c.is_ascii_digit()))?;
        let mut it = tok.split('.');
        Some((it.next()?.parse().ok()?, it.next()?.parse().ok()?))
    };
    for l in text.lines() {
        if l.starts_with("OpenGL ES profile version string") {
            let (a, b) = num(l)?;
            return Some((true, a, b));
        }
    }
    for l in text.lines() {
        if l.starts_with("OpenGL version string")
            || l.starts_with("OpenGL core profile version string")
        {
            let (a, b) = num(l)?;
            return Some((false, a, b));
        }
    }
    None
}

/// Names of libraries `ldd` could not find.
pub fn missing_libs(ldd_output: &str) -> Vec<String> {
    ldd_output
        .lines()
        .filter(|l| l.contains("not found"))
        .filter_map(|l| l.split("=>").next())
        .map(|s| s.trim().to_string())
        .collect()
}

fn run_text(prog: &str, args: &[&str]) -> Option<String> {
    let o = std::process::Command::new(prog).args(args).output().ok()?;
    Some(format!(
        "{}{}",
        String::from_utf8_lossy(&o.stdout),
        String::from_utf8_lossy(&o.stderr)
    ))
}

/// Extra Linux checks for Bedrock, shown when the client is set up or a Bedrock instance exists:
/// CPU, OpenGL, glibc, libraries the client needs, audio. The APK build against the client
/// version is not checked (the extracted game carries no readable version).
pub fn bedrock_extra(layout: &Layout) -> Vec<Check> {
    if !cfg!(target_os = "linux") {
        return Vec::new();
    }
    let has_inst = Instance::list(&layout.instances())
        .into_iter()
        .flatten()
        .any(|i| i.is_bedrock());
    let backend = crate::bedrock::detect(&layout.root);
    if !has_inst && backend.is_none() {
        return Vec::new();
    }
    let mut out = Vec::new();
    let (missing, cpu_ok) = crate::bedrock::cpu_features();
    out.push(if cpu_ok {
        check(
            "bedrock cpu",
            Level::Ok,
            "SSSE3, SSE4.1, SSE4.2 and POPCNT present",
            "",
        )
    } else {
        check(
            "bedrock cpu",
            Level::Fail,
            format!("missing {}", missing.join(", ")),
            "Bedrock needs these CPU features; use a newer machine",
        )
    });
    let gl = run_text("glxinfo", &["-B"])
        .or_else(|| run_text("eglinfo", &["-B"]))
        .and_then(|t| parse_gl_version(&t));
    out.push(match gl {
        Some((true, a, _)) if a < 3 => check("bedrock gl", Level::Warn, format!("OpenGL ES {a}.x"), "Recent Bedrock needs OpenGL ES 3.0; update Mesa or the GPU driver, or try --bedrock-gles on"),
        Some((es, a, b)) => check("bedrock gl", Level::Ok, format!("OpenGL{} {a}.{b}", if es { " ES" } else { "" }), ""),
        None => check("bedrock gl", Level::Warn, "could not read the OpenGL version", "Install mesa-utils (glxinfo) so kokomc can check it"),
    });
    if let Some(t) = run_text("ldd", &["--version"]) {
        let first = t.lines().next().unwrap_or("").to_string();
        out.push(check("bedrock glibc", Level::Ok, first, ""));
    }
    if let Some(b) = &backend {
        let client = b.client();
        let mut c = std::process::Command::new("ldd");
        c.arg(&client);
        if let Backend::Bundled(r) | Backend::Managed(r) = b {
            let existing = std::env::var_os("LD_LIBRARY_PATH").unwrap_or_default();
            let mut paths = vec![r.join("usr/lib")];
            paths.extend(std::env::split_paths(&existing));
            if let Ok(j) = std::env::join_paths(paths) {
                c.env("LD_LIBRARY_PATH", j);
            }
        }
        if let Ok(o) = c.output() {
            let text = String::from_utf8_lossy(&o.stdout).into_owned();
            let miss = missing_libs(&text);
            out.push(if miss.is_empty() {
                check("bedrock libs", Level::Ok, "every library the client needs was found", "")
            } else {
                check("bedrock libs", if has_inst { Level::Fail } else { Level::Warn }, format!("missing {}", miss.join(", ")), "Install these libraries with your package manager (names are usually lib<name> or lib<name>-dev)")
            });
        }
    }
    let rt = std::env::var("XDG_RUNTIME_DIR").unwrap_or_default();
    let audio = !rt.is_empty()
        && (std::path::Path::new(&rt).join("pulse/native").exists()
            || std::path::Path::new(&rt).join("pipewire-0").exists());
    out.push(if audio {
        check("bedrock audio", Level::Ok, "PulseAudio or PipeWire socket found", "")
    } else {
        check("bedrock audio", Level::Warn, "no PulseAudio or PipeWire socket", "Start your sound server, or run `kokomc instance set <id> --bedrock-no-audio on` to start without sound")
    });
    out
}

/// Replace secret-looking string values in a JSON value, in place and recursively.
/// A key counts as secret when it contains token, secret, password, key, client_id or auth.
pub fn redact_secrets(v: &mut serde_json::Value) {
    const SECRET: [&str; 6] = ["token", "secret", "password", "key", "client_id", "auth"];
    match v {
        serde_json::Value::Object(map) => {
            for (k, val) in map.iter_mut() {
                let lk = k.to_ascii_lowercase();
                let secret = SECRET.iter().any(|s| lk.contains(s));
                match val {
                    serde_json::Value::String(s) if secret && !s.is_empty() => {
                        *s = "<redacted>".to_string();
                    }
                    other => redact_secrets(other),
                }
            }
        }
        serde_json::Value::Array(items) => items.iter_mut().for_each(redact_secrets),
        _ => {}
    }
}

/// Remove `user:password@` from a URL, keeping the scheme and host.
pub fn scrub_url_credentials(url: &str) -> String {
    if let Some((scheme, rest)) = url.split_once("://") {
        if let Some((_creds, host)) = rest.split_once('@') {
            return format!("{scheme}://<redacted>@{host}");
        }
    }
    url.to_string()
}

/// Write a local diagnostics bundle: the doctor results, system info, the settings
/// with secrets removed and the instance list, as a zip in `<data>/doctor`.
/// Local only - kokomc sends nothing anywhere. Accounts, tokens and logs are never included.
pub fn bundle(
    layout: &Layout,
    settings: &crate::settings::Settings,
    checks: &[Check],
) -> Result<std::path::PathBuf, crate::CoreError> {
    use std::io::Write;
    let dir = layout.root().join("doctor");
    fs::create_dir_all(&dir)?;
    let stamp = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_millis())
        .unwrap_or(0);
    let path = dir.join(format!("koko-doctor-{stamp}.zip"));
    let mut z = zip::ZipWriter::new(fs::File::create(&path)?);
    let opts = zip::write::SimpleFileOptions::default()
        .compression_method(zip::CompressionMethod::Deflated);
    let mut put = |name: &str, body: &str| -> Result<(), crate::CoreError> {
        z.start_file(name, opts)
            .map_err(|e| crate::CoreError::Invalid(e.to_string()))?;
        z.write_all(body.as_bytes())?;
        Ok(())
    };

    let home = std::env::var_os("HOME")
        .map(std::path::PathBuf::from)
        .unwrap_or_default();
    let mut doc = String::new();
    for c in checks {
        let level = match c.level {
            Level::Ok => "ok  ",
            Level::Warn => "warn",
            Level::Fail => "FAIL",
        };
        doc.push_str(&format!("{level}  {}: {}\n", c.name, c.detail));
        if !c.fix.is_empty() {
            doc.push_str(&format!("  fix: {}\n", c.fix));
        }
    }
    put("doctor.txt", &crate::export::redact(&doc, &home))?;

    let sys = format!(
        "koko {}\nos: {} {}\ndata: {}\n",
        env!("CARGO_PKG_VERSION"),
        std::env::consts::OS,
        std::env::consts::ARCH,
        layout.root().display()
    );
    put("system.txt", &crate::export::redact(&sys, &home))?;

    let mut scrubbed = settings.clone();
    scrubbed.proxy = scrub_url_credentials(&scrubbed.proxy);
    let mut sj =
        serde_json::to_value(&scrubbed).map_err(|e| crate::CoreError::Config(e.to_string()))?;
    redact_secrets(&mut sj);
    put(
        "settings.json",
        &serde_json::to_string_pretty(&sj).map_err(|e| crate::CoreError::Config(e.to_string()))?,
    )?;

    let mut list = String::new();
    for r in Instance::list(&layout.instances()) {
        match r {
            Ok(i) => list.push_str(&format!(
                "{}  {}  {}  {:?}  {:?}\n",
                i.id, i.config.name, i.config.mc_version, i.config.edition, i.config.loader
            )),
            Err(e) => list.push_str(&format!("unreadable: {e}\n")),
        }
    }
    put("instances.txt", &list)?;

    z.finish()
        .map_err(|e| crate::CoreError::Invalid(e.to_string()))?;
    Ok(path)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn gl_version_parses_es_and_desktop() {
        let es = "OpenGL version string: 4.6 (Compatibility Profile) Mesa 24.0\nOpenGL ES profile version string: OpenGL ES 3.2 Mesa 24.0\n";
        assert_eq!(parse_gl_version(es), Some((true, 3, 2)));
        assert_eq!(
            parse_gl_version("OpenGL version string: 4.5 (Core) Mesa\n"),
            Some((false, 4, 5))
        );
        assert_eq!(parse_gl_version("nothing"), None);
    }

    #[test]
    fn ldd_missing_libraries_are_named() {
        let t = "\tlibc.so.6 => /lib/libc.so.6 (0x1)\n\tlibpng16.so.16 => not found\n\tlibz.so.1 => not found\n";
        assert_eq!(missing_libs(t), vec!["libpng16.so.16", "libz.so.1"]);
        assert!(missing_libs("").is_empty());
    }

    #[test]
    fn data_dir_check_passes_on_a_temp_folder() {
        let t = tempfile::tempdir().unwrap();
        let c = data_dir(&Layout::new(t.path().to_path_buf()));
        assert_eq!(c.level, Level::Ok);
        assert!(!t.path().join(".koko-write-test").exists());
    }

    #[tokio::test]
    async fn offline_mode_is_not_a_network_failure() {
        let d = Downloader::new(2, "koko-test", crate::settings::NetRules::offline()).unwrap();
        let c = network(&d).await;
        assert_eq!(c.level, Level::Warn, "a setting is not a failure: {c:?}");
        assert!(c.detail.contains("offline mode is on"), "{}", c.detail);
        assert!(
            c.fix.contains("Turn offline mode off in settings"),
            "the fix names the setting: {}",
            c.fix
        );
        assert!(
            !c.fix.contains("firewall"),
            "a setting is not a firewall problem: {}",
            c.fix
        );
    }

    #[test]
    fn gpu_check_runs_and_says_something() {
        let c = gpu();
        assert!(!c.detail.is_empty());
    }

    #[test]
    fn disk_space_reports_on_a_real_folder() {
        let t = tempfile::tempdir().unwrap();
        let c = disk_space(&Layout::new(t.path().to_path_buf()));
        assert!(c.detail.contains("GiB") || c.detail.contains("not measurable"));
    }

    #[test]
    fn corrupt_mods_flags_a_broken_jar() {
        use crate::instance::{InstanceConfig, Loader, LoaderKind};
        let t = tempfile::tempdir().unwrap();
        let layout = Layout::new(t.path().to_path_buf());
        let cfg = InstanceConfig::new(
            "Pack",
            "1.21.4",
            Loader {
                kind: LoaderKind::Fabric,
                version: "0.16.9".into(),
            },
        );
        let inst = Instance::create(&layout.instances(), cfg).unwrap();
        fs::create_dir_all(inst.mods_dir()).unwrap();
        fs::write(inst.mods_dir().join("broken.jar"), b"not a zip").unwrap();
        let c = corrupt_mods(&layout);
        assert_eq!(c.level, Level::Warn);
        assert!(c.detail.contains("broken.jar"));
    }

    #[test]
    fn broken_instance_config_is_a_failure() {
        let t = tempfile::tempdir().unwrap();
        let layout = Layout::new(t.path().to_path_buf());
        let d = layout.instances().join("bad");
        fs::create_dir_all(&d).unwrap();
        fs::write(d.join("instance.cfg"), "{{{ not a config").unwrap();
        assert_eq!(instances(&layout).level, Level::Fail);
    }

    #[test]
    fn display_kinds() {
        if cfg!(target_os = "linux") {
            assert_eq!(display_from(None, None).level, Level::Warn);
            assert_eq!(display_from(None, Some(":0")).level, Level::Ok);
            assert_eq!(display_from(Some("wayland-0"), None).level, Level::Warn);
            assert_eq!(display_from(Some("wayland-0"), Some(":0")).level, Level::Ok);
        }
    }
    #[test]
    fn redact_secrets_hides_keys_and_keeps_plain_values() {
        let mut v = serde_json::json!({
            "theme": "dark",
            "curseforge_api_key": "abc123",
            "ms_client_id": "def456",
            "empty_key": "",
            "nested": { "access_token": "tok", "count": 3 }
        });
        redact_secrets(&mut v);
        assert_eq!(v["theme"], "dark");
        assert_eq!(v["curseforge_api_key"], "<redacted>");
        assert_eq!(v["ms_client_id"], "<redacted>");
        assert_eq!(v["empty_key"], "");
        assert_eq!(v["nested"]["access_token"], "<redacted>");
        assert_eq!(v["nested"]["count"], 3);
    }

    #[test]
    fn scrub_url_credentials_keeps_scheme_and_host() {
        assert_eq!(
            scrub_url_credentials("http://user:pass@localhost:8080"),
            "http://<redacted>@localhost:8080"
        );
        assert_eq!(
            scrub_url_credentials("socks5://localhost:1080"),
            "socks5://localhost:1080"
        );
        assert_eq!(scrub_url_credentials("no-scheme"), "no-scheme");
    }

    #[test]
    fn bundle_writes_a_zip_without_secrets() {
        let t = tempfile::tempdir().unwrap();
        let layout = Layout::new(t.path().to_path_buf());
        let settings = crate::settings::Settings {
            curseforge_api_key: "supersecret".into(),
            proxy: "http://user:pass@proxy.local:3128".into(),
            ..Default::default()
        };
        let checks = vec![check("data folder", Level::Ok, "/tmp/x", "")];
        let path = bundle(&layout, &settings, &checks).unwrap();
        let mut z = zip::ZipArchive::new(fs::File::open(&path).unwrap()).unwrap();
        let mut names: Vec<String> = (0..z.len())
            .map(|i| z.by_index(i).unwrap().name().unwrap().to_string())
            .collect();
        names.sort();
        assert_eq!(
            names,
            ["doctor.txt", "instances.txt", "settings.json", "system.txt"]
        );
        let mut body = String::new();
        use std::io::Read;
        z.by_name("settings.json")
            .unwrap()
            .read_to_string(&mut body)
            .unwrap();
        assert!(!body.contains("supersecret"));
        assert!(!body.contains("user:pass"));
        assert!(body.contains("<redacted>"));
        let mut doc = String::new();
        z.by_name("doctor.txt")
            .unwrap()
            .read_to_string(&mut doc)
            .unwrap();
        assert!(doc.contains("data folder"));
    }
}
