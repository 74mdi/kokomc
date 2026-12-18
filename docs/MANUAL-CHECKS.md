# The checks that need a person

Everything else in `docs/AUDIT.md` has been run on this machine or is covered by tests. These
twelve rows cannot be settled from here: each one needs a real account, a real service or a
real operating system. One line each: what to do, and what you should see if it works. If a
line says **needs Windows**, it cannot be checked on Linux at all, and it stays marked never
tested until someone runs it there.

## Needs a real Microsoft account

1. **Microsoft sign-in (#11).** Run `kokomc login`. It prints a code and a link; open the link,
   enter the code, approve. You should see "signed in as <name>" and `kokomc account list` should
   show the account as Microsoft, not offline. Quit and start the launcher again: it should
   still be signed in, which is the token in the OS keyring working.

2. **Skin and cape (#12, untested end to end).** With that account signed in, open the account
   page. You should see your own skin rendered, and switching a cape should change it on the
   next game launch.

## Needs a paid or registered API key

3. **CurseForge search and add (#20).** Get a CurseForge API key, put it in Settings, then
   search for a mod by name and add it to an instance. You should see results with download
   counts, and the jar in the instance's mods folder afterwards. Without a key the app should
   say a key is needed rather than failing silently, which is the part already covered by tests.

## Needs a real Bedrock APK

4. **Bedrock import and launch on Linux (#35).** Run `kokomc bedrock-import <path to apk>`,
   then `kokomc bedrock-games`, then `kokomc bedrock-use <build>`, then launch the instance.
   You should see the build listed with its version, the instance start, and the Bedrock main
   menu appear. This is the biggest untested area in the app: fifteen tests, none of them
   against a real APK.

## Needs Windows

5. **Official Bedrock locate and start (#38).** On Windows, `kokomc bedrock-official`. It should
   find the installed Minecraft for Windows, print its worlds and packs folders, and start it.
   **Needs Windows.** Cannot be checked here at all.

## Needs a real network service

6. **Self-update (#43).** RUN on Linux against the real feed on 2026-12-18: an installed 0.1.18
   ran `kokomc update --apply`, fetched 0.1.20, checked its SHA-256, replaced the binary and kept
   the old one as kokomc.koko-old; `kokomc --version` then printed 0.1.20, and `kokomc update
   --rollback` put 0.1.18 back. Still unrun: the failure path against a release with a wrong
   checksum, self-update on Windows and macOS, and applying an update from the Settings page.

7. **Log share to mclo.gs (#50).** Run `kokomc logs-share` on an instance with a log. It shows
   the redacted text first and only uploads with `--yes`. You should get a link that opens and
   shows the log, with your home path and account name replaced.

8. **Discord rich presence (#53).** Turn it on in Settings with a running Discord client. The
   launcher should appear in your Discord profile as playing Koko, and switch to the instance
   name while a game runs.

## Needs a person at the keyboard

9. **Keyboard navigation (#57).** Tab through the main window, use the arrow keys in lists,
   press Escape to close a sheet, Ctrl+K for the palette, Ctrl+N for a new instance,
   Ctrl+1..8 for the pages. Nothing should trap focus or need the mouse.

10. **JVM presets (#40).** Run `kokomc jvm-preset list`, apply one to an instance, then launch
    it and open the log. The flags should be in the command line, and the app should warn when
    a preset is a bad idea for that Java version.

11. **Network activity log (#49).** Run `kokomc activity` after using the launcher for a while.
    Every URL the launcher contacted should be there, newest last, with nothing missing for the
    actions you took.

## Needs a real GPU

12. **A modpack with a renderer on Minecraft 26.3.** On a machine with a real graphics
    card, create an instance of Fabulously Optimized (or Vanilla Perfected) for Minecraft 26.3
    and launch it. You should see the game reach its main menu. If it instead prints "No
    supported graphics backend" and closes, that sentence is the game's own, not something
    kokomc prints, and the cause is the pack's renderer mod asking for a newer OpenGL than the
    driver reports. Open the instance log and note the OpenGL version line next to it: that
    pair settles whether the pack needs a newer driver or the pack is broken on that build.
    Under Xvfb on this machine the box only has a software rasterizer (Mesa 25.0.7 llvmpipe),
    and plain vanilla 26.3 starts there while both packs fail, so this row is the only way to
    tell the two apart.

## What "done" looks like

A row moves out of this file when someone runs it and says what they saw. If it fails, the
failure is worth more than the pass: write down what happened, and it becomes a fix rather
than an unknown.
