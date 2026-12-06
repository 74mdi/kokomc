# kokomc 0.0.8 (pre-release)

Eighth public build of kokomc, the Slint rewrite of Koko Launcher.
Koko Launcher by 7amdi (https://7amdi.is-a.dev), inspired by Prism Launcher.
The GUI is built with Slint under the Slint Royalty-free License 2.0 (see docs/LICENSING.md; the licence choice is still an open owner decision).

## Fixed since 0.0.7

- Toggles had no visible keyboard focus, so you could not see which one Tab had reached. The focused toggle now has a light border. Checked live on two toggles.

## New since 0.0.7

- Instance overview: "sync options" copies fov, gui scale, render distance, resource packs and keybinds from another instance, keeping options.txt.bak. Clicked live with two test instances.

## Not tested

Windows and macOS builds and the Windows installer are built by CI only; nobody has run them. Microsoft sign-in, CurseForge and Bedrock with a real APK are untested. `kokomc update --apply` has not been run and there is no rollback. Technic and ATLauncher imports are not built. The keyboard-only walk covers settings and the shortcuts only. See qa/REPORT.md.
