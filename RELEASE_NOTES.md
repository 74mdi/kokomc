# kokomc 0.0.17 (pre-release)

Seventeenth public build of kokomc, the Slint rewrite of Koko Launcher.
The GUI is built with Slint under the Slint Royalty-free License 2.0 (see docs/LICENSING.md; the licence choice is still an open owner decision).

## Fixed since 0.0.16

- The Linux build did not start on most Linux systems. Every release from 0.0.1 to 0.0.16 was built on the newest CI image and needed glibc 2.43 (it died with "GLIBC_2.43 not found"; even Ubuntu 24.04 has 2.39). Linux builds, the deb, the rpm and the AppImage now come from Ubuntu 22.04 and need glibc 2.35 or older. CI fails the build if a Linux binary asks for anything newer. Confirmed by running the 0.0.15 download on a glibc 2.35 machine (it failed) and by reading the symbol versions of releases 0.0.1, 0.0.8, 0.0.14 and 0.0.16. The new build is checked by CI; it has not been run on other distros.
- This also means the self-update in 0.0.16 could not be tried on a real release yet, since no earlier Linux download runs. 0.0.17 is the first build that can.
