# Licensing decision: Slint

Status: DECIDED BY THE AGENT, NOT BY THE OWNER. The owner's brief did not reach the agent in full (the part of the Slint override on licensing was cut off). This is the default taken so work could continue. It is the owner's call and is easy to change.

## Facts (Slint docs, `slint-ui/ai-plugins` licensing.md, read 2026-12-04)
Slint can be used under any one of:
- GNU GPLv3. For open-source apps on any platform. The app as distributed, combined with Slint, is then under the GPL.
- Royalty-free License 2.0. Free for closed-source desktop, mobile and web apps. Requires showing that Slint is used (the `AboutSlint` widget in the app). Does not cover embedded systems.
- Commercial license. Paid.
Under any of them the app's own source files can stay under a permissive license such as MIT.

## Decision
- kokomc's own source stays MIT (LICENSE).
- Slint is used under the Royalty-free License 2.0 for the binaries kokomc releases (desktop only: Linux, Windows, macOS). The About screen shows `AboutSlint`.
- Anyone who forks kokomc picks their own Slint license (for example GPLv3).

## Why
- Keeps the released binary and the MIT source consistent with the brief's "MIT" and with the old repo.
- Desktop is the only target, so the embedded exclusion does not matter.
- The attribution cost is one widget in About, which the brief already asks for.

## Open points for the owner
- Confirm Royalty-free 2.0 or choose GPLv3 (then the released binary becomes GPLv3 and LICENSE/README must say so).
- The Royalty-free text says "closed-source". kokomc is open source. Slint's own FAQ says a permissive app may use any of the three options at its choice. If the owner wants a legal check, ask Slint or a lawyer. This file is not legal advice.
- Pinned version: slint 1.19.1 (latest stable on crates.io at 2026-12-04, published 2026-11-24).
