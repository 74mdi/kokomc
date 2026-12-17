//! Turns a resolved version plus an account and settings into a Java command line.

use super::LaunchError;
use crate::meta::{Env, VersionJson};
use std::collections::HashMap;
use std::path::{Path, PathBuf};

#[derive(Debug, Clone)]
pub struct Account {
    pub name: String,
    /// Dashed or plain UUID, the game takes either.
    pub uuid: String,
    pub access_token: String,
    pub xuid: String,
    pub client_id: String,
}

#[derive(Debug, Clone)]
pub struct LaunchSpec {
    pub java: PathBuf,
    /// The merged version (vanilla plus loader profile, if any).
    pub version: VersionJson,
    pub game_dir: PathBuf,
    pub assets_root: PathBuf,
    pub libraries_dir: PathBuf,
    pub natives_dir: PathBuf,
    /// Classpath entries in order, the client jar last.
    pub classpath: Vec<PathBuf>,
    pub min_mem_mb: Option<u32>,
    pub max_mem_mb: Option<u32>,
    pub extra_jvm: Vec<String>,
    pub extra_game: Vec<String>,
    pub width: Option<u32>,
    pub height: Option<u32>,
    pub account: Account,
    pub launcher_name: String,
    pub launcher_version: String,
    /// The log4j config from the version's `logging` block, if downloaded.
    pub logging_config: Option<PathBuf>,
    /// `host` or `host:port` to join on start.
    pub join_server: Option<String>,
    /// World folder name to open on start (quick play singleplayer, Minecraft 1.20 and later).
    pub join_world: Option<String>,
    /// Where a legacy version wants its assets, when the asset index says `map_to_resources` or `virtual`.
    pub legacy_assets_dir: Option<PathBuf>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LaunchCommand {
    pub program: PathBuf,
    pub args: Vec<String>,
    pub cwd: PathBuf,
}

impl LaunchCommand {
    /// The command line for a log, with the access token hidden.
    pub fn display_redacted(&self, token: &str) -> String {
        let mut out = self.program.display().to_string();
        for a in &self.args {
            out.push(' ');
            out.push_str(&if !token.is_empty() && a == token {
                "***".to_string()
            } else {
                a.clone()
            });
        }
        out
    }
}

/// One entry per path, keeping the first place each appears.
///
/// A modded version's libraries repeat what the vanilla version already lists: on Forge 1.5.2 the
/// classpath carried launchwrapper, jopt-simple, jinput, jutils and both lwjgl jars twice, because
/// the Forge json and the 1.5.2 json each name them. Java reads the first copy, so it worked, but a
/// classpath twice the size it needs to be is a bug waiting to be blamed for something else.
pub fn dedupe_classpath(paths: &[std::path::PathBuf]) -> Vec<std::path::PathBuf> {
    let mut seen = std::collections::HashSet::new();
    let mut out = Vec::with_capacity(paths.len());
    for p in paths {
        if seen.insert(p.clone()) {
            out.push(p.clone());
        }
    }
    out
}

pub fn classpath_separator() -> &'static str {
    if cfg!(windows) {
        ";"
    } else {
        ":"
    }
}

fn path_str(p: &Path) -> String {
    p.display().to_string()
}

/// File stem of the client jar, the last classpath entry.
fn client_jar_stem(classpath: &[std::path::PathBuf]) -> Option<String> {
    classpath
        .last()
        .and_then(|p| p.file_stem())
        .map(|s| s.to_string_lossy().into_owned())
}

fn substitute(s: &str, vars: &HashMap<&str, String>) -> String {
    let mut out = String::with_capacity(s.len());
    let mut rest = s;
    while let Some(start) = rest.find("${") {
        out.push_str(&rest[..start]);
        let after = &rest[start + 2..];
        match after.find('}') {
            Some(end) => {
                let key = &after[..end];
                match vars.get(key) {
                    Some(v) => out.push_str(v),
                    None => {
                        out.push_str("${");
                        out.push_str(key);
                        out.push('}');
                    }
                }
                rest = &after[end + 1..];
            }
            None => {
                out.push_str(&rest[start..]);
                rest = "";
            }
        }
    }
    out.push_str(rest);
    out
}

pub fn build(spec: &LaunchSpec, host: &Env) -> Result<LaunchCommand, LaunchError> {
    let v = &spec.version;
    let main = v.main_class.clone().ok_or(LaunchError::NoMainClass)?;

    let mut env = host.clone();
    env = env.with_feature(
        "has_custom_resolution",
        spec.width.is_some() && spec.height.is_some(),
    );
    let quick = spec.join_server.is_some();
    let quick_sp = spec.join_world.is_some();
    env = env
        // quickPlayPath is only for the official launcher's log; we never fill it, so leave it out
        // instead of passing the literal "${quickPlayPath}". Joining uses quickPlayMultiplayer.
        .with_feature("has_quick_plays_support", false)
        .with_feature("is_quick_play_multiplayer", quick)
        .with_feature("is_quick_play_singleplayer", quick_sp);

    let cp = dedupe_classpath(&spec.classpath)
        .iter()
        .map(|p| path_str(p))
        .collect::<Vec<_>>()
        .join(classpath_separator());
    let assets_dir = spec.legacy_assets_dir.as_ref().unwrap_or(&spec.assets_root);
    let mut vars: HashMap<&str, String> = HashMap::new();
    vars.insert("auth_player_name", spec.account.name.clone());
    vars.insert("version_name", v.id.clone());
    vars.insert("game_directory", path_str(&spec.game_dir));
    vars.insert("assets_root", path_str(&spec.assets_root));
    vars.insert("game_assets", path_str(assets_dir));
    vars.insert(
        "assets_index_name",
        v.assets.clone().unwrap_or_else(|| "legacy".into()),
    );
    vars.insert("auth_uuid", spec.account.uuid.clone());
    vars.insert("auth_access_token", spec.account.access_token.clone());
    vars.insert(
        "auth_session",
        format!("token:{}:{}", spec.account.access_token, spec.account.uuid),
    );
    vars.insert("auth_xuid", spec.account.xuid.clone());
    vars.insert("clientid", spec.account.client_id.clone());
    vars.insert("user_type", "msa".into());
    vars.insert("user_properties", "{}".into());
    vars.insert(
        "version_type",
        v.kind.clone().unwrap_or_else(|| "release".into()),
    );
    vars.insert("natives_directory", path_str(&spec.natives_dir));
    vars.insert("launcher_name", spec.launcher_name.clone());
    vars.insert("launcher_version", spec.launcher_version.clone());
    vars.insert("classpath", cp);
    vars.insert("classpath_separator", classpath_separator().into());
    vars.insert("library_directory", path_str(&spec.libraries_dir));
    if let (Some(w), Some(h)) = (spec.width, spec.height) {
        vars.insert("resolution_width", w.to_string());
        vars.insert("resolution_height", h.to_string());
    }
    if let Some(s) = &spec.join_server {
        vars.insert("quickPlayMultiplayer", s.clone());
    }
    if let Some(w) = &spec.join_world {
        vars.insert("quickPlaySingleplayer", w.clone());
    }

    let mut jvm: Vec<String> = Vec::new();
    if let Some(m) = spec.min_mem_mb {
        jvm.push(format!("-Xms{m}M"));
    }
    if let Some(m) = spec.max_mem_mb {
        jvm.push(format!("-Xmx{m}M"));
    }
    jvm.extend(spec.extra_jvm.iter().cloned());

    let mut game: Vec<String> = Vec::new();
    let modern = v.arguments.as_ref();
    match modern {
        Some(a) => {
            for x in &a.jvm {
                jvm.extend(x.resolve(&env).into_iter().map(|s| {
                    let s = substitute(&s, &vars);
                    // ignoreList pattern-matches jar file names on the
                    // classpath, and kokomc ships the client jar under the
                    // vanilla version's name. Substituting the loader's id
                    // here (1.20.1-forge-47.4.28.jar) never matches, so
                    // SecureJarHandler module-izes the client jar and forge
                    // dies with a ResolutionException. Renaming the jar
                    // instead breaks 1.6-era FML, which wants <mc>.jar.
                    if s.starts_with("-DignoreList=") {
                        if let Some(stem) = client_jar_stem(&spec.classpath) {
                            if stem != v.id {
                                return s.replace(&format!("{}.jar", v.id), &format!("{stem}.jar"));
                            }
                        }
                    }
                    s
                }));
            }
            // fmlloader finds its libraries through the libraryDirectory
            // property, defaulting to a relative `libraries` that only the
            // official launcher's working directory satisfies. Slim forge
            // 49+ profiles do not set it.
            if !jvm.iter().any(|a| a.starts_with("-DlibraryDirectory=")) {
                jvm.push(format!(
                    "-DlibraryDirectory={}",
                    path_str(&spec.libraries_dir)
                ));
            }
            for x in &a.game {
                game.extend(x.resolve(&env).into_iter().map(|s| substitute(&s, &vars)));
            }
        }
        None => {
            jvm.push(format!(
                "-Djava.library.path={}",
                path_str(&spec.natives_dir)
            ));
            jvm.push(format!("-Dminecraft.launcher.brand={}", spec.launcher_name));
            jvm.push(format!(
                "-Dminecraft.launcher.version={}",
                spec.launcher_version
            ));
            jvm.push("-cp".into());
            jvm.push(vars.get("classpath").cloned().unwrap_or_default());
            let legacy = v.minecraft_arguments.clone().unwrap_or_default();
            game.extend(legacy.split_whitespace().map(|s| substitute(s, &vars)));
            if let (Some(w), Some(h)) = (spec.width, spec.height) {
                game.extend([
                    "--width".into(),
                    w.to_string(),
                    "--height".into(),
                    h.to_string(),
                ]);
            }
            if let Some(s) = &spec.join_server {
                let (host_part, port) = s.rsplit_once(':').unwrap_or((s.as_str(), "25565"));
                game.extend([
                    "--server".into(),
                    host_part.into(),
                    "--port".into(),
                    port.into(),
                ]);
            }
        }
    }
    if let Some(cfg) = &spec.logging_config {
        if let Some(l) = v.logging.as_ref().and_then(|l| l.client.as_ref()) {
            let mut vv = vars.clone();
            vv.insert("path", path_str(cfg));
            jvm.push(substitute(&l.argument, &vv));
        }
    }
    game.extend(spec.extra_game.iter().cloned());

    let mut args = jvm;
    args.push(main);
    args.extend(game);
    Ok(LaunchCommand {
        program: spec.java.clone(),
        args,
        cwd: spec.game_dir.clone(),
    })
}

#[cfg(test)]
mod tests {
    // Forge 1.5.2's json names launchwrapper, jopt-simple, jinput, jutils and both lwjgl jars, and
    // so does the 1.5.2 json it builds on: the classpath carried each of them twice.
    #[test]
    fn the_classpath_keeps_one_entry_per_path() {
        let lib = |n: &str| std::path::PathBuf::from(format!("/libraries/{n}"));
        let paths = vec![
            lib("launchwrapper-1.5.jar"),
            lib("jopt-simple-4.5.jar"),
            lib("launchwrapper-1.5.jar"),
            lib("lwjgl-2.9.0.jar"),
            lib("jopt-simple-4.5.jar"),
            lib("1.5.2.jar"),
        ];
        let out = super::dedupe_classpath(&paths);
        assert_eq!(
            out,
            vec![
                lib("launchwrapper-1.5.jar"),
                lib("jopt-simple-4.5.jar"),
                lib("lwjgl-2.9.0.jar"),
                lib("1.5.2.jar"),
            ]
        );
        assert_eq!(out.last().unwrap(), &lib("1.5.2.jar"));
    }

    /// The classpath separator of the machine the tests run on.
    const CP_SEP: char = if cfg!(windows) { ';' } else { ':' };
    use super::*;
    use crate::meta::Os;

    pub(crate) fn host() -> Env {
        Env {
            os: Os::Linux,
            arch: "x86_64".into(),
            features: HashMap::new(),
        }
    }

    pub(crate) fn spec(version: &str) -> LaunchSpec {
        LaunchSpec {
            java: "/usr/bin/java".into(),
            version: VersionJson::parse(version).unwrap(),
            game_dir: "/g".into(),
            assets_root: "/a".into(),
            libraries_dir: "/l".into(),
            natives_dir: "/n".into(),
            classpath: vec!["/l/a.jar".into(), "/v/client.jar".into()],
            min_mem_mb: Some(512),
            max_mem_mb: Some(2048),
            extra_jvm: vec!["-XX:+UseG1GC".into()],
            extra_game: vec![],
            width: None,
            height: None,
            account: Account {
                name: "Steve".into(),
                uuid: "u-1".into(),
                access_token: "tok".into(),
                xuid: "x1".into(),
                client_id: "c1".into(),
            },
            launcher_name: "koko-launcher".into(),
            launcher_version: "0.1.0".into(),
            logging_config: None,
            join_server: None,
            join_world: None,
            legacy_assets_dir: None,
        }
    }

    const MODERN: &str = r#"{"id":"1.21.4","mainClass":"net.minecraft.client.main.Main","assets":"19","type":"release",
      "arguments":{"game":["--username","${auth_player_name}","--uuid","${auth_uuid}","--accessToken","${auth_access_token}","--assetsDir","${assets_root}",
          {"rules":[{"action":"allow","features":{"has_custom_resolution":true}}],"value":["--width","${resolution_width}","--height","${resolution_height}"]},
          {"rules":[{"action":"allow","features":{"is_quick_play_multiplayer":true}}],"value":["--quickPlayMultiplayer","${quickPlayMultiplayer}"]},
          {"rules":[{"action":"allow","features":{"is_quick_play_singleplayer":true}}],"value":["--quickPlaySingleplayer","${quickPlaySingleplayer}"]}],
        "jvm":["-Djava.library.path=${natives_directory}","-cp","${classpath}"]},
      "logging":{"client":{"argument":"-Dlog4j.configurationFile=${path}","file":{"id":"c.xml","sha1":"s","size":1,"url":"u"}}}}"#;

    #[test]
    fn modern_command_line() {
        let c = build(&spec(MODERN), &host()).unwrap();
        assert_eq!(c.args[0], "-Xms512M");
        assert_eq!(c.args[1], "-Xmx2048M");
        assert_eq!(c.args[2], "-XX:+UseG1GC");
        let i = c
            .args
            .iter()
            .position(|a| a == "net.minecraft.client.main.Main")
            .unwrap();
        assert_eq!(c.args[i - 2], format!("/l/a.jar{CP_SEP}/v/client.jar"));
        assert_eq!(c.args[i - 3], "-cp");
        // fmlloader's library search, added when the profile does not set it
        assert_eq!(c.args[i - 1], "-DlibraryDirectory=/l");
        assert_eq!(&c.args[i + 1..i + 3], ["--username", "Steve"]);
        assert!(!c.args.iter().any(|a| a.contains("${")));
        assert!(!c.args.contains(&"--width".to_string()));
        assert_eq!(c.cwd, PathBuf::from("/g"));
    }

    #[test]
    fn resolution_and_join_server_features() {
        let mut s = spec(MODERN);
        s.width = Some(1280);
        s.height = Some(720);
        s.join_server = Some("play.example.org:25570".into());
        s.logging_config = Some("/cfg/c.xml".into());
        let c = build(&s, &host()).unwrap();
        let j = c.args.join(" ");
        assert!(j.contains("--width 1280 --height 720"));
        assert!(j.contains("--quickPlayMultiplayer play.example.org:25570"));
        assert!(!j.contains("quickPlayPath"));
        assert!(j.contains("-Dlog4j.configurationFile=/cfg/c.xml"));
    }

    #[test]
    fn quick_play_singleplayer() {
        let mut s = spec(MODERN);
        s.join_world = Some("New World".into());
        let c = build(&s, &host()).unwrap();
        let j = c.args.join(" ");
        assert!(j.contains("--quickPlaySingleplayer New World"));
        assert!(!j.contains("quickPlayMultiplayer"));
        assert!(!j.contains("quickPlayPath"));
    }

    const LEGACY: &str = r#"{"id":"1.8.9","mainClass":"net.minecraft.client.main.Main","assets":"1.8","type":"release",
      "minecraftArguments":"--username ${auth_player_name} --session ${auth_session} --version ${version_name} --gameDir ${game_directory} --assetsDir ${assets_root}"}"#;

    #[test]
    fn legacy_command_line_adds_default_jvm_args_and_server() {
        let mut s = spec(LEGACY);
        s.join_server = Some("mc.example.org".into());
        s.width = Some(854);
        s.height = Some(480);
        let c = build(&s, &host()).unwrap();
        let j = c.args.join(" ");
        assert!(j.contains("-Djava.library.path=/n"));
        assert!(j.contains(&format!("-cp /l/a.jar{CP_SEP}/v/client.jar")));
        assert!(j.contains("--session token:tok:u-1"));
        assert!(j.contains("--server mc.example.org --port 25565"));
        assert!(j.contains("--width 854 --height 480"));
    }

    #[test]
    fn missing_main_class_is_an_error() {
        let s = spec(r#"{"id":"x"}"#);
        assert!(matches!(build(&s, &host()), Err(LaunchError::NoMainClass)));
    }

    #[test]
    fn unknown_placeholders_stay_and_token_is_redacted() {
        let v = HashMap::new();
        assert_eq!(substitute("a ${nope} b", &v), "a ${nope} b");
        assert_eq!(substitute("tail ${open", &v), "tail ${open");
        let c = build(&spec(MODERN), &host()).unwrap();
        let shown = c.display_redacted("tok");
        assert!(!shown.contains("tok "));
        assert!(shown.contains("--accessToken ***"));
    }
}

#[cfg(test)]
mod ignorelist_tests {
    use super::*;

    #[test]
    fn ignorelist_matches_the_client_jar_on_disk() {
        let json = r#"{"id":"1.20.1-forge-47.4.28","mainClass":"cpw.mods.bootstraplauncher.BootstrapLauncher",
          "arguments":{"game":[],"jvm":["-DignoreList=bootstraplauncher,${version_name}.jar","-cp","${classpath}"]}}"#;
        let mut s = super::tests::spec(json);
        s.classpath = vec![
            std::path::PathBuf::from(
                "/data/libraries/cpw/mods/bootstraplauncher/1.1.2/bootstraplauncher-1.1.2.jar",
            ),
            std::path::PathBuf::from("/data/versions/1.20.1/1.20.1.jar"),
        ];
        let c = build(&s, &super::tests::host()).unwrap();
        let il = c
            .args
            .iter()
            .find(|a| a.starts_with("-DignoreList="))
            .unwrap();
        assert_eq!(il, "-DignoreList=bootstraplauncher,1.20.1.jar");
    }
}
