//! Launch helpers: gamemode, MangoHud, NVIDIA offload and an X11 fallback for Wayland trouble.
//! Composition is a pure function so it can be tested without any of these tools installed.

use std::collections::HashMap;

/// One known helper.
pub struct Tool {
    pub id: &'static str,
    pub program: &'static str,
    pub about: &'static str,
}

pub const TOOLS: &[Tool] = &[
    Tool {
        id: "gamemode",
        program: "gamemoderun",
        about: "Ask Feral GameMode for a CPU governor boost while the game runs",
    },
    Tool {
        id: "mangohud",
        program: "mangohud",
        about: "Show the MangoHud overlay (fps, frame time)",
    },
    Tool {
        id: "prime",
        program: "",
        about: "Run on the NVIDIA GPU (PRIME render offload environment variables)",
    },
];

#[derive(Debug, Default, PartialEq, Eq)]
pub struct Composed {
    /// Command words placed in front of the Java command.
    pub prefix: Vec<String>,
    pub env: HashMap<String, String>,
    /// Plain notes for tools that were asked for but skipped.
    pub notes: Vec<String>,
}

/// `is_found` says whether a program is on PATH. `linux` gates the X11 fallback and PRIME.
/// Where Linux distributions put the shared libraries LWJGL can be pointed at.
const LIB_DIRS: &[&str] = &[
    "/usr/lib64",
    "/usr/lib",
    "/usr/lib/x86_64-linux-gnu",
    "/usr/lib/aarch64-linux-gnu",
    "/lib/x86_64-linux-gnu",
    "/lib/aarch64-linux-gnu",
    "/usr/local/lib",
    "/usr/lib/arm-linux-gnueabihf",
];

/// First existing `<dir>/<file>` among `dirs`.
pub fn find_lib(dirs: &[&str], file: &str) -> Option<std::path::PathBuf> {
    dirs.iter()
        .map(|d| std::path::Path::new(d).join(file))
        .find(|p| p.exists())
}

/// JVM flags that point LWJGL at the system GLFW / OpenAL, and notes for what could not be found.
pub fn system_lib_flags(glfw: bool, openal: bool, dirs: &[&str]) -> (Vec<String>, Vec<String>) {
    let (mut flags, mut notes) = (Vec::new(), Vec::new());
    for (want, file, prop, name) in [
        (glfw, "libglfw.so.3", "org.lwjgl.glfw.libname", "GLFW"),
        (
            openal,
            "libopenal.so.1",
            "org.lwjgl.openal.libname",
            "OpenAL",
        ),
    ] {
        if !want {
            continue;
        }
        match find_lib(dirs, file) {
            Some(p) => flags.push(format!("-D{prop}={}", p.display())),
            None => notes.push(format!(
                "system {name} ({file}) not found, using the one bundled with the game"
            )),
        }
    }
    (flags, notes)
}

pub fn system_lib_dirs() -> &'static [&'static str] {
    LIB_DIRS
}

pub fn compose(
    tools: &[String],
    force_x11: bool,
    linux: bool,
    is_found: impl Fn(&str) -> bool,
) -> Composed {
    let mut c = Composed::default();
    if force_x11 {
        if linux {
            // XWayland is slower to start but avoids most GLFW-on-Wayland failures.
            c.prefix
                .extend(["env", "-u", "WAYLAND_DISPLAY"].map(String::from));
        } else {
            c.notes
                .push("force X11 only applies on Linux, skipped".into());
        }
    }
    for id in tools {
        match id.as_str() {
            "prime" => {
                if linux {
                    c.env.insert("__NV_PRIME_RENDER_OFFLOAD".into(), "1".into());
                    c.env
                        .insert("__GLX_VENDOR_LIBRARY_NAME".into(), "nvidia".into());
                    c.env
                        .insert("__VK_LAYER_NV_optimus".into(), "NVIDIA_only".into());
                } else {
                    c.notes.push("prime only applies on Linux, skipped".into());
                }
            }
            other => match TOOLS.iter().find(|t| t.id == other) {
                Some(t) if is_found(t.program) => c.prefix.push(t.program.to_string()),
                Some(t) => c
                    .notes
                    .push(format!("{} is not installed, skipped", t.program)),
                None => c.notes.push(format!("unknown tool {other}, skipped")),
            },
        }
    }
    c
}

/// True when `program` is an executable file somewhere on PATH.
pub fn on_path(program: &str) -> bool {
    let Some(paths) = std::env::var_os("PATH") else {
        return false;
    };
    std::env::split_paths(&paths).any(|d| {
        let p = d.join(program);
        #[cfg(windows)]
        let p = if p.extension().is_none() {
            p.with_extension("exe")
        } else {
            p
        };
        p.is_file()
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn s(v: &[&str]) -> Vec<String> {
        v.iter().map(|x| x.to_string()).collect()
    }

    #[test]
    fn found_tools_become_a_prefix_in_order() {
        let c = compose(&s(&["gamemode", "mangohud"]), false, true, |_| true);
        assert_eq!(c.prefix, s(&["gamemoderun", "mangohud"]));
        assert!(c.notes.is_empty());
    }

    #[test]
    fn a_missing_tool_is_skipped_with_a_note_not_a_failed_launch() {
        let c = compose(&s(&["mangohud"]), false, true, |_| false);
        assert!(c.prefix.is_empty());
        assert_eq!(c.notes, s(&["mangohud is not installed, skipped"]));
    }

    #[test]
    fn prime_sets_environment_only_on_linux() {
        let c = compose(&s(&["prime"]), false, true, |_| false);
        assert_eq!(
            c.env.get("__NV_PRIME_RENDER_OFFLOAD").map(String::as_str),
            Some("1")
        );
        let w = compose(&s(&["prime"]), false, false, |_| false);
        assert!(w.env.is_empty() && w.notes.len() == 1);
    }

    #[test]
    fn system_libs_are_found_or_noted() {
        let dir = std::env::temp_dir().join(format!("koko-syslib-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(dir.join("libglfw.so.3"), b"").unwrap();
        let d = dir.to_str().unwrap().to_string();
        let (flags, notes) = system_lib_flags(true, true, &[d.as_str()]);
        assert_eq!(flags.len(), 1);
        assert!(flags[0].starts_with("-Dorg.lwjgl.glfw.libname="));
        assert_eq!(notes.len(), 1);
        assert!(notes[0].contains("OpenAL"));
        assert!(system_lib_flags(false, false, &[d.as_str()]).0.is_empty());
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn force_x11_unsets_the_wayland_display_first() {
        let c = compose(&s(&["gamemode"]), true, true, |_| true);
        assert_eq!(
            c.prefix,
            s(&["env", "-u", "WAYLAND_DISPLAY", "gamemoderun"])
        );
    }

    #[test]
    fn unknown_ids_are_reported() {
        let c = compose(&s(&["nope"]), false, true, |_| true);
        assert_eq!(c.notes, s(&["unknown tool nope, skipped"]));
    }
}
