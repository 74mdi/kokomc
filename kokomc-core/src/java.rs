//! Finding Java on the machine and downloading managed Temurin runtimes.

use crate::download::{Downloader, Hash, Job};
use crate::layout::Layout;
use crate::settings::NetPurpose;
use crate::CoreError;
use serde::Deserialize;
use std::path::{Path, PathBuf};
use std::time::Duration;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct JavaInstall {
    pub path: PathBuf,
    pub major: u32,
    pub version: String,
    pub managed: bool,
}

/// Read the version from `java -version` output, which goes to stderr.
/// `openjdk version "21.0.5"` gives (21.0.5, 21) and `java version "1.8.0_392"` gives (1.8.0_392, 8).
pub fn parse_version_output(out: &str) -> Option<(String, u32)> {
    let line = out.lines().find(|l| l.contains(" version \""))?;
    let start = line.find('"')? + 1;
    let end = line[start..].find('"')? + start;
    let version = line[start..end].to_string();
    let mut parts = version.split(['.', '_', '-', '+']);
    let first: u32 = parts.next()?.parse().ok()?;
    let major = if first == 1 {
        parts.next()?.parse().ok()?
    } else {
        first
    };
    Some((version, major))
}

fn exe_name() -> &'static str {
    if cfg!(windows) {
        "java.exe"
    } else {
        "java"
    }
}

/// Run `java -version` and read the result. Returns None when it does not run or times out.
pub async fn probe(path: &Path, managed: bool) -> Option<JavaInstall> {
    let mut cmd = crate::platform::with_no_window_tokio(tokio::process::Command::new(path));
    cmd.arg("-version")
        .stdin(std::process::Stdio::null())
        .kill_on_drop(true);
    #[cfg(windows)]
    {
        cmd.creation_flags(0x0800_0000);
    }
    let out = tokio::time::timeout(Duration::from_secs(10), cmd.output())
        .await
        .ok()?
        .ok()?;
    let text =
        String::from_utf8_lossy(&out.stderr).to_string() + &String::from_utf8_lossy(&out.stdout);
    let (version, major) = parse_version_output(&text)?;
    Some(JavaInstall {
        path: path.to_path_buf(),
        major,
        version,
        managed,
    })
}

/// The Java major a Minecraft version needs, or `None` when that cannot be said: snapshots, and
/// versions newer than this mapping covers. The boundaries are Mojang's own
/// `javaVersion.majorVersion` from the per-version JSON, checked against piston-meta on
/// 2026-12-17: 1.16.5 -> 8, 1.17 -> 16, 1.18 -> 17, 1.20.4 -> 17, 1.20.5 -> 21, 1.21.8 -> 21,
/// 26.1 -> 25, 26.4 -> 25. A version past the last boundary answers `None` rather than guessing.
pub fn required_java_for(version: &str) -> Option<u32> {
    let mut parts = version.split('.');
    let major: u32 = parts.next()?.parse().ok()?;
    if major == 26 {
        return Some(25);
    }
    if major != 1 {
        return None;
    }
    let minor: u32 = parts.next()?.parse().ok()?;
    let patch: u32 = match parts.next() {
        Some(p) => p.parse().ok()?,
        None => 0,
    };
    Some(match minor {
        m if m >= 21 => 21,
        20 if patch >= 5 => 21,
        20 => 17,
        18 | 19 => 17,
        17 => 16,
        _ => 8,
    })
}

/// Places that may hold a `java` binary. Not all exist, and not all are real.
pub fn candidate_paths(layout: &Layout) -> Vec<PathBuf> {
    let mut out: Vec<PathBuf> = Vec::new();
    let exe = exe_name();
    if let Ok(home) = std::env::var("JAVA_HOME") {
        out.push(Path::new(&home).join("bin").join(exe));
    }
    if let Ok(path) = std::env::var("PATH") {
        for dir in std::env::split_paths(&path) {
            out.push(dir.join(exe));
        }
    }
    let mut roots: Vec<PathBuf> = Vec::new();
    if cfg!(target_os = "linux") {
        for r in [
            "/usr/lib/jvm",
            "/usr/lib64/jvm",
            "/usr/java",
            "/opt/java",
            "/opt/jdk",
        ] {
            roots.push(r.into());
        }
        if let Ok(home) = std::env::var("HOME") {
            roots.push(Path::new(&home).join(".sdkman/candidates/java"));
            roots.push(Path::new(&home).join(".jdks"));
        }
    } else if cfg!(target_os = "macos") {
        roots.push("/Library/Java/JavaVirtualMachines".into());
        roots.push("/opt/homebrew/opt".into());
        roots.push("/usr/local/opt".into());
        if let Ok(home) = std::env::var("HOME") {
            roots.push(Path::new(&home).join(".sdkman/candidates/java"));
        }
    } else if cfg!(windows) {
        for var in ["ProgramFiles", "ProgramFiles(x86)", "LOCALAPPDATA"] {
            if let Ok(pf) = std::env::var(var) {
                for vendor in [
                    "Java",
                    "Eclipse Adoptium",
                    "Microsoft",
                    "Zulu",
                    "BellSoft",
                    "Amazon Corretto",
                    "Programs/Eclipse Adoptium",
                ] {
                    roots.push(Path::new(&pf).join(vendor));
                }
            }
        }
    }
    for root in roots {
        let Ok(rd) = std::fs::read_dir(&root) else {
            continue;
        };
        for e in rd.filter_map(|e| e.ok()) {
            let p = e.path();
            for rel in ["bin", "Contents/Home/bin", "jre/bin"] {
                out.push(p.join(rel).join(exe));
            }
        }
    }
    out.extend(managed_candidates(layout));
    out
}

fn managed_candidates(layout: &Layout) -> Vec<PathBuf> {
    let mut out = Vec::new();
    let Ok(rd) = std::fs::read_dir(layout.java()) else {
        return out;
    };
    for e in rd.filter_map(|e| e.ok()) {
        if let Some(p) = find_java_in(&e.path()) {
            out.push(p);
        }
    }
    out
}

/// Find `bin/java` inside an extracted runtime, whether it is flat or nested one level (`jdk-21/…`, `*.jdk/Contents/Home/…`).
pub fn find_java_in(dir: &Path) -> Option<PathBuf> {
    let exe = exe_name();
    let direct = [
        dir.join("bin").join(exe),
        dir.join("Contents/Home/bin").join(exe),
    ];
    for p in direct {
        if p.is_file() {
            return Some(p);
        }
    }
    for e in std::fs::read_dir(dir).ok()?.filter_map(|e| e.ok()) {
        let p = e.path();
        if p.is_dir() {
            for rel in ["bin", "Contents/Home/bin"] {
                let c = p.join(rel).join(exe);
                if c.is_file() {
                    return Some(c);
                }
            }
        }
    }
    None
}

/// Every working Java found on this machine, deduplicated by resolved path.
pub async fn detect(layout: &Layout) -> Vec<JavaInstall> {
    let managed_root = layout.java();
    let mut seen = std::collections::BTreeSet::new();
    let mut found = Vec::new();
    for p in candidate_paths(layout) {
        if !p.is_file() {
            continue;
        }
        let real = std::fs::canonicalize(&p).unwrap_or_else(|_| p.clone());
        if !seen.insert(real) {
            continue;
        }
        let managed = p.starts_with(&managed_root);
        if let Some(j) = probe(&p, managed).await {
            found.push(j);
        }
    }
    found.sort_by(|a, b| a.major.cmp(&b.major).then(a.path.cmp(&b.path)));
    found
}

/// Choose the Java for a game that needs `required` (the version's `javaVersion.majorVersion`).
/// Java 8 games get exactly 8, because old loaders break on newer runtimes. Newer games get the smallest
/// installed Java that is at least the requirement. Managed runtimes win ties.
pub fn pick(installs: &[JavaInstall], required: u32) -> Option<&JavaInstall> {
    let ok = |j: &&JavaInstall| {
        if required <= 8 {
            j.major == 8
        } else {
            j.major >= required
        }
    };
    installs
        .iter()
        .filter(ok)
        .min_by(|a, b| a.major.cmp(&b.major).then(b.managed.cmp(&a.managed)))
}

#[derive(Debug, Deserialize)]
struct AdoptiumAsset {
    binary: AdoptiumBinary,
}
#[derive(Debug, Deserialize)]
struct AdoptiumBinary {
    package: AdoptiumPackage,
}
#[derive(Debug, Deserialize)]
pub struct AdoptiumPackage {
    pub link: String,
    pub name: String,
    pub checksum: String,
    pub size: u64,
}

pub fn parse_adoptium(json: &str) -> Result<AdoptiumPackage, CoreError> {
    let items: Vec<AdoptiumAsset> =
        serde_json::from_str(json).map_err(|e| CoreError::Config(e.to_string()))?;
    items
        .into_iter()
        .next()
        .map(|a| a.binary.package)
        // A sentence, not a subject: CoreError::NotFound adds "is not there" to what it is given,
        // and this answer is about a runtime nobody published, not about a file that went missing.
        .ok_or_else(|| CoreError::Invalid("no runtime is published for this platform".into()))
}

fn adoptium_os() -> &'static str {
    if cfg!(windows) {
        "windows"
    } else if cfg!(target_os = "macos") {
        "mac"
    } else {
        "linux"
    }
}

fn adoptium_arch() -> &'static str {
    if cfg!(target_arch = "aarch64") {
        "aarch64"
    } else {
        "x64"
    }
}

pub const ADOPTIUM_API: &str = "https://api.adoptium.net/v3";

/// Download and unpack a Temurin JRE of the given major version. Returns the java binary.
/// Skips the download when the same major version is already managed.
pub async fn install_managed(
    layout: &Layout,
    dl: &Downloader,
    api: &str,
    major: u32,
) -> Result<JavaInstall, CoreError> {
    let target = layout.java().join(format!("temurin-{major}"));
    if let Some(p) = find_java_in(&target) {
        if let Some(j) = probe(&p, true).await {
            return Ok(j);
        }
    }
    let url = format!(
        "{api}/assets/latest/{major}/hotspot?architecture={}&image_type=jre&os={}&vendor=eclipse",
        adoptium_arch(),
        adoptium_os()
    );
    let pkg = parse_adoptium(
        &dl.get_text(&url, NetPurpose::JavaRuntime)
            .await
            .map_err(|e| CoreError::Invalid(e.to_string()))?,
    )?;
    let archive = layout.cache().join("java").join(&pkg.name);
    let mut job = Job::new(&pkg.link, &archive, NetPurpose::JavaRuntime).size(pkg.size);
    job.hash = Some(Hash::Sha256(pkg.checksum.clone()));
    dl.run(vec![job], None)
        .await
        .map_err(|e| CoreError::Invalid(e.to_string()))?;

    let staging = layout.java().join(format!(".temurin-{major}.partial"));
    let _ = std::fs::remove_dir_all(&staging);
    std::fs::create_dir_all(&staging)?;
    unpack(&archive, &staging)?;
    let _ = std::fs::remove_dir_all(&target);
    std::fs::rename(&staging, &target)?;
    let bin = find_java_in(&target)
        .ok_or_else(|| CoreError::NotFound("java binary in the downloaded runtime".into()))?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        // tar keeps modes, zip may not.
        let mut perm = std::fs::metadata(&bin)?.permissions();
        perm.set_mode(perm.mode() | 0o755);
        std::fs::set_permissions(&bin, perm)?;
    }
    probe(&bin, true).await.ok_or_else(|| {
        CoreError::Invalid("the downloaded Java does not run on this machine".into())
    })
}

pub fn unpack(archive: &Path, dest: &Path) -> Result<(), CoreError> {
    let name = archive.to_string_lossy().to_lowercase();
    if name.ends_with(".zip") {
        let f = std::fs::File::open(archive)?;
        let mut z = zip::ZipArchive::new(f).map_err(|e| CoreError::Invalid(e.to_string()))?;
        z.extract(dest)
            .map_err(|e| CoreError::Invalid(e.to_string()))?;
    } else {
        let f = std::fs::File::open(archive)?;
        let mut t = tar::Archive::new(flate2::read::GzDecoder::new(f));
        t.unpack(dest)?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    /// An answer with no runtime in it has to read as a sentence. Measured on 0.1.139: asking the
    /// Java page for 99 answered "no runtime published for this platform is not there", because a
    /// missing file's error adds those words to whatever it was handed.
    #[test]
    fn an_empty_answer_says_no_runtime_is_published() {
        let e = parse_adoptium("[]").expect_err("an empty answer carries no runtime");
        let said = e.message();
        assert_eq!(said, "no runtime is published for this platform");
        assert!(!said.contains("is not there"), "{said}");
    }

    #[test]
    fn version_strings() {
        assert_eq!(
            parse_version_output("openjdk version \"21.0.5\" 2024-10-15 LTS\nOpenJDK Runtime"),
            Some(("21.0.5".into(), 21))
        );
        assert_eq!(
            parse_version_output("java version \"1.8.0_392\"\nJava(TM) SE"),
            Some(("1.8.0_392".into(), 8))
        );
        assert_eq!(
            parse_version_output("openjdk version \"17\" 2021-09-14"),
            Some(("17".into(), 17))
        );
        assert_eq!(
            parse_version_output("openjdk version \"25-ea\" 2025-09-16"),
            Some(("25-ea".into(), 25))
        );
        assert_eq!(parse_version_output("bash: java: command not found"), None);
        assert_eq!(
            parse_version_output(
                "Picked up JAVA_TOOL_OPTIONS: -Xmx1g\nopenjdk version \"11.0.2\" 2019-01-15"
            ),
            Some(("11.0.2".into(), 11))
        );
    }

    fn j(major: u32, managed: bool) -> JavaInstall {
        JavaInstall {
            path: format!("/j/{major}/{managed}").into(),
            major,
            version: major.to_string(),
            managed,
        }
    }

    #[test]
    fn picking() {
        let all = [j(8, false), j(17, false), j(21, false), j(21, true)];
        assert_eq!(pick(&all, 8).unwrap().major, 8);
        assert_eq!(pick(&all, 17).unwrap().major, 17);
        let p = pick(&all, 21).unwrap();
        assert!(p.managed && p.major == 21);
        assert!(pick(&all, 25).is_none());
        assert!(pick(&[j(17, false)], 8).is_none());
    }

    #[test]
    fn adoptium_json() {
        let json = r#"[{"release_name":"jdk-21","binary":{"package":{"link":"https://x/y.tar.gz","name":"y.tar.gz","checksum":"ab","size":5}}}]"#;
        let p = parse_adoptium(json).unwrap();
        assert_eq!((p.name.as_str(), p.size), ("y.tar.gz", 5));
        assert!(parse_adoptium("[]").is_err());
    }

    #[test]
    fn finds_java_in_nested_runtime_dirs() {
        let d = tempfile::tempdir().unwrap();
        let bin = d.path().join("jdk-21.0.5+11-jre/bin");
        std::fs::create_dir_all(&bin).unwrap();
        std::fs::write(bin.join(exe_name()), b"").unwrap();
        assert!(find_java_in(d.path())
            .unwrap()
            .ends_with(format!("bin/{}", exe_name())));
        assert!(find_java_in(&d.path().join("missing")).is_none());
    }

    #[test]
    fn unpacks_tar_gz() {
        let d = tempfile::tempdir().unwrap();
        let archive = d.path().join("r.tar.gz");
        {
            let gz = flate2::write::GzEncoder::new(
                std::fs::File::create(&archive).unwrap(),
                flate2::Compression::fast(),
            );
            let mut b = tar::Builder::new(gz);
            let data = b"#!/bin/sh\n";
            let mut h = tar::Header::new_gnu();
            h.set_size(data.len() as u64);
            h.set_mode(0o755);
            h.set_cksum();
            b.append_data(&mut h, "jdk-21/bin/java", &data[..]).unwrap();
            b.finish().unwrap();
        }
        let out = d.path().join("out");
        std::fs::create_dir_all(&out).unwrap();
        unpack(&archive, &out).unwrap();
        assert!(out.join("jdk-21/bin/java").is_file());
    }

    #[cfg(unix)]
    #[tokio::test]
    async fn probes_a_fake_java() {
        use std::os::unix::fs::PermissionsExt;
        let d = tempfile::tempdir().unwrap();
        let p = d.path().join("java");
        std::fs::write(
            &p,
            "#!/bin/sh\necho 'openjdk version \"17.0.9\" 2023-10-17' >&2\n",
        )
        .unwrap();
        std::fs::set_permissions(&p, std::fs::Permissions::from_mode(0o755)).unwrap();
        let got = probe(&p, false).await.unwrap();
        assert_eq!(got.major, 17);
        assert!(probe(&d.path().join("nope"), false).await.is_none());
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used)]
mod required_java_tests {
    use super::required_java_for;

    #[test]
    fn the_boundaries_are_mojangs_own() {
        // Each pair is a version JSON's javaVersion.majorVersion from piston-meta.
        assert_eq!(required_java_for("1.16.5"), Some(8));
        assert_eq!(required_java_for("1.17"), Some(16));
        assert_eq!(required_java_for("1.17.1"), Some(16));
        assert_eq!(required_java_for("1.18"), Some(17));
        assert_eq!(required_java_for("1.20.4"), Some(17));
        assert_eq!(required_java_for("1.20.5"), Some(21));
        assert_eq!(required_java_for("1.21.8"), Some(21));
        assert_eq!(required_java_for("26.1"), Some(25));
        assert_eq!(required_java_for("26.4"), Some(25));
    }

    #[test]
    fn what_cannot_be_said_is_none_not_a_guess() {
        assert_eq!(required_java_for("24w14a"), None);
        assert_eq!(required_java_for("27.0"), None);
        assert_eq!(required_java_for(""), None);
        assert_eq!(required_java_for("latest"), None);
    }
}
