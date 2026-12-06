# Licensing: Slint

Status: OPEN OWNER DECISION. The agent that built kokomc picked the default below so work could continue. The owner has not confirmed it.

## Source
The Slint Royalty-free Desktop, Mobile, and Web Applications License, Version 2.0, read 2026-12-06:
https://www.slint.dev/agreements/slint-royalty-free-license.pdf

What sections 1 to 3 say:
- Section 1 (grant): a world-wide, royalty-free, non-exclusive licence to use, reproduce, modify and distribute Slint as part of a Desktop, Mobile or Web Application. A Desktop Application runs locally on a general-purpose computer. kokomc is one.
- Section 2 (attribution): distribute Slint inside an Application provided you either (a) show the `AboutSlint` widget in an About screen or dialog reachable from the top-level menu, or (b) show the Slint attribution badge on a public web page, preferably where the binaries are downloaded.
- Section 3 (limits): no distributing Slint alone, outside an Application (use GPLv3 for that). No use in Embedded Systems. No distributing an Application that exposes Slint's APIs. Licence notices in the Slint source must stay.

This file does not rely on any Slint FAQ. The wording of the licence is the only source cited. The licence text does not say whether an open-source application may use it. That is a question for the owner, or for Slint, if it matters.

## Default taken
- kokomc's own source is MIT (LICENSE).
- The released binaries use Slint under the Royalty-free License 2.0. Desktop only (Linux, Windows, macOS), so the Embedded exclusion does not apply.
- Section 2(a) is met by the `AboutSlint` widget on the About screen (nav item "about"). The README also states the licence and attribution.
- kokomc does not expose Slint's APIs.

## Open points for the owner
- Confirm Royalty-free 2.0, or choose another Slint option such as GPLv3. GPLv3 would make the released binary GPLv3.
- If a legal check is wanted, ask Slint whether an MIT application may take the Royalty-free option.
