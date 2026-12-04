//! Reading a game log and saying what probably went wrong, in plain words.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CrashKind {
    OutOfMemory,
    WrongJava,
    MissingModDependency,
    DuplicateMod,
    GraphicsDriver,
    ShaderFailure,
    JvmCrash,
    MixinFailure,
    WrongGameVersion,
    WaylandWindow,
    MissingNativeLibrary,
    DiskFull,
    CorruptFile,
    PermissionDenied,
    PortInUse,
    OldOpenGl,
    LoaderTooOld,
    ModuleConflict,
    LwjglBroken,
    XDisplayMissing,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CrashHint {
    pub kind: CrashKind,
    pub title: String,
    pub advice: String,
}

fn java_for_class_version(major: u32) -> Option<u32> {
    // Class file major 52 is Java 8, and each release adds one.
    major.checked_sub(44).filter(|j| *j >= 8)
}

fn class_version(log: &str) -> Option<u32> {
    let i = log.find("class file version ")?;
    let rest = &log[i + "class file version ".len()..];
    let digits: String = rest.chars().take_while(|c| c.is_ascii_digit()).collect();
    digits.parse().ok()
}

/// The `Modules A and B export package C to module D` tail of a
/// `java.lang.module.ResolutionException` line: (A, B, package, module).
fn module_conflict(line: &str) -> Option<(String, String, String, String)> {
    let i = line.find("Modules ")? + "Modules ".len();
    let rest = &line[i..];
    let (mods, tail) = rest.split_once(" export package ")?;
    let (a, b) = mods.split_once(" and ")?;
    let (pkg, m) = tail.split_once(" to module ")?;
    let m = m.trim_end_matches(['.', ' ']).to_string();
    Some((a.trim().into(), b.trim().into(), pkg.trim().into(), m))
}

pub fn analyze(log: &str) -> Vec<CrashHint> {
    let mut out = Vec::new();
    let has = |s: &str| log.contains(s);
    if let Some(line) = log.lines().find(|l| {
        l.contains("java.lang.module.ResolutionException") && l.contains(" export package ")
    }) {
        let advice = match module_conflict(line) {
            Some((a, b, pkg, m)) => format!(
                "Java is reading '{b}' as a second copy of Minecraft itself: it and '{a}' both carry the package {pkg}, which Java refuses. One of the jars in this instance's mods folder contains minecraft's own code, usually a wrongly downloaded or wrongly named file. Remove that jar and the game should start; the error names the {m} mod as the one that tripped over it."
            ),
            None => "Java found two modules shipping the same Minecraft package. One of the jars in the mods folder is not a real mod: it contains minecraft's own code, usually a wrongly downloaded or wrongly named file. Remove it and the game should start.".into(),
        };
        out.push(CrashHint {
            kind: CrashKind::ModuleConflict,
            title: "A jar in the mods folder is not a real mod".into(),
            advice,
        });
    }
    if has("Could not open X display connection")
        || (has("org.lwjgl.LWJGLException") && has("display"))
    {
        out.push(CrashHint {
            kind: CrashKind::XDisplayMissing,
            title: "Old Minecraft could not reach an X display".into(),
            advice: "Minecraft before 1.13 uses LWJGL2, which only works on X11. On a Wayland session it needs Xwayland. If you run the Flatpak, update it: older builds hid the X11 socket on Wayland sessions, and the fix is to grant X11 access. Outside the Flatpak, make sure Xwayland is running and DISPLAY is set.".into(),
        });
    }
    if has("NoClassDefFoundError: org/lwjgl/") || has("Could not initialize class org.lwjgl") {
        out.push(CrashHint {
            kind: CrashKind::LwjglBroken,
            title: "The graphics library (LWJGL) did not load".into(),
            advice: "A class the game needs from LWJGL is missing, which means the libraries are corrupt, incomplete, or mismatched with the Java in use. First check the instance's Java (1.16.5 and older want Java 8, 1.17 wants Java 16, 1.18-1.20.4 want Java 17, 1.20.5+ wants Java 21). If the Java is right, delete the org/lwjgl folders under the install's libraries directory and launch again so kokomc downloads them fresh.".into(),
        });
    }
    if has("java.lang.OutOfMemoryError")
        || has("There is insufficient memory for the Java Runtime Environment")
    {
        out.push(CrashHint {
            kind: CrashKind::OutOfMemory,
            title: "The game ran out of memory".into(),
            advice: "Raise the maximum memory for this instance, or remove heavy mods. Keep it below your free system RAM.".into(),
        });
    }
    if has("UnsupportedClassVersionError") || has("more recent version of the Java Runtime") {
        let advice = match class_version(log).and_then(java_for_class_version) {
            Some(j) => format!("Something in this instance needs Java {j} or newer. Pick a newer Java for the instance in its settings."),
            None => "Something in this instance needs a newer Java than the one selected. Pick a newer Java in the instance settings.".into(),
        };
        out.push(CrashHint {
            kind: CrashKind::WrongJava,
            title: "Wrong Java version".into(),
            advice,
        });
    }
    if has("Missing or unsupported mandatory dependencies")
        || has("Incompatible mods found")
        || has("Mod resolution failed")
        || has("requires any version of")
        || has("Could not find required mod")
        || has("Unmet dependency")
    {
        out.push(CrashHint {
            kind: CrashKind::MissingModDependency,
            title: "A mod is missing something it needs".into(),
            advice: "Read the mod loader's message above this line. Install the mod or library it names, or the right version of it, or remove the mod that asks for it.".into(),
        });
    }
    if has("Duplicate mod") || has("Found duplicate mods") || has("duplicate mod") {
        out.push(CrashHint {
            kind: CrashKind::DuplicateMod,
            title: "The same mod is installed twice".into(),
            advice: "Open the mods list, find the two copies and delete or disable the older one."
                .into(),
        });
    }
    if has("GLFW error 65542")
        || has("WGL: The driver does not appear to support OpenGL")
        || has("Pixel format not accelerated")
        || has("failed to create window")
    {
        out.push(CrashHint {
            kind: CrashKind::GraphicsDriver,
            title: "The graphics driver would not open a window".into(),
            advice: "Update your graphics driver. On a laptop with two GPUs, run the launcher on the faster one.".into(),
        });
    }
    if (has("shader") || has("Shader"))
        && (has("Failed to compile") || has("compile error") || has("Shader compilation failed"))
    {
        out.push(CrashHint {
            kind: CrashKind::ShaderFailure,
            title: "A shader pack failed to compile".into(),
            advice: "Turn off the shader pack, or switch to a pack that matches your Minecraft version and graphics card.".into(),
        });
    }
    if has("MixinApplyError")
        || has("Mixin apply failed")
        || has("InvalidMixinException")
        || has("Mixin transformation of")
        || has("Critical injection failure")
    {
        out.push(CrashHint {
            kind: CrashKind::MixinFailure,
            title: "A mod failed to patch the game".into(),
            advice: "Two mods may clash, or one was built for a different Minecraft or loader version. The mod named next to the Mixin error is the first one to update or remove.".into(),
        });
    }
    if has("is not compatible with Minecraft")
        || has("requires version") && has("of minecraft")
        || has("Mod requires minecraft")
        || has("Unsupported Minecraft version")
    {
        out.push(CrashHint {
            kind: CrashKind::WrongGameVersion,
            title: "A mod is built for another Minecraft version".into(),
            advice: "Get the build of that mod that matches this instance's Minecraft version, or remove it.".into(),
        });
    }
    if has("hs_err_pid") || has("A fatal error has been detected by the Java Runtime Environment") {
        out.push(CrashHint {
            kind: CrashKind::JvmCrash,
            title: "The Java runtime itself crashed".into(),
            advice: "Try another Java build from Settings, drop custom JVM flags, and update graphics drivers. The hs_err file in the game folder has the details.".into(),
        });
    }
    if (has("GLFW error") || has("Failed to initialize GLFW"))
        && (has("Wayland") || has("wayland") || has("WAYLAND"))
    {
        out.push(CrashHint {
            kind: CrashKind::WaylandWindow,
            title: "The window could not open on Wayland".into(),
            advice: "Run the game through XWayland: kokomc launch-options <instance> --force-x11 on. If that does not help, update your graphics driver.".into(),
        });
    }
    if has("UnsatisfiedLinkError")
        || has("Failed to locate library")
        || has("cannot open shared object file")
    {
        out.push(CrashHint {
            kind: CrashKind::MissingNativeLibrary,
            title: "A system library is missing".into(),
            advice: "The line with 'cannot open shared object file' or 'Failed to locate library' names it. Install that package with your system package manager, or switch the instance's Java to one that bundles it.".into(),
        });
    }
    if has("No space left on device") || has("There is not enough space on the disk") {
        out.push(CrashHint {
            kind: CrashKind::DiskFull,
            title: "The disk is full".into(),
            advice: "Free some space on the drive that holds the kokomc data folder (kokomc clean can remove unused libraries and old logs), then try again.".into(),
        });
    }
    if has("ZipException")
        || has("zip END header not found")
        || has("Not in GZIP format")
        || has("error in opening zip file")
    {
        out.push(CrashHint {
            kind: CrashKind::CorruptFile,
            title: "A game or mod file is damaged".into(),
            advice: "A jar or world file is incomplete. Remove the mod named in the error and add it again, or delete the instance's libraries so they download fresh.".into(),
        });
    }
    if has("AccessDeniedException") || has("Permission denied") {
        out.push(CrashHint {
            kind: CrashKind::PermissionDenied,
            title: "A file could not be opened".into(),
            advice: "The game was not allowed to read or write a file. Check that the instance folder belongs to your user and is not open in another program or locked by antivirus.".into(),
        });
    }
    if has("Address already in use") || has("BindException") {
        out.push(CrashHint {
            kind: CrashKind::PortInUse,
            title: "A network port is already in use".into(),
            advice: "Another copy of the game or a server is using the port. Close it, or pick a different port in server.properties.".into(),
        });
    }
    if has("OpenGL 3.2 is required")
        || has("requires OpenGL")
        || has("GL_VERSION") && has("is not supported")
        || has("Unsupported OpenGL")
    {
        out.push(CrashHint {
            kind: CrashKind::OldOpenGl,
            title: "Your graphics driver is too old for this version".into(),
            advice: "This Minecraft version needs OpenGL 3.2 or newer. Update the graphics driver. In a virtual machine, enable 3D acceleration.".into(),
        });
    }
    if has("requires version") && has("of fabricloader")
        || has("Fabric Loader") && has("is too old")
        || has("requires fabric-loader")
    {
        out.push(CrashHint {
            kind: CrashKind::LoaderTooOld,
            title: "The mod loader is too old for a mod".into(),
            advice: "Update the loader version in the instance settings, or use an older build of the mod.".into(),
        });
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_module_resolution_conflict() {
        // the exact line from a real Forge 1.20.1 crash report
        let log = "Exception in thread \"main\" java.lang.module.ResolutionException: Modules minecraft and _1._20._1 export package net.minecraft.data to module flerovium\n\tat java.base/java.lang.module.Resolver.resolveFail(Unknown Source)\n";
        let hints = analyze(log);
        let h = hints
            .iter()
            .find(|h| h.kind == CrashKind::ModuleConflict)
            .expect("module conflict hint");
        assert!(h.advice.contains("_1._20._1"), "{}", h.advice);
        assert!(h.advice.contains("net.minecraft.data"), "{}", h.advice);
        assert!(h.advice.contains("flerovium"), "{}", h.advice);
    }

    #[test]
    fn reads_lwjgl_noclassdef() {
        // from a real 1.16.5 fabric crash report (exit 255)
        let log = "Backend library: ~~ERROR~~ NoClassDefFoundError: org/lwjgl/glfw/GLFWErrorCallbackI\n#@!@# Game crashed! Crash report saved to: #@!@# /home/x/crash-reports/crash.txt\n";
        let hints = analyze(log);
        let h = hints
            .iter()
            .find(|h| h.kind == CrashKind::LwjglBroken)
            .expect("lwjgl hint");
        assert!(h.advice.contains("Java 8"), "{}", h.advice);
        assert!(h.advice.contains("org/lwjgl"), "{}", h.advice);
    }

    #[test]
    fn reads_x_display_failure() {
        // real 1.12.2 forge boot failure on a wayland session without x11 access
        let log = "[23:52:06] [main/ERROR] Unable to launch\norg.lwjgl.LWJGLException: Could not open X display connection\n\tat org.lwjgl.opengl.Display.create(Display.java:)\n";
        let hints = analyze(log);
        let h = hints
            .iter()
            .find(|h| h.kind == CrashKind::XDisplayMissing)
            .expect("x display hint");
        assert!(h.advice.contains("Xwayland"), "{}", h.advice);
        assert!(h.advice.contains("Flatpak"), "{}", h.advice);
    }

    fn kinds(log: &str) -> Vec<CrashKind> {
        analyze(log).into_iter().map(|h| h.kind).collect()
    }

    #[test]
    fn newer_kinds_each_fire_on_their_own_log() {
        let cases = [
            (
                "GLFW error 65544: Wayland: The platform does not provide the window position",
                CrashKind::WaylandWindow,
            ),
            (
                "java.lang.UnsatisfiedLinkError: libopenal.so: cannot open shared object file",
                CrashKind::MissingNativeLibrary,
            ),
            (
                "java.io.IOException: No space left on device",
                CrashKind::DiskFull,
            ),
            (
                "java.util.zip.ZipException: zip END header not found",
                CrashKind::CorruptFile,
            ),
            (
                "java.nio.file.AccessDeniedException: /x/options.txt",
                CrashKind::PermissionDenied,
            ),
            (
                "java.net.BindException: Address already in use",
                CrashKind::PortInUse,
            ),
            ("Unsupported OpenGL version", CrashKind::OldOpenGl),
            (
                "Mod 'x' requires version 0.15 or later of fabricloader",
                CrashKind::LoaderTooOld,
            ),
        ];
        for (log, want) in cases {
            assert!(kinds(log).contains(&want), "{log}");
        }
    }

    #[test]
    fn wayland_hint_names_the_fix_command() {
        let h = analyze("GLFW error 65544: Wayland: failed");
        let w = h
            .iter()
            .find(|h| h.kind == CrashKind::WaylandWindow)
            .unwrap();
        assert!(w.advice.contains("--force-x11 on"));
    }

    #[test]
    fn out_of_memory() {
        assert_eq!(
            kinds("Exception in thread \"main\" java.lang.OutOfMemoryError: Java heap space"),
            vec![CrashKind::OutOfMemory]
        );
    }

    #[test]
    fn wrong_java_names_the_needed_version() {
        let log = "java.lang.UnsupportedClassVersionError: X has been compiled by a more recent version of the Java Runtime (class file version 65.0), this version only recognizes up to 61.0";
        let h = analyze(log);
        assert_eq!(h[0].kind, CrashKind::WrongJava);
        assert!(h[0].advice.contains("Java 21"));
    }

    #[test]
    fn mixin_and_game_version() {
        assert_eq!(
            kinds("org.spongepowered.asm.mixin.transformer.throwables.MixinApplyError: Mixin [x.mixins.json:Y] FAILED"),
            vec![CrashKind::MixinFailure]
        );
        assert_eq!(
            kinds("Mod 'foo' is not compatible with Minecraft 1.20.4"),
            vec![CrashKind::WrongGameVersion]
        );
        assert!(kinds("all fine").is_empty());
    }

    #[test]
    fn mod_problems() {
        assert_eq!(
            kinds("Incompatible mods found!\n Mod 'x' requires any version of 'y'"),
            vec![CrashKind::MissingModDependency]
        );
        assert_eq!(
            kinds("Found duplicate mods:"),
            vec![CrashKind::DuplicateMod]
        );
    }

    #[test]
    fn graphics_and_jvm() {
        assert_eq!(
            kinds("GLFW error 65542: WGL: The driver does not appear to support OpenGL"),
            vec![CrashKind::GraphicsDriver]
        );
        assert!(kinds("# A fatal error has been detected by the Java Runtime Environment:\n# hs_err_pid123.log").contains(&CrashKind::JvmCrash));
    }

    #[test]
    fn clean_log_has_no_hints() {
        assert!(analyze("[main/INFO]: Setting user: Steve").is_empty());
    }
}
