# kokomc 0.0.1 (pre-release)

First public build of kokomc, the Slint rewrite of Koko Launcher.
Koko Launcher by 7amdi (https://7amdi.is-a.dev), inspired by Prism Launcher.

## Artifacts in this release

- `kokomc-linux-x86_64` — bare Linux binary
- `kokomc_0.0.1_amd64.deb` — Debian/Ubuntu package
- `kokomc-0.0.1-1.x86_64.rpm` — Fedora/openSUSE package
- `kokomc-0.0.1-x86_64.AppImage` — portable Linux AppImage
- `kokomc-0.0.1.flatpak` — Flatpak bundle (app id `dev.is_a._7amdi.kokomc`)
- `kokomc-windows-x86_64.zip` — Windows build
- `kokomc-macos-arm64.tar.gz` — macOS Apple Silicon build
- `SHA256SUMS-*.txt` — per-platform checksums

## Tested

Only the Linux x86_64 build ran on a real machine. On it: 103/103 vanilla
versions launched to the main menu, 26/26 loader installs, 27/27 mods,
5/5 modpacks, 247 unit tests + 7 edge tests + a headless GUI test pass,
83/83 CLI commands audited. Full evidence: `qa/REPORT.md` in the repo.

## NOT tested

The Windows and macOS builds come straight from CI; nobody has run them.
The deb, rpm, AppImage and Flatpak packages were built in CI and not
installed or run. Also untested: Microsoft sign-in, CurseForge, a real GPU,
Bedrock with a real APK, self-update. The honest list is `qa/REPORT.md`.

## Install notes

- deb: `sudo dpkg -i kokomc_0.0.1_amd64.deb`
- rpm: `sudo rpm -i kokomc-0.0.1-1.x86_64.rpm`
- AppImage: `chmod +x` and run
- Flatpak: `flatpak install --user kokomc-0.0.1.flatpak`
