fn main() {
    // A build from main is not a release and must not print the last release's number: a frame
    // from main would then pass for a frame from the tagged build. At a tag the version is the one
    // in Cargo.toml; anywhere else it carries -dev and the short commit.
    let base = std::env::var("CARGO_PKG_VERSION").unwrap_or_default();
    // A tag push in CI is checked out shallow, so the tag object may not be there for git describe;
    // the runner says plainly that this ref is a tag, and that is enough.
    let from_tag_ref = std::env::var("GITHUB_REF_TYPE")
        .map(|v| v == "tag")
        .unwrap_or(false);
    let at_tag = from_tag_ref
        || std::process::Command::new("git")
            .args(["describe", "--tags", "--exact-match", "HEAD"])
            .output()
            .map(|o| o.status.success())
            .unwrap_or(false);
    let version = if at_tag {
        base.clone()
    } else {
        let sha = std::process::Command::new("git")
            .args(["rev-parse", "--short=7", "HEAD"])
            .output()
            .ok()
            .filter(|o| o.status.success())
            .map(|o| String::from_utf8_lossy(&o.stdout).trim().to_string())
            .unwrap_or_default();
        if sha.is_empty() {
            base.clone()
        } else {
            format!("{base}-dev+{sha}")
        }
    };
    println!("cargo:rustc-env=KOKOMC_VERSION={version}");
    println!("cargo:rerun-if-changed=../.git/HEAD");
    println!("cargo:rerun-if-env-changed=GITHUB_REF_TYPE");

    // Debug builds (and so `cargo test`) carry element debug info for the headless GUI tests.
    // Release builds do not, to keep the binary small.
    #[cfg(windows)]
    {
        let mut res = winresource::WindowsResource::new();
        res.set_icon("../assets/icon.ico");
        if let Err(e) = res.compile() {
            eprintln!("icon resource failed: {e}");
            std::process::exit(1);
        }
    }
    let debug = std::env::var("PROFILE")
        .map(|p| p == "debug")
        .unwrap_or(false);
    let cfg = slint_build::CompilerConfiguration::new().with_debug_info(debug);
    if let Err(e) = slint_build::compile_with_config("ui/main.slint", cfg) {
        eprintln!("slint build failed: {e}");
        std::process::exit(1);
    }
}
