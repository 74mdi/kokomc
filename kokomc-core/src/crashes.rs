//! Spot known crash patterns in game logs and say what usually fixes them.

/// A recognized problem in a log, with a plain-language fix.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Finding {
    pub rule: &'static str,
    /// The matched line, trimmed.
    pub evidence: String,
    pub fix: &'static str,
}

/// Scan log text for known crash causes. First match per rule wins.
pub fn analyze(text: &str) -> Vec<Finding> {
    let rules: &[(&str, &[&str], &str)] = &[
        (
            "module conflict",
            &["java.lang.module.ResolutionException"],
            "a jar in the mods folder is being read as a second copy of Minecraft: it contains minecraft's own code, usually a wrongly downloaded or wrongly named file. Remove that jar; the end of the error line names the mod that tripped over it",
        ),
        (
            "out of memory",
            &["java.lang.OutOfMemoryError", "OutOfMemoryError"],
            "the game ran out of memory: raise the memory limit in the instance options (or run `kokomc tune`)",
        ),
        (
            "mixin failure",
            &["Mixin apply failed", "mixin apply failed", "MixinApplyError"],
            "a mod's code patch failed: update or remove the mod named near this line (`kokomc mods bisect` finds it)",
        ),
        (
            "missing dependency",
            &["Missing or unsupported mandatory dependencies", "requires any version of", "ModResolutionException"],
            "a required mod is missing or the wrong version: the line names what is needed",
        ),
        (
            "java too new for mod",
            &["Unsupported class file major version"],
            "a mod was built for an older Java: pick an older Java in the instance options",
        ),
        (
            "java too old",
            &["has been compiled by a more recent version of the Java Runtime"],
            "the game or a mod needs a newer Java: pick a newer one in the instance options",
        ),
        (
            "graphics",
            &["GLFW error", "Failed to create window", "no support for OpenGL", "GLX", "failed to initialize OpenGL"],
            "graphics driver trouble: update the GPU driver; `kokomc doctor` lists the card and driver",
        ),
        (
            "native crash (Bedrock)",
            &["Segmentation fault", "SIGSEGV", "SIGABRT", "Illegal instruction", "SIGILL"],
            "the Bedrock client crashed in native code: run `kokomc doctor` (CPU and OpenGL), try `kokomc instance set <id> --bedrock-gles on`, and make sure the game build matches the client (`kokomc bedrock-games`)",
        ),
        (
            "game library missing (Bedrock)",
            &["libminecraftpe.so: cannot open", "libminecraftpe.so: No such file", "Could not load libminecraftpe"],
            "the game files are missing or incomplete: import your own APK again with `kokomc bedrock-import`",
        ),
        (
            "audio (Bedrock)",
            &["FMOD error", "FMOD failed", "Failed to initialize FMOD"],
            "sound could not start: start PulseAudio/PipeWire, or run `kokomc instance set <id> --bedrock-no-audio on`",
        ),
        (
            "EGL context (Bedrock)",
            &["eglCreateContext", "EGL_BAD", "eglInitialize failed"],
            "OpenGL could not start: update Mesa or the GPU driver, try `--bedrock-gles on` or `--bedrock-gpu offload`",
        ),
        (
            "incompatible mods",
            &["Incompatible mod set", "incompatible with", "Conflicting"],
            "two mods disagree: the line names them; disable one (`kokomc mods bisect` narrows it down)",
        ),
    ];
    let mut out = Vec::new();
    for (rule, needles, fix) in rules {
        for line in text.lines() {
            if needles.iter().any(|n| line.contains(n)) {
                out.push(Finding {
                    rule,
                    evidence: line.trim().chars().take(160).collect(),
                    fix,
                });
                break;
            }
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn finds_oom_and_mixin() {
        let log = "[12:00] info\n[12:01] java.lang.OutOfMemoryError: Java heap space\n[12:02] Mixin apply failed for sodium.mixins.json";
        let f = analyze(log);
        assert_eq!(f.len(), 2);
        assert_eq!(f[0].rule, "out of memory");
        assert_eq!(f[1].rule, "mixin failure");
    }

    #[test]
    fn finds_java_mismatch_both_ways() {
        assert_eq!(
            analyze("Exception: Unsupported class file major version 61")[0].rule,
            "java too new for mod"
        );
        assert_eq!(
            analyze("net/x has been compiled by a more recent version of the Java Runtime (class file version 65.0)")[0].rule,
            "java too old"
        );
    }

    #[test]
    fn finds_bedrock_causes() {
        let f =
            analyze("starting\nSegmentation fault (core dumped)\nFMOD error: output init failed\n");
        assert!(f.iter().any(|x| x.rule == "native crash (Bedrock)"));
        assert!(f.iter().any(|x| x.rule == "audio (Bedrock)"));
        assert_eq!(
            analyze("eglCreateContext failed")[0].rule,
            "EGL context (Bedrock)"
        );
    }

    #[test]
    fn clean_log_finds_nothing() {
        assert!(analyze("[12:00] [Render thread/INFO]: everything is fine").is_empty());
    }
}
