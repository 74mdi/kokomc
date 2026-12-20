# UI batch 1 (after 0.0.14)

Every item is a real change. "Seen" means the pixels were looked at in a GitHub Actions Xvfb screenshot
(scripts/ci-shots.sh, workflow shots.yml). "Compiled" means the code built in CI but the result was not
looked at. Nothing here ran on Windows or macOS.

1. Esc closes the new-instance sheet while a text field has focus (it did nothing before). Seen.
2. Ctrl+K opens the palette while a text field has focus. Seen.
3. Ctrl+N opens the new-instance sheet while a text field has focus. Compiled (same code path as 2).
4. After Esc closes a sheet or palette, window shortcuts work again (focus was lost). Seen.
5. Instance detail: the notes field has its own row instead of sharing one with three buttons. Seen.
6. Instance detail: duplicate, pin mods and check pins sit on their own row. Seen.
7. Mods tab: get mods, check updates and import zip come first, loadouts below. Seen.
8. Mods tab: get mods is the first button in the row. Seen.
9. New-instance sheet: liteloader loader tab (the CLI had it, the sheet did not). Seen.
10. Empty state for mods says what to press. Seen.
11. Empty state for worlds says when worlds appear. Compiled.
12. Empty state for screenshots names the key. Compiled.
13. Empty state for the activity page says what shows up. Seen.
14. Empty state for the log says when it appears. Compiled.
15 to 32. Error toasts now say what failed instead of a bare OS error. Eighteen sites in gui.rs: duplicate, pin mods,
    lockfile check, save loadout, apply loadout, sync options, add profile, switch account, start into world (2),
    back up world, delete world, toggle mod, check updates, import (2), start the game, remove account. Compiled, not triggered.
33. Ctrl+1 to Ctrl+8 follow the left rail order (before, Ctrl+3 to 5 jumped to the wrong pages and bedrock, activity and server had none). Seen (Ctrl+4 and Ctrl+7).
34. Ctrl+1..8 also work while a text field has focus. Compiled.
35. Footer hint lists the real shortcuts and fits the window (it clipped, and said 1..5). Seen.
36. Instances: cards are 58 px instead of 84, one info line, play button centered. Seen.
37. Instances: the header subtitle no longer clips. Seen.
38. Instances: the active account moved to the footer. Seen.
39. Java page hint fits on one line. Seen.
40. Server page: a caption names the three top fields. Seen.
41. Settings: shared label column so the preset tabs line up. Seen.
42. Settings: save buttons are 72 px instead of stretching. Seen.
43. About: the Slint badge's version text was dark on dark, now readable. Seen.
44. CI: scripts/ci-shots.sh and the shots workflow give a pixel tour of every page and sheet for later batches.
45. FEATURES.md: the LiteLoader row updated.

Honest count: 45, not 200. The app is small, the code is already clean, and a pixel tour only finds what is visible.
Items 1 to 9 and 33 are the ones a user would feel.

## Icon fix (branch ui-titlebar)

- Windows: kokomc.exe had no embedded icon, so the desktop shortcut and Explorer showed the generic one. build.rs now embeds assets/icon.ico (256/64/48/32/16) with winresource (Windows builds only). Compile-only until checked on Windows.
- Linux: the window now sets its app id to "kokomc" (FLATPAK_ID under Flatpak) and kokomc.desktop has StartupWMClass=kokomc, so the taskbar matches the desktop entry. Untested on a real desktop.

## Batch 2 (branch ui-titlebar)

46. Clicking a tab with the mouse no longer leaves the keyboard focus frame on it (Tab and Space still work). Compiled only.
47. Esc on the new-instance sheet clears name, version and loader, so the next Ctrl+N starts blank. Compiled only.
48. CI tour: instance tab clicks now hit the right tabs (old coordinates landed on worlds twice, so logs and shots were never captured). Tour only.
Tour only: the get-mods sheet and a Modrinth search are now captured, and idle RSS is written to rss.txt in the CI artifact (the CI runner is a different machine than the 4-core box in qa/REPORT.md, so the number is a trend, not the budget check).
49. Esc now closes the get-mods sheet (it did nothing, seen in CI pixels: Esc from the search field left the sheet open; every release had this).
50. "1 results" now reads "1 result".
Tour only: seeded demo worlds, mods and a log so the worlds, mods and logs tabs are captured with data, and the empty-name save/apply loadout toasts are triggered for real.
51. Worlds and mods rows: the icon is vertically centred on the row (it sat at the top, seen in CI pixels with seeded data).
52. World and mod sizes show KB under 1 MB ("40 KB" instead of "0 MB"; unit-tested).

## Batch 3 (functional, branch ui-batch2)

53. Instance folder names avoid Windows device names (con, prn, aux, nul, com1..9, lpt1..9): "CON" becomes "con-instance". Unit-tested (run locally, passes).
54. Instance folder names are capped at 48 characters so paths stay short on Windows. Unit-tested.
55. Saving instance details with an empty name now says "an instance needs a name" instead of saving a blank name. Compiled only.
56. Saving instance details with a java path that is not a file now says so instead of failing at launch. Compiled only.
Audit notes: zip extraction in mrpack, modpack, worlds, bedrock packs and bedrock worlds already rejects absolute and "..", paths (unit tests exist); offline player names, world folder names and Modrinth query encoding are already validated. Those are not counted.
57. Activity history rows show how long a launch ran ("ran 3 min 12 s", or "after 45 s, see logs tab" on a crash). Unit-tested in CI only (fmt_duration), row not seen in pixels (no game launch in the tour).
Note: the activity page already has stop game (cancels a download or a run), pause/resume on Unix, retry last launch and a session history. The old "tasks panel" gap in FEATURES.md is therefore mostly closed; what is still missing is one cancel per download in parallel, which kokomc does not run.

## Round 16 (in 0.0.15)

58. New K logo (logo.slint, icon-256.png, icon.ico). Seen.
59. Activity page shows total play time over all instances. Unit-tested, seen.
60. Backups of an instance and of settings, CLI and buttons. Unit-tested; buttons not clicked.
61. Settings page scrolls, so the new rows fit the small window. Seen.
62. Author credit moved to the bottom of Settings only. Seen.

## Round 17 (in 0.1.36)

63. The activity page says how long a download has left ("about 4 min left"). It is a sentence in the page's header line, not a column in a row, and that placement is the decision: a sentence in the header cannot take width from a name, a count or a button, so the row stays exactly as 0.1.35 left it at 760 - name at ten characters, counts whole, both buttons on it - and no responsive rule is needed. The words "last launch:" came off the front of that line for the same reason: with them, "Alpha Long Instance Name, running since 22:54 - about 4 min left" wrapped to two lines at 760 and every row moved down while a download ran; without them it fits on one line with the longest name in the test data. Silence is part of the feature: nothing until 8 s and 2 MB have gone by, the rate is the last 3 s rather than the average since the start, a halved or doubled rate keeps the last honest words, and minutes are floored so 3:40 reads "about 3 min". The parser reads the number before the unit because the real line is "882.7 MB of 917.7 MB": the first version read the token before "of" and stayed silent in the window while its test, written against a tidier string, passed.

## Round 18 (in 0.1.37)

64. The server page no longer mutes geyser while the server runs. geyser only writes plugins/, which the server reads when it starts, so pressing it mid-session is safe; the line under the buttons says "geyser can be added now; it applies on the next start" and set up still waits for stop, because it replaces the jar underneath the running server. Checked live on Linux: 1.21.1 Paper running, geyser pressed, both jars written to plugins/ with the server up and loading neither, then after stop and start Paper loaded Geyser-Spigot 2.12.2-SNAPSHOT and floodgate 2.2.5-SNAPSHOT. Windows and macOS await a real machine.
65. A one-off job on the server page no longer reports the server as stopped. The spawner treated every child it started as the server, so a finished geyser download flipped the page back to start while the server was still up, hiding stop and letting the next press collide on port 25565. Only the child that is the server clears the running state now. Found in the window, on the frame taken right after pressing geyser. The geyser notes also say now that a jar already in plugins/ which matches the published SHA-256 is left alone, so its date may not move: the run that proved the fix re-verified the two jars from the night before rather than rewriting them.

## Round 19 (in 0.1.38)

66. An install is a row on the activity page with a cancel, for pack installs and mod downloads alike. Both use the same record: the row names what is being fetched from the first moment (a blank middle cell read as a rendering hole until the importer printed its first line), and cancel runs the same stop-then-decide path. Ownership is the importer's own name for the path it is building, never a before/after difference; without that name nothing is removed and the line says what it left - "nothing was left behind" when the instances directory gained nothing, "something may be unfinished. Check the instance list before you play" when it did. Found while shooting the frames: a cancel in the first seconds claimed "the instance is unfinished. Delete it if you do not want it" over an empty instances directory.

## Round 20 (in 0.1.39)

67. Check pins on an instance with nothing pinned said "lockfile check failed: no lockfile yet, press pin mods first", which is an ordinary state reported as a failure. It now says "nothing is pinned yet; press pin mods to pin this instance's files"; a check that really fails keeps the failure wording, and the gui_suite test that asserted the old sentence asserts the new one. Found by pressing the button on an instance that had never been pinned.
68. The version field, apply version and the five loader tabs sat at the bottom of the instance body, and the message row takes its height off that body, so a message up on a 980x640 window cut the field through the glyphs and hid the tabs, with the action row right under the cut. The block now comes first in the body, above the facts grid, so the fold lands on a fact row. Seen at 980x640 and 760x640 with a message up. The toast keeps its own row: reserving an empty strip when there is no message would be dead space.
69. The About page cut its own attribution. A long version string widened the left column past its share, pushed the this-install panel past the right edge, cut its values mid-glyph with no ellipsis, and took the Slint logo, its version and the slint.dev link with it. The left column now takes exactly what the panel leaves, the title elides before it collides, the panel tail-elides its version so "0.1.38-dev+..." is readable at 760, paths keep their middle elided, and the logo drops to 64px below 820 wide. The whole attribution, the sentence included, is in shot at 760 and 980. The attribution is a licence surface, not a cosmetic one: if something has to give at 760 it is the logo's size, never the sentence or the link.
70. Read in the window and correct: the settings page at 980 keeps every control in reach with the fold falling between backup rows, and the server page with nothing set up shows set up, geyser and start without scrolling. Duplicate, back up instance and back up settings were driven and they read correctly. Two things carried to the next round: pressing save on a settings field that was not changed gives no feedback at all, so it is worth deciding whether an unchanged save should say so; and the fold check with a message up on the settings and server pages is still owed, because the toast clears on navigation and neither page's own message was reached in this pass. Delete through the two-press, rename, restore, a real version and loader switch and the import sheets were also not reached.

## Round 21 (in 0.1.40)

71. A settings save said nothing at all. Change a preset or a number, press save, and the page did not move, so the only way to know it took was to leave the page and come back; pressing save on a field that was not changed was indistinguishable from a dead button. Both setting handlers compare the value before and after the write and say "saved" or "nothing changed" on the message row. Seen in the window: an untouched jvm preset said "nothing changed", switching it to performance said "saved", and settings.toml carried jvm_preset = "performance".
72. A filtered instances list still said "4 instances" over the one row that matched, which reads like a miscount. It says "1 of 4 instances" while the filter hides something and stays the plain total when it hides nothing, and the label is set after a delete as well as a filter edit. Renaming with a filter on also dropped the filter, so every instance came back while the box still held the query and the row just renamed out of the match stayed on screen; the filter on screen is re-applied now. Seen: "2 of 4 instances" with the filter "fab" on, then "1 of 4 instances" after renaming one of the two rows out of the match. Only the instances list has a local filter in this app; the mods, worlds and accounts lists have no filter box, and the old launcher never had one, so a mods filter is not a port that went missing.
73. Read in the window and correct: delete through the two-press takes the worlds with it (the instance held one, the grid said "worlds 1", the button armed to "sure? worlds too", and the folder was gone after the second press); rename is title-only and a second rename still finds its folder; a real version switch 1.21.1 to 1.21.4 through "sure? mods" writes mc_version to instance.cfg; the palette opens on Ctrl+K; the new instance sheet opens and closes clean. Found and not fixed: the version field suggestion list stays open when you click elsewhere on the page, and only Esc or picking a row closes it, so it keeps covering the facts grid until then.

## Round 22 (in 0.1.41)

74. The version field's suggestion list stayed open when you clicked elsewhere on the sheet: Esc or picking a row closed it and nothing else did, so the loader tabs and the buttons under the list could not be reached with the list up. A click anywhere outside the field and its list closes it now. Seen at 980 and at 760 wide, where the list is the widest thing the sheet draws.

75. The mods tab had no filter box, which round 21 recorded as a missing feature rather than a lost one. It has one now, in the same place the instances list keeps its own, matching name, version and file name, with the count by the same rule: "2 mods", "1 of 2 mods", "0 of 2 mods". Driving it found a second thing: the empty-tab line said "no mods yet" over an instance holding two jars as soon as a query missed, so an empty tab and a filtered-out list now say different things. Driven live on a two-mod instance; the 340-mod case is not measured.

76. A cancelled pack import left the half-built instance behind. The mods tab streams the importer through its own reader, and that reader never picked up the "installing as <id>" line the pack path already parsed, so the cancel had nothing it was allowed to remove; it also lost the race with the exit path, which cleared the install slot first. Both fixed, and only the path the importer named is ever removed. A cancel also read "failed: files 0/1" and now reads "cancelled". The activity row sat on the file count while a single 2 MB file streamed and now leads with the bytes: "0.3 of 2.1 MB · mods/slow.jar", falling back to the count when the pack declares no sizes. Run live against a throttled local pack: the cancel removed the instance it created and left the three that existed before it, with no .part on disk, and the row moved through the bytes while it streamed.

## Round 23 (in 0.1.42)

77. Two imports running at once shared one activity row. Whichever import printed last owned the row's name, its bytes and its cancel, so cancelling the row stopped one import and left the other writing into an instance the page no longer showed, with no way to stop it. Each import now has its own record with its own id, state, detail and cancel: the running one reads "installing" and leads with the bytes it has written, the one behind it reads "queued" and "waiting for <name> to finish", and the page shows both at once. Driven live on a throttled local pack server: two rows, the bytes moving on the first, then, in a separate run, the queued install starting by itself when the first finished and landing as its own instance.

78. Only one importer runs at a time. The queue is a plain lock taken at the start of each import's reader: a second import sets itself to "queued", waits for the turn, then flips to "installing". Cancelling a queued import removes its row, starts nothing and toasts "cancelled <name> before it started; nothing was downloaded"; the instances directory was read while it was queued and again after the cancel and held no folder or .part for it either time. The design is written down in docs/IMPORTS.md before the code, so the next person can see what a row is and who may remove it.

79. Not driven this round, and carried: three or more imports at once, a queued import cancelled while the running one is a mod download rather than a pack, and a second batch started from the Modrinth browse sheet (one row per batch of packs), which was not run with two batches in flight.

## Round 24 (in 0.1.43)

80. One ticked pack could be installed twice. The Modrinth browse sheet kept its ticks after "install selected", so pressing the button again sent the pack that was already on its way a second time; the queue ran it after the first and the data directory held both `essential-sodium` and `essential-sodium-2` from one ticked row, with nothing on screen to say a second install had started. The ticks clear when the press starts an install, the button goes unavailable with nothing ticked, and the handler still answers "nothing selected" if it is reached empty. Driven in the window on the tree that became this build: the tick clears on the press, a second press starts nothing, and no second folder appears. Found by driving the browse-sheet batch case 0.1.42 carried.

## Round 25 (in 0.1.44)

81. Two screens disagreed about one batch. A second "install selected" press queued a batch that the activity page called "queued  waiting for essential-sodium to finish" and the browse sheet called "installing 1 pack…", because the sheet built its sentence from the press and the page built it from the row. Both come from one helper now, and a batch with something ahead of it starts as queued with the same detail its row carries.

82. The queued sentence was unreadable even once it was right: the running batch's byte count rewrites the sheet's status line several times a second, so the note vanished on the next progress tick. The sheet has a note property drawn where the status line sits while the note is up; the note clears when the batch's turn comes. A fourth line in that block squeezed the results list into a half-row, so the note takes the status line's place rather than adding one. Seen in the window: "queued: waiting for essential-sodium to finish" held above "3.0 of 299.8 MB · mods/placeholder-api-3.2.0+26.3.jar" while the second batch waited.
