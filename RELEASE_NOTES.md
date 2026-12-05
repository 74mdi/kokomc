# kokomc 0.0.2 (pre-release)

Second public build of kokomc, the Slint rewrite of Koko Launcher.
Koko Launcher by 7amdi (https://7amdi.is-a.dev), inspired by Prism Launcher.

## What's new since 0.0.1

- Windows: no more console window. The release exe is a GUI-subsystem
  program and every child process it starts (the game, java probes,
  helpers) is created without a console. Running it from a terminal with
  arguments still prints there.
- Custom title bar with minimize, maximize and close. The OS title bar is
  gone; drag the top bar to move the window.
- Themed Windows installer (kokomc icon, welcome screen).
- Mod and modpack icons: list rows show each mod's own icon (from the
  installed jar or from Modrinth), cached on disk. WebP icons decode with
  the image support already in the app (+0.05 MB).
- The mod browser filters by the instance's loader and Minecraft version,
  and the modpacks tab shows modpacks again (it searched mods before).
- First-run wizard: name, version, create or skip, and the skip sticks.

## Fixed since 0.0.1

- Clicking "create" killed the whole app (a second async runtime on the
  GUI thread plus panic=abort in release). Creating an instance now works.
- A crashed game was reported as "finished". Non-zero exits and signal
  kills (for example the OOM killer) now open the crash dialog and mark
  the activity row "crashed". Stopping the game yourself still counts as
  finished.
- Crash dialog text ran past the dialog edge.
- The instance count in the header stayed "0 total" after creating,
  duplicating or installing a pack.
- The logs tab showed nothing even with logs on disk.
- Browser status text could overlap the download button at narrow widths.

## Tested

Only the Linux x86_64 build ran on a real machine. On it: the full GUI was
clicked through screen by screen (every page, the wizard, creating an
instance, playing real Minecraft 1.21.1 to the title screen, the crash
dialog after a hard kill), 103/103 vanilla versions launched, 26/26 loader
installs, 27/27 mods, 5/5 modpacks, 250+ unit tests, clippy clean.
The new Windows no-console code compiles for x86_64-pc-windows-msvc.

## NOT tested

The Windows and macOS builds come straight from CI; nobody has run them.
The Windows no-console behavior is compile-checked only. The Windows
installer was built in CI and not run. Also untested: Microsoft sign-in,
CurseForge, a real GPU, Bedrock with a real APK, self-update, the
minimize/maximize buttons under a real window manager.
