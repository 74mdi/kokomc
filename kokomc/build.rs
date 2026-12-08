fn main() {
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
