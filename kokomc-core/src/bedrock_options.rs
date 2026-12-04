//! Per-instance Bedrock options, in two honest layers.
//!
//! 1. Client flags and environment: what `mcpelauncher-client --help` really offers, plus Mesa and
//!    NVIDIA driver variables. These are applied in `bedrock::apply_settings`.
//! 2. Game options: keys of the game's own `options.txt` (documented at
//!    minecraft.wiki/w/Options.txt_(Bedrock_Edition)). kokomc writes the chosen keys into the
//!    instance's `options.txt` right before the client starts. The game may rewrite the file or
//!    clamp values at runtime, and recent versions can override some keys (render distance), so a
//!    value is a request, not a guarantee.
//!
//! The client has no flag for fullscreen, UI scale or FPS cap. Those exist only as game options.

use crate::CoreError;
use std::collections::BTreeMap;
use std::path::Path;

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Kind {
    Bool,
    Int { min: i64, max: i64 },
    Float { min: f64, max: f64 },
}

#[derive(Debug, Clone, Copy)]
pub struct Known {
    pub key: &'static str,
    pub label: &'static str,
    pub kind: Kind,
    pub note: &'static str,
}

const fn b(key: &'static str, label: &'static str, note: &'static str) -> Known {
    Known {
        key,
        label,
        kind: Kind::Bool,
        note,
    }
}
const fn i(
    key: &'static str,
    label: &'static str,
    min: i64,
    max: i64,
    note: &'static str,
) -> Known {
    Known {
        key,
        label,
        kind: Kind::Int { min, max },
        note,
    }
}
const fn f(
    key: &'static str,
    label: &'static str,
    min: f64,
    max: f64,
    note: &'static str,
) -> Known {
    Known {
        key,
        label,
        kind: Kind::Float { min, max },
        note,
    }
}

/// Keys from the wiki's options.txt page. The notes say what is known; nothing here was
/// checked against a running game.
pub const KNOWN: &[Known] = &[
    b(
        "gfx_fullscreen",
        "fullscreen",
        "starts in fullscreen; the client has no flag for it",
    ),
    b(
        "gfx_vsync",
        "v-sync",
        "game v-sync (see also the driver v-sync setting)",
    ),
    i("gfx_max_framerate", "fps limit", 0, 250, "0 is unlimited"),
    i(
        "gfx_viewdistance",
        "render distance (blocks)",
        80,
        1536,
        "recent versions may clamp this",
    ),
    i("gfx_field_of_view", "field of view", 30, 110, "degrees"),
    f("gfx_gamma", "brightness", 0.0, 1.0, ""),
    f(
        "gfx_guiscale_offset",
        "ui scale offset",
        -4.0,
        4.0,
        "relative to the automatic scale",
    ),
    b(
        "gfx_ui_profile",
        "pocket ui",
        "1 is the pocket UI, 0 the classic UI",
    ),
    i(
        "gfx_msaa",
        "anti-aliasing (msaa)",
        1,
        16,
        "1, 2, 4, 8 or 16",
    ),
    b("gfx_smoothlighting", "smooth lighting", ""),
    b("gfx_fancyskies", "fancy skies", ""),
    b("gfx_toggleclouds", "clouds", "needs fancy skies"),
    b("gfx_hidehud", "hide hud", ""),
    b("gfx_hidehand", "hide hand", ""),
    f("gfx_interface_opacity", "hud opacity", 0.0, 1.0, ""),
    f("audio_main", "master volume", 0.0, 1.0, ""),
    f("audio_music", "music volume", 0.0, 1.0, ""),
    f("audio_sound", "sound effects volume", 0.0, 1.0, ""),
    f("audio_ambient", "ambient volume", 0.0, 1.0, ""),
];

pub fn known(key: &str) -> Option<&'static Known> {
    KNOWN.iter().find(|k| k.key == key)
}

/// Check and normalise a value for a known key (`on`/`off` become `1`/`0`).
pub fn normalise(key: &str, value: &str) -> Result<String, CoreError> {
    let k = known(key).ok_or_else(|| {
        CoreError::Invalid(format!(
            "{key} is not a known Bedrock option; see `kokomc bedrock-options --known`"
        ))
    })?;
    let bad = |what: &str| CoreError::Invalid(format!("{key} takes {what}"));
    match k.kind {
        Kind::Bool => match value {
            "1" | "on" | "true" => Ok("1".into()),
            "0" | "off" | "false" => Ok("0".into()),
            _ => Err(bad("on or off")),
        },
        Kind::Int { min, max } => {
            let n: i64 = value
                .parse()
                .map_err(|_| bad(&format!("a whole number {min} to {max}")))?;
            if n < min || n > max || (key == "gfx_msaa" && ![1, 2, 4, 8, 16].contains(&n)) {
                return Err(bad(&format!("a value from {min} to {max}")));
            }
            Ok(n.to_string())
        }
        Kind::Float { min, max } => {
            let n: f64 = value
                .parse()
                .map_err(|_| bad(&format!("a number {min} to {max}")))?;
            if !(min..=max).contains(&n) {
                return Err(bad(&format!("a number from {min} to {max}")));
            }
            Ok(value.to_string())
        }
    }
}

/// Put `values` into the options file at `path` (`key:value` per line). Other lines are kept.
/// Creates the file when it does not exist yet.
pub fn write_options(path: &Path, values: &BTreeMap<String, String>) -> Result<(), CoreError> {
    if values.is_empty() {
        return Ok(());
    }
    let old = std::fs::read_to_string(path).unwrap_or_default();
    std::fs::write(path, merge_options(&old, values)).or_else(|_| {
        if let Some(p) = path.parent() {
            std::fs::create_dir_all(p)?;
        }
        std::fs::write(path, merge_options(&old, values))
    })?;
    Ok(())
}

pub fn merge_options(existing: &str, values: &BTreeMap<String, String>) -> String {
    let mut done: Vec<&str> = Vec::new();
    let mut out: Vec<String> = existing
        .lines()
        .map(|line| match line.split_once(':') {
            Some((k, _)) if values.contains_key(k) => {
                done.push(k);
                format!("{k}:{}", values[k])
            }
            _ => line.to_string(),
        })
        .collect();
    for (k, v) in values {
        if !done.contains(&k.as_str()) {
            out.push(format!("{k}:{v}"));
        }
    }
    out.join("\n") + "\n"
}

/// Mesa wants `4.6` as GL and `460` as GLSL version.
pub fn mesa_glsl_version(gl: &str) -> Option<String> {
    let (a, b) = gl.split_once('.')?;
    let (a, b): (u32, u32) = (a.parse().ok()?, b.parse().ok()?);
    (b < 10).then(|| format!("{a}{b}0"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn values_are_checked() {
        assert_eq!(normalise("gfx_fullscreen", "on").unwrap(), "1");
        assert_eq!(normalise("gfx_max_framerate", "144").unwrap(), "144");
        assert!(normalise("gfx_max_framerate", "999").is_err());
        assert!(normalise("gfx_msaa", "3").is_err());
        assert_eq!(normalise("gfx_msaa", "4").unwrap(), "4");
        assert!(normalise("audio_main", "1.5").is_err());
        assert!(normalise("nonsense", "1").is_err());
    }

    #[test]
    fn merge_keeps_other_lines_and_adds_missing() {
        let mut m = BTreeMap::new();
        m.insert("gfx_fullscreen".to_string(), "1".to_string());
        m.insert("gfx_vsync".to_string(), "0".to_string());
        let out = merge_options("gfx_fullscreen:0\nmp_username:Steve\n", &m);
        assert_eq!(out, "gfx_fullscreen:1\nmp_username:Steve\ngfx_vsync:0\n");
    }

    #[test]
    fn write_creates_dirs_and_keeps_lines() {
        let d = std::env::temp_dir().join(format!("koko-bo-{}", std::process::id()));
        let f = d.join("minecraftpe").join("options.txt");
        let mut m = BTreeMap::new();
        m.insert("gfx_vsync".to_string(), "0".to_string());
        write_options(&f, &m).unwrap();
        std::fs::write(&f, "mp_username:Steve\ngfx_vsync:1\n").unwrap();
        write_options(&f, &m).unwrap();
        assert_eq!(
            std::fs::read_to_string(&f).unwrap(),
            "mp_username:Steve\ngfx_vsync:0\n"
        );
        let _ = std::fs::remove_dir_all(&d);
    }

    #[test]
    fn glsl_version() {
        assert_eq!(mesa_glsl_version("4.6").as_deref(), Some("460"));
        assert_eq!(mesa_glsl_version("3.3").as_deref(), Some("330"));
        assert_eq!(mesa_glsl_version("x"), None);
    }
}
