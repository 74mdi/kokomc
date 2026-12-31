# PROGRESS

Before-and-after numbers for the window, page by page. A number here is a measurement, not an
impression: each one was taken twice by two independent means that agreed, and the means are named
next to it. The point is that the next person changing a shared row or column has a "before" to check
against instead of re-deriving what "aligned" meant on the day.

## Form geometry, before the page-wrapper change (2026-12-28, tree 0.1.103)

Window 980x630 at 0,0, screenshots 1280x800, content area starts at x=190, body content right edge 944
on every page but settings. Means: a scanline colour change along the button's middle, and the bounding
box of the differing pixels in the row band, cross-checked against a 4x nearest-neighbour zoom of the
same edge.

| page | row / action | right edge | column edge | note |
| --- | --- | --- | --- | --- |
| settings | memory, downloads, curseforge, microsoft `save` | 972 | 944 | 28 px past the body, against the scrollbar at 973-978 |
| server | `open`, `newest` | 617 | 617 | the form column ends where the notes panel starts |
| java | `install` | 943 | 944 | |
| instances | `save`, `sync options` | 943 | 944 | |

The settings page's page block is a bare Rectangle where every other page uses the shared page wrapper,
so its body comes out about 28 px wider. Its rows also pin their buttons only where the row carries a
trailing stretch spacer: at field-col 180 every row was wider than the column and all four saves were
pushed to the same overflowing edge, which read as aligned. At field-col 152 the four rows showed their
real state - 972, 952, 944, 943 - so the alignment was an overflow that happened to be uniform, revealed
by a narrower field rather than created by it.

943 is not automatically the target for settings. The other three pages end at 943 because their column
ends there; settings' column has to be measured from its own layout once the wrapper is shared, then
compared.

## Answered: a capacity-cancelled job still colours the run (asked in 0.1.106, answered in 0.1.108)

0.1.106 removes the last place that read build-macos's job conclusion - the retry job now asks the
release page whether the pair is there, and the run summary reads the same asset list - and sets
`continue-on-error: true` on build-macos.

That flag is a hypothesis under test, not a settled decision. A capacity cancellation cannot be
triggered on demand, only observed, so there is no fixture and no probe for it: the next real miss is
the experiment.

**The answer, 2026-12-29:** the flag does not work for this case. 0.1.107's run had build-macos
cancelled with continue-on-error set, macos-retry and run-summary both green, and the run still
concluded failure. The flag was removed in 0.1.108 and the trigger change stays. So a missed macOS
runner costs a red run, and the run summary line is what a reader goes by: it names the cancelled job
and the absent asset, and the release page says the build is pending with no date.

Evidence of the behaviour so far, each one a cancelled job with everything else green: 0.1.102's
samples 2 and 3, and 0.1.104's tag run, all concluded failure at the run level.

## How this repo proves a release-path change without touching a published page

A change to anything that reads or writes a release page cannot be proved by a fixture alone and must
not be proved by editing a page people are using. The standing procedure, about a minute:

1. Create a **draft** release with a body that carries the state you want to start from, and attach a
   small file named like the asset the code looks for (for the macOS sentence, a file named
   `kokomc-<version>-macos-arm64.tar.gz`).
2. Run the script against that tag for real - not `--dry-run`. Dry-run proves the branch is reachable;
   running it proves the branch works.
3. Read the body back and check the sentence it now carries.
4. Delete the draft, then confirm no tag ref was created and the release list is back to the real
   releases.

Done that way on 2026-12-28 for `scripts/release-macos-line.sh`: a draft carrying the pending
sentence and a macOS-shaped asset was rewritten to the joined sentence, the draft was deleted, and the
release list came back clean.

## The port line's scroll, and the one case it is not proven against (2026-12-29)

0.1.121 moves the server page to the port line when a pick, a press or an edit of the name brings that
line up, and leaves the page alone on every refresh. The scroll goes just far enough to show the line
whole, so the buttons stay in view above it.

The job-finish refresh is proven only on a page that had already shrunk back to fitting the window. In
that frame a geyser job ran to the end and the page did not move, but with nothing left to scroll a
yank would have been zero, so the frame is not proof against a page that overflows at the instant the
job finishes. No job on that page can produce that state: set up turns the hint into a ready server,
geyser replaces the hint with its own status, and start leaves the line where it is, so every job
changes the content that makes the page overflow. The same refresh path is exercised on an
overflowing page by the arrival frame, where the reveal is suppressed and the page does not jump to
the line.

Keep this note with the release until a page state whose height does not depend on the job exists.

## The dev tree and the disk reserve

The gate refused twice on 2026-12-30 with 2566 MB and 3009 MB free against a 3072 MB reserve, both
times because of the build tree rather than the code. The reserve is not the thing to shrink: it is
sized so a build cannot die halfway through linking and take its artifacts with it. The cause was
that only the gate built with debug information off - pre-push-check.sh exports
CARGO_PROFILE_DEV_DEBUG=0 - while manual `cargo build` and `cargo test` runs kept it on and wrote test
binaries of 125 to 215 MB each. `.cargo/config.toml` now carries `[profile.dev] debug = 0`, so every
run matches the gate. Measured after the change: the debug tree for this workspace is about 4.6 GB
with the release build inside it, against roughly 3 GB of free space on the root volume, which is
enough for one tree and not for two profiles at once.

## Offline mode and the network paths (2026-12-31, tree 0.1.146)

The settings page offers "offline mode (no network at all)". On 0.1.146 that promise is kept in one
place and broken in six. Found by pointing the released binary's updater at a dead address
(`KOKOMC_UPDATE_API=http://127.0.0.1:9/none`) with offline mode switched on: pressing `check now`
reported `update check failed: 127.0.0.1:9: error sen...`, so the request left the machine even
though the page said no network at all. With a live feed and the same toggle it answered
`up to date`, which is a result it had been told not to fetch.

Every path in the window that can reach the network, as the code stands:

| path | where | gate today | purpose |
| --- | --- | --- | --- |
| version manifest for the version boxes | `build()`, gui.rs:5298 | `fetch_version_manifest && !offline_mode` | VersionManifest |
| update check, `check now` | `on_check_update_now` -> `check_text`, gui.rs:9242 | none | UpdateCheck |
| self-update install, `install` on the sheet | `on_apply_update` -> `apply_text`, gui.rs:9141 | none | UpdateCheck |
| Microsoft sign-in, device code | `on_login_microsoft`, gui.rs:8911 | none | account sign-in |
| technic pack list | `on_technic_list`, gui.rs:7465 | none | ModApis |
| mod project icons | `cache_project_icons`, gui.rs:4491 | none | ModApis |
| instance creation downloads | `create_instance`, gui.rs:4933 | none | VersionManifest |
| mods update and apply | `on_mods_update` 7361, `on_mods_apply` 7415 | not yet read | ModApis |

`Settings::allows_network(NetPurpose)` already exists and returns false for every purpose while
offline mode is on. Its only caller in the whole tree is `modscmd.rs`, the command line's mod
commands; the window calls it nowhere.

The fix is one helper in the window that loads the settings for the action it is about to take and
refuses with a sentence that names offline mode, routed through every row above that can be. The two
that cannot be silently refused are the sign-in, which has to say that offline mode is on rather than
fail with a Microsoft error, and the self-update install, which can be on screen from a check made
before the toggle was flipped.
