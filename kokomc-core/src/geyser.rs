//! Geyser and Floodgate for a Paper server, so Bedrock players can join a Java server.
//!
//! Downloads the latest official builds from download.geysermc.org with the SHA-256 the API
//! publishes, into `plugins/`. Floodgate has no Fabric build, so this is Paper only.

use crate::download::Downloader;
use crate::localserver::ServerJar;
use crate::settings::NetPurpose;
use crate::CoreError;

pub const API: &str = "https://download.geysermc.org/v2/projects";

/// Pick the download for `platform` out of a "latest build" answer. Pure, so it is unit tested.
pub fn parse(
    base: &str,
    project: &str,
    json: &str,
    platform: &str,
) -> Result<ServerJar, CoreError> {
    let v: serde_json::Value =
        serde_json::from_str(json).map_err(|e| CoreError::Invalid(format!("{project}: {e}")))?;
    let version = v["version"].as_str().unwrap_or_default();
    let build = v["build"].as_u64().unwrap_or_default();
    let sha = v["downloads"][platform]["sha256"]
        .as_str()
        .ok_or_else(|| CoreError::NotFound(format!("{project} build for {platform}")))?;
    if version.is_empty() || build == 0 {
        return Err(CoreError::Invalid(format!(
            "{project}: no version in the answer"
        )));
    }
    Ok(ServerJar {
        url: format!("{base}/{project}/versions/{version}/builds/{build}/downloads/{platform}"),
        sha1: None,
        sha256: Some(sha.to_string()),
        size: None,
    })
}

pub async fn resolve(
    d: &Downloader,
    base: &str,
    project: &str,
    platform: &str,
) -> Result<ServerJar, CoreError> {
    let t = d
        .get_text(
            &format!("{base}/{project}/versions/latest/builds/latest"),
            NetPurpose::ServerFiles,
        )
        .await
        .map_err(|e| CoreError::Invalid(e.to_string()))?;
    parse(base, project, &t, platform)
}

pub const NOTES: &str = "Geyser and Floodgate were added to plugins/.\n\
1. Start the server, or restart it if it is already running, so both plugins write their config.\n\
2. Bedrock players connect to this computer on UDP port 19132 (Geyser's default). Open or forward that port for players outside your network; Java players keep using TCP 25565.\n\
3. Floodgate lets Bedrock players join without a Java account. Bedrock names get a prefix (default \".\").\n\
4. Online-mode servers need Floodgate; do not turn online-mode off to make Bedrock work.\n\
A jar already in plugins/ that matches the published SHA-256 is left as it is, so its date may not change.\n\
Geyser and Floodgate are in plugins/. restart the server so they load and write their config, then Bedrock players connect on UDP 19132. kokomc did not open any port.";

#[cfg(test)]
mod tests {
    use super::*;

    // The launcher window shows the last line of NOTES as its whole answer to pressing geyser, so
    // that line has to say what to do next. A disclaimer there leaves the user with "nothing was
    // started" and no idea that the server needs a restart or that Bedrock uses 19132.
    #[test]
    fn the_last_line_says_what_to_do_next() {
        let last = NOTES.lines().last().unwrap_or_default();
        assert!(last.contains("restart the server"), "last line: {last}");
        assert!(last.contains("19132"), "last line: {last}");
        assert!(
            !last.contains("did not start the server"),
            "the last line must not be the disclaimer: {last}"
        );
    }

    #[test]
    fn picks_the_platform_and_hash() {
        let j = r#"{"version":"2.12.1","build":1317,"downloads":{"spigot":{"name":"Geyser-Spigot.jar","sha256":"abcd"}}}"#;
        let jar = parse("https://x/v2/projects", "geyser", j, "spigot").unwrap();
        assert_eq!(
            jar.url,
            "https://x/v2/projects/geyser/versions/2.12.1/builds/1317/downloads/spigot"
        );
        assert_eq!(jar.sha256.as_deref(), Some("abcd"));
        assert!(parse("https://x", "geyser", j, "fabric").is_err());
        assert!(parse("https://x", "geyser", "{}", "spigot").is_err());
    }
}
