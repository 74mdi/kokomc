//! LiteLoader (Minecraft 1.5.2 to 1.12.2): a tweaker on top of the old launchwrapper.
//! Versions come from dl.liteloader.com; the jar comes from the project's snapshot maven.

use crate::CoreError;
use crate::meta::VersionJson;

pub const VERSIONS_URL: &str = "https://dl.liteloader.com/versions/versions.json";
const SNAPSHOT_REPO: &str = "https://repo.mumfrey.com/content/repositories/snapshots";
pub const ARTEFACT: &str = "com.mumfrey:liteloader";

/// One LiteLoader build for a Minecraft version.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Build {
    /// e.g. `1.12.2-SNAPSHOT`
    pub version: String,
    pub tweak_class: String,
    /// `(name, maven url)` of the libraries the build needs.
    pub libraries: Vec<(String, Option<String>)>,
}

fn cfg(e: impl ToString) -> CoreError {
    CoreError::Config(e.to_string())
}

/// The newest build for `mc` from the `versions.json` text, if LiteLoader supports that version.
pub fn parse_build(json: &str, mc: &str) -> Result<Option<Build>, CoreError> {
    let v: serde_json::Value = serde_json::from_str(json).map_err(cfg)?;
    let Some(b) = v["versions"][mc]["snapshots"][ARTEFACT]["latest"].as_object() else {
        return Ok(None);
    };
    let version = b
        .get("version")
        .and_then(|x| x.as_str())
        .ok_or_else(|| cfg("liteloader build without a version"))?
        .to_string();
    let tweak_class = b
        .get("tweakClass")
        .and_then(|x| x.as_str())
        .unwrap_or("com.mumfrey.liteloader.launch.LiteLoaderTweaker")
        .to_string();
    let libraries = b
        .get("libraries")
        .and_then(|x| x.as_array())
        .map(|a| {
            a.iter()
                .filter_map(|l| {
                    Some((
                        l.get("name")?.as_str()?.to_string(),
                        l.get("url").and_then(|u| u.as_str()).map(str::to_string),
                    ))
                })
                .collect()
        })
        .unwrap_or_default();
    Ok(Some(Build {
        version,
        tweak_class,
        libraries,
    }))
}

/// `1.12.2-20171128.144431-4` from the snapshot `maven-metadata.xml`.
pub fn snapshot_file_stem(xml: &str, version: &str) -> Option<String> {
    let tag = |t: &str| {
        let open = format!("<{t}>");
        let rest = xml.split(&open).nth(1)?;
        Some(rest.split(&format!("</{t}>")).next()?.to_string())
    };
    let base = version.strip_suffix("-SNAPSHOT")?;
    Some(format!(
        "{base}-{}-{}",
        tag("timestamp")?,
        tag("buildNumber")?
    ))
}

pub fn jar_url(version: &str, stem: &str) -> String {
    format!("{SNAPSHOT_REPO}/com/mumfrey/liteloader/{version}/liteloader-{stem}.jar")
}

pub fn metadata_url(version: &str) -> String {
    format!("{SNAPSHOT_REPO}/com/mumfrey/liteloader/{version}/maven-metadata.xml")
}

/// The loader's version json (before merging over vanilla). The LiteLoader jar itself is a library
/// named `com.mumfrey:liteloader:<version>`.
pub fn profile(b: &Build, mc: &str, vanilla_args: &str) -> Result<VersionJson, CoreError> {
    let mut libs = vec![serde_json::json!({"name": format!("{ARTEFACT}:{}", b.version)})];
    for (name, url) in &b.libraries {
        let mut l = serde_json::json!({ "name": name });
        match url {
            Some(u) => l["url"] = u.clone().into(),
            // Mojang's library server has launchwrapper but not asm-all; Maven Central has it.
            None if !name.starts_with("net.minecraft:") => {
                l["url"] = "https://repo1.maven.org/maven2/".into()
            }
            None => {}
        }
        libs.push(l);
    }
    let j = serde_json::json!({
        "id": format!("{mc}-LiteLoader{}", b.version),
        "inheritsFrom": mc,
        "mainClass": "net.minecraft.launchwrapper.Launch",
        "minecraftArguments": format!("{vanilla_args} --tweakClass {}", b.tweak_class),
        "libraries": libs,
    });
    VersionJson::parse(&j.to_string()).map_err(cfg)
}

#[cfg(test)]
mod tests {
    use super::*;

    const SAMPLE: &str = r#"{"versions":{"1.12.2":{"snapshots":{"com.mumfrey:liteloader":{"latest":{"tweakClass":"com.mumfrey.liteloader.launch.LiteLoaderTweaker","libraries":[{"name":"net.minecraft:launchwrapper:1.12"},{"name":"org.spongepowered:mixin:0.7.4-SNAPSHOT","url":"https://repo.spongepowered.org/maven/"}],"version":"1.12.2-SNAPSHOT"}}}}}}"#;

    #[test]
    fn finds_the_build_for_a_version() {
        let b = parse_build(SAMPLE, "1.12.2").unwrap().unwrap();
        assert_eq!(b.version, "1.12.2-SNAPSHOT");
        assert_eq!(b.libraries.len(), 2);
        assert_eq!(parse_build(SAMPLE, "1.13").unwrap(), None);
    }

    #[test]
    fn snapshot_stem_and_urls() {
        let xml = "<snapshot><timestamp>20171128.144431</timestamp><buildNumber>4</buildNumber></snapshot>";
        let stem = snapshot_file_stem(xml, "1.12.2-SNAPSHOT").unwrap();
        assert_eq!(stem, "1.12.2-20171128.144431-4");
        assert!(jar_url("1.12.2-SNAPSHOT", &stem)
            .ends_with("1.12.2-SNAPSHOT/liteloader-1.12.2-20171128.144431-4.jar"));
    }

    #[test]
    fn profile_adds_the_tweak_class() {
        let b = parse_build(SAMPLE, "1.12.2").unwrap().unwrap();
        let p = profile(&b, "1.12.2", "--username ${auth_player_name}").unwrap();
        let args = p.minecraft_arguments.unwrap();
        assert!(args.ends_with("--tweakClass com.mumfrey.liteloader.launch.LiteLoaderTweaker"));
        assert_eq!(
            p.libraries[0].name,
            "com.mumfrey:liteloader:1.12.2-SNAPSHOT"
        );
    }
}
