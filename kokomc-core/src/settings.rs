//! Global settings, stored as `settings.toml`.

use crate::CoreError;
use serde::{Deserialize, Serialize};
use std::path::Path;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Settings {
    /// `dark`, `light` or `system`.
    pub theme: String,
    pub accent: String,
    pub language: String,
    pub ui_scale_percent: u32,
    pub download_concurrency: usize,
    /// Empty means no proxy. `http://host:port` or `socks5://host:port`.
    pub proxy: String,
    pub default_min_mem_mb: u32,
    pub default_max_mem_mb: u32,
    /// `vanilla`, `performance` or `modded`.
    pub jvm_preset: String,
    pub check_launcher_updates: bool,
    /// Download, verify and install a newer kokomc release by itself when one is found.
    pub auto_update_koko: bool,
    /// What the launcher does once a game has started: `keep`, `minimize` or `close`.
    pub on_game_launch: String,
    /// Keep the official mcpelauncher build current for Bedrock instances.
    pub auto_update_mcpelauncher: bool,
    /// The first-run setup was finished or skipped.
    pub setup_done: bool,
    /// Which mcpelauncher builds to follow: `stable` (full releases) or `beta` (pre-releases too).
    pub mcpe_channel: String,
    /// Which launcher releases to follow: `stable` (full releases only) or `beta` (pre-releases too).
    pub update_channel: String,
    /// Exact mcpelauncher version to stay on, for example `1.1.1.802`. Empty follows the channel.
    pub mcpe_pin: String,
    pub fetch_version_manifest: bool,
    pub fetch_mod_apis: bool,
    /// Turns off every network request the launcher makes on its own.
    pub offline_mode: bool,
    /// Azure client id for the Microsoft login, see docs/microsoft-login.md.
    pub ms_client_id: String,
    pub curseforge_api_key: String,
    pub reduce_motion: bool,
    pub high_contrast: bool,
    /// Fullscreen, large-type mode for TVs and handhelds like the Steam Deck.
    pub deck_mode: bool,
    /// Show the running game in Discord status while an instance plays.
    pub discord_presence: bool,
    /// Discord application id from discord.com/developers (free to create).
    /// Empty turns Discord status off; kokomc has no id of its own yet.
    pub discord_app_id: String,
    /// Window size in logical pixels, so the launcher opens the way it was left.
    pub window_w: u32,
    pub window_h: u32,
    /// The window was maximized when it was closed.
    pub window_max: bool,
}

impl Default for Settings {
    fn default() -> Settings {
        Settings {
            theme: "dark".into(),
            accent: "blue".into(),
            language: "en".into(),
            ui_scale_percent: 100,
            download_concurrency: 12,
            proxy: String::new(),
            default_min_mem_mb: 512,
            default_max_mem_mb: 4096,
            jvm_preset: "vanilla".into(),
            check_launcher_updates: true,
            auto_update_koko: false,
            on_game_launch: "keep".into(),
            auto_update_mcpelauncher: true,
            setup_done: false,
            mcpe_channel: "stable".into(),
            update_channel: "beta".into(),
            mcpe_pin: String::new(),
            fetch_version_manifest: true,
            fetch_mod_apis: true,
            offline_mode: false,
            ms_client_id: String::new(),
            curseforge_api_key: String::new(),
            reduce_motion: false,
            high_contrast: false,
            deck_mode: false,
            discord_presence: true,
            discord_app_id: String::new(),
            window_w: 980,
            window_h: 640,
            window_max: false,
        }
    }
}

impl Settings {
    pub fn load(path: &Path) -> Result<Settings, CoreError> {
        match std::fs::read_to_string(path) {
            Ok(t) => toml::from_str(&t)
                .map_err(|e| CoreError::Config(format!("{}: {e}", path.display()))),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(Settings::default()),
            Err(e) => Err(e.into()),
        }
    }

    pub fn save(&self, path: &Path) -> Result<(), CoreError> {
        if let Some(p) = path.parent() {
            std::fs::create_dir_all(p)?;
        }
        let tmp = path.with_extension("toml.tmp");
        std::fs::write(
            &tmp,
            toml::to_string_pretty(self).map_err(|e| CoreError::Config(e.to_string()))?,
        )?;
        // The file can hold the CurseForge key: keep it to the owner.
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            std::fs::set_permissions(&tmp, std::fs::Permissions::from_mode(0o600))?;
        }
        std::fs::rename(tmp, path)?;
        Ok(())
    }

    /// The client id from the environment wins over the settings file.
    pub fn client_id(&self) -> String {
        std::env::var("KOKOMC_MS_CLIENT_ID")
            .ok()
            .filter(|s| !s.trim().is_empty())
            .unwrap_or_else(|| self.ms_client_id.clone())
    }

    /// The CurseForge key from the environment wins over the settings file.
    pub fn curseforge_key(&self) -> String {
        std::env::var("KOKOMC_CURSEFORGE_KEY")
            .ok()
            .filter(|s| !s.trim().is_empty())
            .unwrap_or_else(|| self.curseforge_api_key.clone())
    }

    /// Whether the launcher may contact the network by itself for this purpose.
    pub fn allows_network(&self, purpose: NetPurpose) -> bool {
        if self.offline_mode {
            return false;
        }
        match purpose {
            NetPurpose::UpdateCheck => self.check_launcher_updates,
            NetPurpose::VersionManifest => self.fetch_version_manifest,
            NetPurpose::ModApis => self.fetch_mod_apis,
            // No toggle of its own: installing a runtime is a download a person asked for, and
            // offline mode is the only thing that stops it.
            NetPurpose::JavaRuntime => true,
            // Same for the server page: set up, geyser and start all fetch files.
            NetPurpose::ServerFiles => true,
            NetPurpose::SignIn => true,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NetPurpose {
    UpdateCheck,
    VersionManifest,
    ModApis,
    /// Downloading a Java runtime. No toggle covers it, so offline mode alone stops it.
    JavaRuntime,
    /// Downloading server files: the server jar, Geyser, or the runtime a server version needs.
    ServerFiles,
    /// Signing in to a Microsoft account. No toggle covers it, so offline mode alone stops it.
    SignIn,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn roundtrip_and_defaults_for_missing_file() {
        let d = tempfile::tempdir().unwrap();
        let p = d.path().join("s/settings.toml");
        assert_eq!(Settings::load(&p).unwrap(), Settings::default());
        let s = Settings {
            theme: "light".into(),
            download_concurrency: 4,
            ..Settings::default()
        };
        s.save(&p).unwrap();
        assert_eq!(Settings::load(&p).unwrap(), s);
    }

    #[test]
    fn partial_files_are_rejected_with_a_path_in_the_error() {
        let d = tempfile::tempdir().unwrap();
        let p = d.path().join("settings.toml");
        std::fs::write(&p, "theme = [").unwrap();
        assert!(Settings::load(&p)
            .unwrap_err()
            .to_string()
            .contains("settings.toml"));
    }

    #[test]
    fn offline_master_switch_beats_the_individual_ones() {
        let mut s = Settings::default();
        assert!(s.allows_network(NetPurpose::ModApis));
        s.fetch_mod_apis = false;
        assert!(!s.allows_network(NetPurpose::ModApis));
        s.fetch_mod_apis = true;
        s.offline_mode = true;
        assert!(!s.allows_network(NetPurpose::UpdateCheck));
    }

    #[cfg(unix)]
    #[test]
    fn saved_settings_are_owner_only() {
        use std::os::unix::fs::PermissionsExt;
        let d = tempfile::tempdir().unwrap();
        let p = d.path().join("settings.toml");
        Settings::default().save(&p).unwrap();
        let mode = std::fs::metadata(&p).unwrap().permissions().mode() & 0o777;
        assert_eq!(mode, 0o600);
    }
}
