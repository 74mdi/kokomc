//! One-click local server: resolve and download the official server jar for vanilla, Paper or
//! Fabric, then run it. The Mojang EULA is never accepted for the user: `eula.txt` is only written
//! when the user passes `--accept-eula` after reading it.

use crate::download::{Downloader, Job};
use crate::settings::NetPurpose;
use crate::CoreError;
use std::path::{Path, PathBuf};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    Vanilla,
    Paper,
    Fabric,
}

impl Kind {
    pub fn parse(s: &str) -> Option<Kind> {
        match s.to_ascii_lowercase().as_str() {
            "vanilla" => Some(Kind::Vanilla),
            "paper" => Some(Kind::Paper),
            "fabric" => Some(Kind::Fabric),
            _ => None,
        }
    }
}

#[derive(Debug, Clone)]
pub struct Endpoints {
    pub manifest: String,
    pub paper: String,
    pub fabric_meta: String,
}

impl Default for Endpoints {
    fn default() -> Self {
        Endpoints {
            manifest: "https://piston-meta.mojang.com/mc/game/version_manifest_v2.json".into(),
            paper: "https://fill.papermc.io/v3/projects/paper".into(),
            fabric_meta: "https://meta.fabricmc.net/v2".into(),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ServerJar {
    pub url: String,
    pub sha1: Option<String>,
    pub sha256: Option<String>,
    pub size: Option<u64>,
}

fn dl(e: crate::download::DownloadError) -> CoreError {
    CoreError::Invalid(e.to_string())
}

async fn json(d: &Downloader, url: &str) -> Result<serde_json::Value, CoreError> {
    let t = d.get_text(url, NetPurpose::ServerFiles).await.map_err(dl)?;
    serde_json::from_str(&t).map_err(|e| CoreError::Invalid(format!("{url}: {e}")))
}

fn missing(what: &str, mc: &str) -> CoreError {
    CoreError::NotFound(format!("{what} for Minecraft {mc}"))
}

/// Find the official server jar for a game version.
pub async fn resolve(
    d: &Downloader,
    ep: &Endpoints,
    kind: Kind,
    mc: &str,
) -> Result<ServerJar, CoreError> {
    match kind {
        Kind::Vanilla => {
            let m = json(d, &ep.manifest).await?;
            let url = m["versions"]
                .as_array()
                .and_then(|v| v.iter().find(|x| x["id"] == mc))
                .and_then(|x| x["url"].as_str())
                .ok_or_else(|| missing("a version", mc))?;
            let v = json(d, url).await?;
            let s = &v["downloads"]["server"];
            Ok(ServerJar {
                url: s["url"]
                    .as_str()
                    .ok_or_else(|| missing("a vanilla server", mc))?
                    .into(),
                sha1: s["sha1"].as_str().map(Into::into),
                sha256: None,
                size: s["size"].as_u64(),
            })
        }
        Kind::Paper => {
            let b = json(d, &format!("{}/versions/{mc}/builds/latest", ep.paper))
                .await
                .map_err(|_| missing("a Paper build", mc))?;
            let s = &b["downloads"]["server:default"];
            Ok(ServerJar {
                url: s["url"]
                    .as_str()
                    .ok_or_else(|| missing("a Paper build", mc))?
                    .into(),
                sha1: None,
                sha256: s["checksums"]["sha256"].as_str().map(Into::into),
                size: s["size"].as_u64(),
            })
        }
        Kind::Fabric => {
            let base = &ep.fabric_meta;
            let loaders = json(d, &format!("{base}/versions/loader/{mc}")).await?;
            let loader = loaders
                .as_array()
                .and_then(|l| l.iter().find(|x| x["loader"]["stable"] == true))
                .and_then(|x| x["loader"]["version"].as_str())
                .ok_or_else(|| missing("a Fabric loader", mc))?;
            let inst = json(d, &format!("{base}/versions/installer")).await?;
            let installer = inst
                .as_array()
                .and_then(|l| l.iter().find(|x| x["stable"] == true))
                .and_then(|x| x["version"].as_str())
                .ok_or_else(|| missing("a Fabric installer", mc))?;
            Ok(ServerJar {
                url: format!("{base}/versions/loader/{mc}/{loader}/{installer}/server/jar"),
                sha1: None,
                sha256: None,
                size: None,
            })
        }
    }
}

/// Download the jar into `dir/server.jar` (hash checked when the source gives one).
pub async fn install(d: &Downloader, dir: &Path, jar: &ServerJar) -> Result<PathBuf, CoreError> {
    std::fs::create_dir_all(dir)?;
    let dest = dir.join("server.jar");
    let mut job = Job::new(&jar.url, &dest, NetPurpose::ServerFiles);
    if let Some(h) = &jar.sha1 {
        job = job.sha1(h);
    }
    if let Some(h) = &jar.sha256 {
        job.hash = Some(crate::download::Hash::Sha256(h.clone()));
    }
    if let Some(n) = jar.size {
        job = job.size(n);
    }
    d.run(vec![job], None).await.map_err(dl)?;
    Ok(dest)
}

/// Write `eula.txt`. Only call this after the user has said they accept the EULA.
pub fn accept_eula(dir: &Path) -> Result<(), CoreError> {
    std::fs::write(dir.join("eula.txt"), "eula=true\n")?;
    Ok(())
}

pub fn eula_accepted(dir: &Path) -> bool {
    std::fs::read_to_string(dir.join("eula.txt"))
        .is_ok_and(|t| t.lines().any(|l| l.trim() == "eula=true"))
}

/// What setup leaves next to the jar so the launcher can describe a server later.
const MC_FILE: &str = ".kokomc-server";
const KIND_FILE: &str = ".kokomc-kind";

/// One set-up server in `<data>/servers`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Entry {
    pub name: String,
    pub mc: String,
    pub kind: Option<Kind>,
    pub eula: bool,
}

pub fn kind_label(kind: Option<Kind>) -> &'static str {
    match kind {
        Some(Kind::Vanilla) => "vanilla",
        Some(Kind::Paper) => "paper",
        Some(Kind::Fabric) => "fabric",
        None => "unknown",
    }
}

pub fn read_mc(dir: &Path) -> String {
    std::fs::read_to_string(dir.join(MC_FILE))
        .unwrap_or_default()
        .trim()
        .to_string()
}

/// Why set up will not write over a server that is already on another version, or `None` when it
/// may. set up installs the jar and the version into the same folder, so on a different version it
/// replaces that server in place: the world stays, and a world the newer version has opened cannot
/// be opened by the older one again. That is why it takes `--replace` to do it.
pub fn replace_refusal(name: &str, existing: &str, mc: &str, replace: bool) -> Option<String> {
    let existing = existing.trim();
    let mc = mc.trim();
    if replace || existing.is_empty() || mc.is_empty() || existing == mc {
        return None;
    }
    Some(format!(
        "server {name} is already set up on {existing}: set up would replace it with {mc}. the world stays, and {existing} cannot open it again once {mc} has. re-run with --replace to replace it, or use another name for a second server"
    ))
}

pub fn write_mc(dir: &Path, mc: &str) -> Result<(), CoreError> {
    std::fs::write(dir.join(MC_FILE), format!("{mc}\n"))?;
    Ok(())
}

pub fn read_kind(dir: &Path) -> Option<Kind> {
    Kind::parse(std::fs::read_to_string(dir.join(KIND_FILE)).ok()?.trim())
}

pub fn write_kind(dir: &Path, kind: Kind) -> Result<(), CoreError> {
    std::fs::write(dir.join(KIND_FILE), format!("{}\n", kind_label(Some(kind))))?;
    Ok(())
}

/// One entry for a directory that holds a server jar, or `None` when it does not.
pub fn entry(dir: &Path, name: &str) -> Option<Entry> {
    if !dir.join("server.jar").is_file() {
        return None;
    }
    Some(Entry {
        name: name.to_string(),
        mc: read_mc(dir),
        kind: read_kind(dir),
        eula: eula_accepted(dir),
    })
}

/// Every set-up server under `<data>/servers`, sorted by name.
pub fn list(root: &Path) -> Vec<Entry> {
    let mut out: Vec<Entry> = std::fs::read_dir(root)
        .into_iter()
        .flatten()
        .flatten()
        .filter(|e| !e.file_name().to_string_lossy().starts_with('.'))
        .filter_map(|e| entry(&e.path(), &e.file_name().to_string_lossy()))
        .collect();
    out.sort_by(|a, b| a.name.cmp(&b.name));
    out
}

/// What to say when a server stops. A clean stop says so and nothing more; a failure has to carry
/// the server's own last line, because "exit status: 1" tells a person nothing about a jar that
/// refused to run: a Java too old, a corrupt download, a port already taken.
pub fn exit_message(ok: bool, status: &str, last: &str) -> Option<String> {
    if ok {
        return None;
    }
    let last = last.trim();
    Some(if last.is_empty() {
        format!("the server stopped without saying why ({status})")
    } else {
        format!("{last} ({status})")
    })
}

/// Arguments after the java binary.
pub fn run_args(max_mem_mb: u32) -> Vec<String> {
    vec![
        format!("-Xmx{max_mem_mb}M"),
        "-jar".into(),
        "server.jar".into(),
        "nogui".into(),
    ]
}

#[cfg(test)]
mod replace_tests {
    use super::replace_refusal;

    // set up writes into the folder of the server that already has the name, so on another version it
    // replaces that server in place. The refusal is what keeps a script or a stale window from doing
    // that by accident, so it is tested here rather than only through the page's muted button.
    #[test]
    fn set_up_refuses_to_replace_a_server_on_another_version() {
        let why = replace_refusal("local", "1.21.8", "26.4.1", false).expect("it must refuse");
        assert!(why.contains("local"), "{why}");
        assert!(why.contains("1.21.8") && why.contains("26.4.1"), "{why}");
        assert!(
            why.contains("--replace"),
            "it must say how to do it anyway: {why}"
        );
        assert!(
            why.contains("cannot open it again"),
            "it must say the world cannot go back: {why}"
        );

        // Asked for, the same replacement goes ahead.
        assert!(replace_refusal("local", "1.21.8", "26.4.1", true).is_none());
        // The same version is a repair, not a replacement.
        assert!(replace_refusal("local", "1.21.8", "1.21.8", false).is_none());
        // A free name is a new server.
        assert!(replace_refusal("local", "", "26.4.1", false).is_none());
        // Whitespace from a file or a field does not change any of that.
        assert!(replace_refusal("local", " 1.21.8 ", " 26.4.1 ", false).is_some());
        assert!(replace_refusal("local", " 1.21.8 ", " 1.21.8 ", false).is_none());
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn kinds_and_eula() {
        assert_eq!(Kind::parse("Paper"), Some(Kind::Paper));
        assert_eq!(Kind::parse("forge"), None);
        let t = tempfile::tempdir().unwrap();
        assert!(!eula_accepted(t.path()));
        accept_eula(t.path()).unwrap();
        assert!(eula_accepted(t.path()));
        assert_eq!(run_args(2048)[0], "-Xmx2048M");
    }

    #[test]
    fn a_failed_start_keeps_the_servers_own_line() {
        // The case that started this: a jar that needs a newer Java than the one it got.
        let msg = exit_message(
            false,
            "exit status: 1",
            "Minecraft 26.1 and newer requires running the server with Java 25 or above.",
        )
        .expect("a failure has a message");
        assert!(
            msg.contains("requires running the server with Java 25"),
            "{msg}"
        );
        assert!(
            msg.contains("exit status: 1"),
            "the code stays, after the reason: {msg}"
        );

        // Silence still says something, rather than pretending the exit code is a reason.
        let quiet = exit_message(false, "exit status: 1", "   ").expect("a message");
        assert!(quiet.contains("without saying why"), "{quiet}");

        // A clean stop is not a failure and needs no reason.
        assert!(exit_message(true, "exit status: 0", "closing server").is_none());
    }

    #[test]
    fn lists_set_up_servers() {
        let t = tempfile::tempdir().unwrap();
        let root = t.path();
        assert!(list(root).is_empty(), "empty data dir lists nothing");
        let a = root.join("local");
        std::fs::create_dir_all(&a).unwrap();
        assert!(entry(&a, "local").is_none(), "no jar yet, so no entry");
        std::fs::write(a.join("server.jar"), b"x").unwrap();
        write_mc(&a, "1.21.1").unwrap();
        write_kind(&a, Kind::Paper).unwrap();
        let b = root.join("fabric");
        std::fs::create_dir_all(&b).unwrap();
        std::fs::write(b.join("server.jar"), b"x").unwrap();
        std::fs::create_dir_all(root.join(".cache")).unwrap();
        let got = list(root);
        assert_eq!(got.len(), 2, "dot folders and jar-less folders stay out");
        assert_eq!(got[0].name, "fabric");
        assert_eq!(got[0].kind, None);
        assert!(!got[0].eula);
        assert_eq!(got[1].name, "local");
        assert_eq!(got[1].mc, "1.21.1");
        assert_eq!(got[1].kind, Some(Kind::Paper));
    }
}

/// The Java major version a Minecraft server of version `mc` needs, or `None` when that cannot be
/// said. The mapping lives in [`crate::java::required_java_for`] so the server page, the server
/// launcher and the game launcher cannot drift apart. This used to read the version as 1.x only,
/// which read 26.4 as "needs Java 8" and started a Java 25 server on whatever was installed.
pub fn server_java_major(mc: &str) -> Option<u32> {
    crate::java::required_java_for(mc.trim())
}

#[cfg(test)]
mod java_major_tests {
    #[test]
    fn majors() {
        assert_eq!(super::server_java_major("1.20.6"), Some(21));
        assert_eq!(super::server_java_major("1.20.4"), Some(17));
        assert_eq!(super::server_java_major("1.18.2"), Some(17));
        assert_eq!(super::server_java_major("1.17.1"), Some(16));
        assert_eq!(super::server_java_major("1.16.5"), Some(8));
        assert_eq!(super::server_java_major("1.12.2"), Some(8));
        // The version that started this: 26.x needs Java 25, and reading it as 1.x said 8.
        assert_eq!(super::server_java_major("26.4"), Some(25));
        assert_eq!(super::server_java_major("26.1"), Some(25));
        // And what cannot be said stays unsaid instead of defaulting to 8.
        assert_eq!(super::server_java_major("24w14a"), None);
    }
}

/// The TCP port a set-up server listens on, from its `server.properties`, or Minecraft's default.
pub fn server_port(dir: &Path) -> u16 {
    std::fs::read_to_string(dir.join("server.properties"))
        .ok()
        .and_then(|t| {
            t.lines()
                .find_map(|l| l.trim().strip_prefix("server-port="))
                .and_then(|v| v.trim().parse::<u16>().ok())
        })
        .unwrap_or(25565)
}

/// The port a server for this folder is already answering on, or `None` when nothing does.
///
/// The window only knows about a server it started itself, so a server someone started in a terminal
/// looked like it was not running: the page offered start, and the press died on the world lock. The
/// port is the one piece of that state a second process can check without the first one's pid.
pub fn already_up(dir: &Path) -> Option<u16> {
    let port = server_port(dir);
    let addr = std::net::SocketAddr::from(([127, 0, 0, 1], port));
    std::net::TcpStream::connect_timeout(&addr, std::time::Duration::from_millis(250))
        .ok()
        .map(|_| port)
}

/// What this machine can say about who is holding a server's world lock.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WorldLock {
    /// No process has the lock file open, so no server is using this world.
    Free,
    /// A process has it open, which is a server that is up, whatever its port says.
    Held,
    /// This platform cannot tell. Said out loud rather than answered `Free`, because a page that
    /// claims nothing is running when it cannot know is how the press that dies on the world lock
    /// stayed unexplained on Windows.
    Unknown,
}

/// Whether a process is holding this server's world lock, as far as this platform can say.
///
/// A server that is up but has not opened its port yet holds `world/session.lock` and nothing else a
/// second process can see, so `already_up` answers no and the page offers start. Asking for the lock
/// would be the direct test, but taking it, even for an instant, is the one thing that could make a
/// real server fail to start, so this only looks. On Linux a held lock is the file being open, and
/// /proc/<pid>/fd shows that. Elsewhere it answers `Unknown`, and the server's own failure text is
/// what the page repeats instead.
pub fn world_lock(dir: &Path) -> WorldLock {
    #[cfg(target_os = "linux")]
    {
        let Ok(want) = std::fs::canonicalize(dir.join("world").join("session.lock")) else {
            return WorldLock::Free;
        };
        let Ok(procs) = std::fs::read_dir("/proc") else {
            return WorldLock::Unknown;
        };
        for e in procs.flatten() {
            let name = e.file_name();
            let Some(name) = name.to_str() else { continue };
            if !name.bytes().all(|b| b.is_ascii_digit()) {
                continue;
            }
            let Ok(fds) = std::fs::read_dir(format!("/proc/{name}/fd")) else {
                continue;
            };
            for fd in fds.flatten() {
                if std::fs::read_link(fd.path()).is_ok_and(|t| t == want) {
                    return WorldLock::Held;
                }
            }
        }
        WorldLock::Free
    }
    #[cfg(not(target_os = "linux"))]
    {
        let _ = dir;
        WorldLock::Unknown
    }
}

/// Whether a server's own failure text says the world was already in use.
///
/// This is the portable half of the answer: the JVM says one of these when a second server touches a
/// world a first one holds, and the words are the same on every platform.
pub fn world_lock_failure(text: &str) -> bool {
    let t = text.to_ascii_lowercase();
    t.contains("session.lock")
        || t.contains("failed to access world")
        || t.contains("world is already in use")
        || t.contains("overlappingfilelock")
        || t.contains("locked by another")
}

#[cfg(test)]
mod port_tests {
    use super::*;

    #[test]
    fn the_port_comes_from_the_properties_file() {
        let d = std::env::temp_dir().join(format!("kokomc-port-{}", std::process::id()));
        std::fs::create_dir_all(&d).unwrap();
        assert_eq!(
            server_port(&d),
            25565,
            "no properties file means the default"
        );
        std::fs::write(d.join("server.properties"), "motd=hi\nserver-port=25566\n").unwrap();
        assert_eq!(server_port(&d), 25566);
        std::fs::write(d.join("server.properties"), "server-port=not a port\n").unwrap();
        assert_eq!(
            server_port(&d),
            25565,
            "a broken line falls back to the default"
        );
        let _ = std::fs::remove_dir_all(&d);
    }

    #[test]
    fn a_listening_port_reads_as_already_up() {
        let d = std::env::temp_dir().join(format!("kokomc-up-{}", std::process::id()));
        std::fs::create_dir_all(&d).unwrap();
        let l = std::net::TcpListener::bind(("127.0.0.1", 0)).unwrap();
        let port = l.local_addr().unwrap().port();
        std::fs::write(d.join("server.properties"), format!("server-port={port}\n")).unwrap();
        assert_eq!(
            already_up(&d),
            Some(port),
            "a listener on that port means it is up"
        );
        drop(l);
        let _ = std::fs::remove_dir_all(&d);
    }

    #[cfg(target_os = "linux")]
    #[test]
    fn a_held_world_lock_reads_as_held_and_an_absent_one_does_not() {
        let d = std::env::temp_dir().join(format!("kokomc-lock-{}", std::process::id()));
        std::fs::create_dir_all(d.join("world")).unwrap();
        assert_eq!(
            world_lock(&d),
            WorldLock::Free,
            "no lock file means no server has it"
        );
        let f = std::fs::File::create(d.join("world").join("session.lock")).unwrap();
        assert_eq!(
            world_lock(&d),
            WorldLock::Held,
            "an open lock file means a server has it"
        );
        drop(f);
        assert_eq!(
            world_lock(&d),
            WorldLock::Free,
            "closed again means nobody has it"
        );
        let _ = std::fs::remove_dir_all(&d);
    }

    #[test]
    fn the_servers_own_words_for_a_held_world_are_recognised() {
        for line in [
            "java.lang.IllegalStateException: Failed to access world 'world'",
            "java.io.IOException: Failed to access level session.lock",
            "The world is already in use by another process",
            "java.nio.channels.OverlappingFileLockException",
        ] {
            assert!(world_lock_failure(line), "should be recognised: {line}");
        }
        assert!(!world_lock_failure("Address already in use: bind"));
        assert!(!world_lock_failure(
            "java.lang.OutOfMemoryError: Java heap space"
        ));
    }

    #[test]
    fn a_closed_port_reads_as_not_up() {
        let d = std::env::temp_dir().join(format!("kokomc-down-{}", std::process::id()));
        std::fs::create_dir_all(&d).unwrap();
        // a port nothing is on: bind it, take the number, let it go
        let port = {
            let l = std::net::TcpListener::bind(("127.0.0.1", 0)).unwrap();
            l.local_addr().unwrap().port()
        };
        std::fs::write(d.join("server.properties"), format!("server-port={port}\n")).unwrap();
        assert_eq!(already_up(&d), None);
        let _ = std::fs::remove_dir_all(&d);
    }
}
