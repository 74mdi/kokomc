## 0.1.179

`kokomc sync-options held held` answered with a filesystem path and an OS sentence: `error:
<data>/instances/held/minecraft/options.txt: No such file or directory (os error 2)`. That says where
a file would have been, which the person reading it already knows, and nothing about how to get one.

A source instance with no options.txt says so now: `held has no options.txt yet, so there is nothing
to copy from. Start the game once and it writes one`. Every other read error still carries its path,
because for those the path is the useful part. The test asserts the sentence names the instance, says
how the file gets made, and carries no path and no OS error.

What I have not run: no Windows or macOS build, no Microsoft sign-in, and no game was started - the
source instance in the check has an empty game folder, which is the case that failed.

## 0.1.178

`kokomc screenshots <instance>` printed nothing at all for an instance with no screenshots folder.
Not an empty list with a word about it - nothing, the same silence server-list and backup-list had
before 0.1.168, which reads as a command that broke rather than a list with nothing in it.

It says `no screenshots yet in <instance>. The game saves them when you press F2` now, and the test
that covers the other two empty lists covers this one.

What I have not run: no Windows or macOS build, no Microsoft sign-in, and no game was started to
make a real screenshot - the list was checked on an instance with an empty screenshots folder.

## 0.1.177

`--help` printed an `Arguments:` block with nothing under it. `kokomc export --help` showed `<NAME>`
and `<OUT>` with no words beside them, and the same was true of 121 positionals across the tree: the
parser walk added in 0.1.171 only ever looked at flags, so every positional went unchecked.

Every positional says what to put there now, in the same words where the same thing is meant - the
instance name as `kokomc instance list` prints it, the world folder name as `kokomc worlds` prints
it, the pack id or name, the runtime id, the cape id, the file to add, where to write the file - and
in its own words where it is not: the CurseForge mod id, the loadout name, the server entry's number.
The walk checks positionals too, so a new command cannot arrive with a blank one, and it rejects a
description that only echoes the field name.

What I have not run: no Windows or macOS build, no Microsoft sign-in. The commands whose positionals
gained words were checked through `--help`, not re-run end to end; the descriptions were written from
the code and the summaries beside them.

## 0.1.176

0.1.175's release never built. The CI audit fails on any tracked file that no other tracked file
names, and 0.1.175 added `decisions.md` without a line pointing at it, so the audit stopped the
release before an asset was made. The tag stays where it is. The change ships here, with the README
line that names the file.

Everything 0.1.175 described is in this build. The window can remove the account in use, and the
removal says which account launches now - `removed the account hamdi; guest is the account that
launches now`, or `no account is left, add one below before launching` - the same sentence the
terminal prints, from the same place.

What I have not run: no Windows or macOS build, no Microsoft account removed, no sign-in.

## 0.1.175

The window refused to remove the account in use and never said so. Its remove button carried
`enabled: !a.active`, so on the row in use the button was drawn but dead: press it and nothing
happens, no sentence, no change. `kokomc account remove` on the same profile removed it and moved the
launch to another account. Two surfaces, two answers to one action, and the window's answer was a
button that does nothing.

The button works on that row now, and the removal names what happened the way the terminal does:
`removed the account hamdi; guest is the account that launches now`, or `no account is left, add one
below before launching` when it was the last one. The sentence comes from the same place the
terminal's does, so the two cannot drift. A test presses remove twice on the row in use - the window
asks twice, 700 ms apart - and asserts the toast names the account that launches now and the list is
down to one row.

What I have not run: no Windows or macOS build, no Microsoft account removed, no sign-in.

## 0.1.174

Removing the account in use moved the launch to another account and said nothing about it. `kokomc
account remove hamdi` printed `removed hamdi (offline)` and the next launch ran as guest, and the
window said `removed the account hamdi` and nothing more. So a person could remove the account they
were working in and find out only when something they expected was not there.

The removal now names what happened: `removed hamdi (offline); guest is the account that launches
now`, and when it was the last one it says there is nothing left to launch and points at the way
back - `kokomc account add-offline NAME` in the terminal, the add field under the list in the window.
`--json` carries `launches_now` and `accounts_left`. The switch itself
is unchanged and was already deliberate, not incidental: the core test
`remove_moves_the_active_account_and_clears_the_token` covers it, and a new test covers the two
sentences the core hands out - the switch and the empty list.

What I have not run: no Windows or macOS build, no Microsoft sign-in, and no removal of a Microsoft
account. Only local profiles were removed here.

## 0.1.173

The accounts page drew a state as an action. Beside the account in use sat a greyed button reading
"active" - disabled, because pressing it would do nothing, but a button all the same. A person reading
that page sees one account with a button and the rest with a button, and has to press one to find out
which of them is live.

The account in use says "in use" in words now, with no button on it, and every other row keeps its
"use" button. A test asserts that the row in use carries the label and no button reading "active",
and that another account still offers "use".

What I have not run: I did not run Windows or macOS, sign in to a Microsoft account, or install an
update, and no macOS build of this app has ever been run here. The control was seen on the released
0.1.170 binary on the accounts page; the change is checked by that page in the window and by the test
above.

## 0.1.172

The usage line named the file, not the program. Run a released asset - called kokomc-linux-x86_64, or
whatever a person renames it to - and --help answered "Usage: r01171 lock [OPTIONS] <INSTANCE>". The
version line above it said kokomc 0.1.171 correctly, so one screen carried the program name and the
file name and the file name read as a build artifact that leaked. clap takes the program name from
argv[0] unless it is told otherwise, and nothing told it.

The command tree is built in one place now with the name the program carries, and everything that
renders it goes through that one place: the usage lines, the man page and the shell completions.
"Usage: kokomc lock [OPTIONS] <INSTANCE>" whatever the file on disk is called. A test asserts the
command carries the name, so dropping it fails instead of quietly coming back.

What I have not run: I did not run Windows or macOS, sign in to a Microsoft account, or install an
update, and no macOS build of this app has ever been run here. The wrong name was seen on the released
0.1.171 asset run under its own file name; the fix was checked by copying the built binary to
kokomc-0.1.172-linux-x86_64 and reading its usage line.

## 0.1.171

Every flag the command line accepts says what it does now, and every summary names only the shape the
command has. Two examples from the last build: lock --verify was the only flag on screen with no
words, and it is the flag that checks the folder against the lock file; bedrock-options said "list,
set, unset" when it has no subcommands at all, so typing bedrock-options list <instance> answered
"unexpected argument list found".

Fixing those two by hand would have left the rest of the class alone, so the check is mechanical: a
test walks the parser and fails on any flag without a description, and on any summary that lists verbs
after a colon when the command has no subcommand by that name. It found sixty flags across the tree
with no words and two more summaries promising subcommands that do not exist - account named "add"
where the subcommand is add-offline, and server-list named "list" where no subcommand prints the list.
All of them are written now, and the next command someone adds cannot arrive with the same hole.

One behaviour note, not a change: lock <instance> writes kokomc.lock.json. Its summary said only what
it pins, so a person typing it to look at something got a write. The summary says that now, and
--verify is the one that only reads.

What I have not run: I did not run Windows or macOS, sign in to a Microsoft account, or install an
update, and no macOS build of this app has ever been run here. The holes were seen on the released
0.1.170 binary; the new test was seen to fail on exactly those, and to pass once they were written.

## 0.1.170

A new Java instance's config carried the whole Bedrock block. Making an instance with kokomc create
Fresh --mc 1.21.4 wrote fourteen bedrock lines into instance.cfg - bedrock_gles, bedrock_v8_flags,
bedrock_texture_patch, bedrock_mods and the rest - for an instance that will never run the Bedrock
edition. Nothing read them: they were the record's fields, all of them, written out because the file
is the struct. 0.1.169 stopped printing them; this stops writing them.

A saved config carries only the keys its edition reads now. A Java instance writes no bedrock key,
and a Bedrock instance writes no Java runtime key - java_path, min_mem_mb, max_mem_mb, jvm_args,
force_x11, system_glfw, system_openal. The fields stay in the record and read back as their defaults,
so an instance saved by an older build loads exactly as it did, and the next save leaves a file that
says what the instance is.

What I have not run: I did not run Windows or macOS, sign in to a Microsoft account, or install an
update, and no macOS build of this app has ever been run here. The fourteen lines were seen on fresh
instances made by the released 0.1.169 binary; the new files are checked by a test that saves both
editions and reads each back.

## 0.1.169

kokomc instance show printed the whole record: forty-two raw keys, one per line, with the entire
bedrock block - bedrock_gles, bedrock_v8_flags, bedrock_texture_patch and the rest - in front of a
Java instance. It answered a question nobody asked in a shape nobody reads.

It leads with the handful a person came for now. For a Java instance: name, id, edition, minecraft,
loader, memory and java, plus group and notes only when they are set. For a Bedrock instance: name,
id, edition, game, group and notes. A bedrock key never appears on a Java instance because the key
list is chosen by edition rather than filtered afterwards. --raw prints every key as before and
--json is unchanged, so a script loses nothing.

What I have not run: I did not run Windows or macOS, sign in to a Microsoft account, or install an
update, and no macOS build of this app has ever been run here. The forty-two lines were seen on the
released 0.1.168 binary against the fixture; the Java and Bedrock shapes are each covered by a test.

## 0.1.168

Two lists in the command line printed nothing at all when they were empty. kokomc server-list on an
instance with no servers.dat printed no output and exited 0, and kokomc backup-list did the same for
an instance with no backups. On a terminal an empty answer and a command that never ran look the same,
so a person who typed the command could not tell whether it had worked.

Both say what is empty and what to type next now: "no servers yet in inlist. Add one with: kokomc
server-list inlist add NAME ADDRESS" and "no backups yet in inlist. Make one with: kokomc
backup-instance inlist". The JSON output is unchanged - an empty array was already an answer there.

What I have not run: I did not run Windows or macOS, sign in to a Microsoft account, or install an
update, and no macOS build of this app has ever been run here. The silence was seen on the released
0.1.167 binary against the fixture; both lines are checked by a test that also asserts the next
command is named.

## 0.1.167

The activity page said "nothing played yet across 5 instances" directly above "held, crashed
yesterday at 14:54". A crash is a launch: the person pressed play, the game started and died, and the
summary above the row denied it. The line is about recorded play time - it appears when that is zero
- but it was worded as a claim about what has happened.

It reads "no play time recorded yet across 5 instances" now. That is true of a fresh install and
equally true when a launch crashed before any time was recorded, so the summary no longer contradicts
the row underneath it.

What I have not run: I did not run Windows or macOS, sign in to a Microsoft account, or install an
update, and no macOS build of this app has ever been run here. The contradiction was seen on the
released 0.1.166 binary on the fixture; the wording is checked by its own test.

## 0.1.166

The command line said every small world and every small backup was "0 MB". kokomc worlds printed a
59-byte world as 0 MB, and kokomc backup-list printed 202-byte backups the same way, because both
formatted bytes into megabytes always - anything under 50 KB rounds to zero. The window had been
showing "59 B" and "202 B" all along, because it had its own formatter and the command line had
another.

There is one formatter now, in the core, and both surfaces call it: under a thousand bytes it reads
in bytes, then KB, MB and GB at the thresholds the window already used. A world of 59 bytes reads
"59 B", a backup of 202 bytes reads "202 B", and the column is wide enough for the longest label it
sits beside.

What I have not run: I did not run Windows or macOS, sign in to a Microsoft account, or install an
update, and no macOS build of this app has ever been run here. The 0 MB was seen on the released
0.1.165 binary against the fixture; the new output is checked by a unit test on the formatter and by
running the built binary on the same fixture.

## 0.1.165

kokomc doctor called offline mode a network failure. With offline mode on - the setting a person turns
on when they do not want the launcher on the network at all - the network row printed FAIL, "offline
mode is on, so the version list was not fetched", the fix underneath said "Check your connection,
proxy and firewall", and the command exited 1. A machine doing exactly what it was asked to do failed
its own health check and was pointed at its firewall.

Offline mode is a setting, not a fault. The check now asks the downloader for the same rules every
request reads, and when offline mode is on it says so at the warn level - "offline mode is on, so
nothing was fetched" - with the setting named as the fix and no firewall in sight. kokomc doctor exits
0 in offline mode and still fails when the network is actually broken.

What I have not run: I did not run Windows or macOS, sign in to a Microsoft account, or install an
update, and no macOS build of this app has ever been run here. The FAIL was seen on the released
0.1.164 binary against the fixture; the new row is checked by a test that builds an offline downloader
and reads the check.

## 0.1.164

Restoring a world from the settings page left the worlds tab showing two rows with the same name,
each with a play button. One of them was the live world and the other was the copy the restore keeps
beside it - a snapshot that will never be played, sitting there looking exactly like the world it
replaced. The names match because a world is named from inside its own level (Data.LevelName), not
from its folder, so a copy of a world carries the world name as faithfully as the world does. The
folder is the only thing that tells them apart, and every action already uses the folder.

Nothing on disk is renamed. The copy is recognised by the suffix the restore itself writes,
.before-restore-<time>, through one function that both the writer and the reader call, and the row
carries what that means: a second line reading "safety copy, kept <date>", and no play button,
because a snapshot is not something to launch. Backup and delete still act on the folder, so the copy
can be backed up or thrown away like any other world. The command line marks it the same way, with
"safety copy" beside the folder, and its JSON carries the time the copy was kept.

What I have not run: I did not run Windows or macOS, sign in to a Microsoft account, or install an
update, and no macOS build of this app has ever been run here. The duplicate row was seen on the
released 0.1.163 binary after a real restore in the window; the copy in the fixture was made by this
launcher's own restore, not by Minecraft.

## 0.1.163

The backups list on the settings page showed only whole-instance backups. A world backup - the kind
the worlds tab makes - was written to disk and then never appeared: pressing backup on a world said it
had worked, the zip was in `instances/<id>/.koko/backups`, and the settings page still listed one
kind of row. The list stopped early when the old top-level `backups` folder was missing, and that
folder is not created on a fresh install, so on a fresh install the list was empty no matter what had
been backed up. That early return is gone; each instance's world backups are read with the same
function the worlds tab uses.

Rows now say what they are before they say what they are called: "instance - inlist", "world - My Real
World (inlist)". The label is for reading only. Restore takes the row number and looks the backup up in
the list the same refresh built, so nothing is parsed back out of a display string and no key is
assembled from names a person can edit. A world row restores into its own instance and puts the world
back on disk; a test presses the actual button on the row and asserts the world folder comes back. The
toast after a world backup says where the list lives - settings, backups - and the path stays in the
log rather than on screen.

What I have not run: I did not run Windows or macOS, sign in to a Microsoft account, or install an
update, and no macOS build of this app has ever been run here. The defect was seen on the released
0.1.162 binary in the window and then in a test that failed for the same reason; the fixture is
synthetic, and no world in it has been saved by Minecraft itself.

## 0.1.162

The worlds tab showed folder names. A world renamed in the game keeps its folder on disk and changes
the name inside level.dat, so the launcher was showing the filesystem instead of the world a person
knows: rename "Good World" to "My Real World" in Minecraft and the tab still said "Good World".
Vanilla shows the level name, so this is now read from `Data.LevelName` in level.dat and shown.

Every button still works on the folder, never on the label: play, backup and delete hand back the
directory, so a renamed world backs up and deletes as before. Two worlds that carry the same level
name are both listed, because they are two folders and a person may have both. A world whose
level.dat cannot be read - missing, not gzip, no name inside, a name of only spaces - keeps the
folder name, which is the only honest label left. The command line does the same and adds the folder
in brackets when the two differ.

What I have not run: I did not run Windows or macOS, sign in to a Microsoft account, or install an
update, and no macOS build of this app has ever been run here. The reading is checked by tests with a
level.dat written by the test itself, in both directions: a renamed world shows the new name and
keeps its folder, and an unreadable one keeps its folder name.

## 0.1.161

The worlds tab listed a world whose delete button could never work. A folder in `saves/` whose name
starts with a dot is a world like any other - the list only asks whether the folder holds a
`level.dat` - and backup already worked on it, but delete refused it: the toast said "could not
delete the world: bad world folder name" and the world stayed where it was. Two functions in the same
file used two rules for the same name, one refusing only a path trick and the other refusing every
name that begins with a dot.

Delete uses the same rule as backup now, so a row a person can see can be removed, and what is still
refused is what the guard is for: an empty name, a name carrying a separator, "." and "..". A test
lists a dot-folder, backs it up, deletes it, and checks that all five path tricks are still refused.

What I have not run: I did not run Windows or macOS, sign in to a Microsoft account, or install an
update, and no macOS build of this app has ever been run here. The defect and the fix were seen on
the released 0.1.160 binary in the window and then in a test; the fixture is synthetic.

## 0.1.160

0.1.159 said every sentence the command line prints calls a profile local. Two of them did not. The
account command's own one-line description still read "Offline profiles and Microsoft accounts: list,
add, switch, rename, remove", and the skin command's read "Offline profiles have none" - capital O,
which the sweep that found the others and the test written to guard them both walked past, because
both looked for the lowercase words. The pair of frames for 0.1.159 caught it: the terminal frame
shows the fixed lines underneath and the old sentence at the top of the same screen.

Both say local now, and the test folds case before it looks, so the next sentence that calls a
profile offline fails whether it starts with a capital or not. The command name, the stored kind and
the JSON field are unchanged, for the reason 0.1.159 gives.

What I have not run: I did not run Windows or macOS, sign in to a Microsoft account, or install an
update, and no macOS build of this app has ever been run here. The words are checked by the test over
every command's help and by the command line on the released build.

## 0.1.159

The window stopped calling a profile offline in 0.1.158. The command line did not. `kokomc account
--help` said "Add an offline profile", `kokomc doctor` said it too, and asking why a launch would not
start on a profile with no Microsoft account answered "the active profile is offline". A person
reading the terminal and a person reading the window were being told two words for one thing, and in
the terminal "offline" still meant the profile and the setting that stops the launcher touching the
network at once.

Every sentence the command line prints now says local: the help for `account list`, `account
add-offline` and `account rename`, the doctor line, the skins refusal, the "already exists" and
"only ... can be renamed" errors, and the kind column of `kokomc account list`. The command is still
`kokomc account add-offline`, and the stored kind is still `offline` in the accounts file and in
`kokomc account list --json`, because a command name and a stored value are identifiers that files
and scripts already carry; renaming those would break both. Only the words change.

The window had the same word left in two places, and its footer disagreed with itself. The accounts
page kept two sentences calling a profile offline - "Offline profiles are first-class" under the
heading, and "Offline accounts work without a Microsoft login" on an empty instance list - and the
footer named the kind only after something had been pressed: a window opened saying "account: hamdi"
and the same window said "account: hamdi (local)" once the instance list was redrawn, because two
paths set that one line. 0.1.158's notes said the footer read "hamdi (local)", which a fresh window
did not. Both sentences say local now, and one function sets the footer for the startup path and for
every later redraw. A test opens a window with an account already in its data dir and asserts the
same footer line before and after a redraw; another walks the text every page carries and fails if a
profile is called offline in any of it.

On macOS: the arm64 build has been succeeding all evening - it compiles, packages and checksums - and
the step that attaches it to the release failed on a retry, because it added its line to the page's
checksum file beside the one already there. Two lines naming one file with two different hashes is a
page that cannot answer which download it describes, and on 0.1.156 `sha256sum -c` printed one OK and
one FAILED for the same payload. The step now replaces the line for its payload instead of adding
one, and 0.1.156's page was corrected to the one true line. 0.1.156, 0.1.157 and 0.1.158 each carry a
macOS asset.

What I have not run: I did not run Windows or macOS, sign in to a Microsoft account, or install an
update, and I have never seen a macOS build of this app run - the assets exist for the last three
releases, and what was checked about them is the version they carry and the checksum on the page. The
words are checked by tests that read the help of every command, the two errors, the footer and every
page's text, and by the command line and the window on the released build; the frames are from the
released build on the same fixture.

## 0.1.158

"Offline" was doing two jobs. A profile with no Microsoft account was called an offline profile, and
the setting that stops the launcher touching the network is called offline mode. So adding a profile
and pressing play produced two sentences that read as cause and effect: "offline profile added", then
"the game did not start. offline mode is on, so the version list was not fetched." Nothing was wrong
with either sentence, and together they send a person looking for a setting they never set.

One word, one job. The profile is now local: "local name", "add local", "hamdi (local)" on the
accounts page and in the footer, "a local profile plays singleplayer and LAN". The network mode keeps
offline: "offline mode (no network at all)" in settings, and the play dialog still says offline mode
is on and still points at settings. The CLI command is still `kokomc account add-offline`, because a
command name is an interface and not a sentence.

What I have not run: I did not run Windows or macOS, sign in to a Microsoft account, or install an
update. The rename is checked by the accounts page and the footer in one frame and the play dialog in
another, from the released build, on the same instance; I did not exercise the wizard's "player name"
step, which says the same thing in different words and was changed with the rest.
## 0.1.157

An instance's logs tab said "no log yet. It appears after the first launch" after a launch had
already failed. Press play on an instance with no account and the activity page reports "crashed at
14:27" with the reason, while the tab on the same instance still said the first launch had not
happened. The launch did happen; it ended before the game wrote anything, so there was no log to
show, and the sentence described a different situation.

The empty tab now reads the last-launch record: if the last launch was this instance, it says "no
log from the last launch: it ended before the game wrote one", and if nothing has been launched it
keeps the old sentence. One surface no longer contradicts the other.

What I have not run: I did not run Windows or macOS, sign in to a Microsoft account, or install an
update. The failing launch behind this was a real one - play on an instance with no account, offline
- but I did not exercise a launch that gets as far as the game and then crashes, which is the other
way this tab can be empty. The frame for this release is from the released build on that fixture.
## 0.1.156

Three places showed a time read in UTC instead of on the clock in front of you: the time on a backup
row, the date under "this machine cached on ..." on the local server page, and the clock time stored
with the last launch on the activity page. On a machine an hour or more from UTC the backup row
named a time you never saw - a backup taken at 13:25 was listed as 12:25 - and near midnight the
wrong day.

So this is worth saying plainly: 0.1.153 and 0.1.154 showed backup times in UTC. If you looked at
that row and read it as your own clock, it was not.

The last-launch clock was the worse one, because 0.1.154 gave that record a day word read in local
time while its clock time was still UTC. "yesterday at 20:35" then carried a local day over a UTC
clock: a launch at 23:30 local was stored as 22:30 and could be labelled with the local day it did
not happen on. A sentence that is wrong in a way that reads as right is worse than one that is
obviously wrong, so 0.1.154's day word is only correct from this version on.

All three now read the launcher's own clock, and the zone is an argument rather than something each
function decides for itself, so a test can pin the answer on any machine. Where a clock cannot be
read at all, the line says which clock the number came from ("12:25 UTC") instead of quietly
printing a different one in a column that means local.

This release also carries 0.1.155: the activity header says "nothing played yet across 4 instances"
instead of "total played 0 s" when no play time has been recorded, and a last-launch record whose
stamp is more than a minute ahead of the clock prints its date ("on 2027-01-02 at 21:44") instead of
a bare clock time that reads as the past. The test count in the gate is one lower than 0.1.155's
because the old UTC day arithmetic (civil_from_days) is deleted along with the test that covered it:
nothing uses it now that the dates come from the clock.

What I have not run: I did not run Windows or macOS, sign in to a Microsoft account, or install an
update. The frame for this release was shot from the released binary run under a clock one hour
ahead of UTC, where the backup file's own mtime and the row now agree; the same run on the previous
release is the before. I did not test a machine whose clock jumps while the launcher is open.
## 0.1.155

Two lines on the activity page now say what they know, and one of them says it in words.

- The header read "total played 0 s across 4 instances" on a fresh launcher: arithmetically right,
  and it reads as a counter that is broken. With no play time recorded it now says "nothing played
  yet across 4 instances", and "nothing played yet in 1 instance" for one. It does not claim nothing
  was ever launched - a launch that crashed before the game wrote any time leaves the same zero -
  only that nothing has been played, which is the number it is reporting.
- A last-launch record whose stamp is more than a minute ahead of the clock - a machine whose clock
  moved backwards, or a record written by hand - printed a bare clock time, which reads as something
  that already happened. It now prints the date it claims, "on 2027-01-02 at 21:44". A few seconds
  ahead is clock noise and stays "just now", and a record with no stamp still falls back to its
  clock time.

0.1.154 changed a test that had been passing: it expected "at 21:44" for a record 23 h 59 m 59 s
old. That moment falls on the next calendar date, so under the calendar rule it is "yesterday at
21:44" - the old expectation was the wrong word written down as a test. It is changed here rather
than left as a trap, and the comment beside it says why.

What I have not run: I did not run Windows or macOS, sign in to a Microsoft account, or install an
update. The header change is covered by tests and by a frame from the released build; the frame was
shot against a fixture whose instances have no recorded play time, which is the state the sentence
is about. I did not test a clock that jumps backwards on a real machine - the future-stamp wording
is covered by tests that pin both moments as dates.
## 0.1.154

The activity page called a two-day-old launch "yesterday". A record from 2026-12-29 at 20:35, read
on 2026-12-31, came out as "crashed yesterday at 20:35": the page was working out how long ago the
launch was by dividing elapsed seconds, so everything between 24 and 48 hours old was "yesterday"
whether or not a calendar day had turned, and everything under 24 hours lost its day word and read
as today.

The day word now comes from the calendar: the record's own date and today's date in the launcher's
clock, subtracted. Same day keeps the old wording ("just now", "12 min ago", "at 21:44"), one day
back is "yesterday at 21:44", two or more is "2 days ago". A launch late last night now reads
"yesterday at 22:00" this morning instead of "at 22:00".

This is the only place in the launcher that turns an elapsed span into a day word; every other date
on screen is an absolute date read from the record.

A record whose stamp is ahead of the clock - a machine whose clock moved backwards - used to be
turned into a negative span. It now says the clock time it holds and no day word, and a record with
no stamp at all still falls back to the clock time it was written with.

What I have not run: I did not crash a real game to produce a fresh record. The frame for this
release was shot against a launch record written by hand at 2026-12-29 20:35 with outcome "crashed",
which is two calendar days before the day it was read; it is not the output of a real crash. The
arithmetic is covered by tests that pin both moments as dates - same day early and late, yesterday
at 23:59 and at 00:01, two days back at 23:59, the 41-hour case this release came from, and a stamp
ahead of the clock. I did not run Windows or macOS, sign in to a Microsoft account, or install an
update, and I did not watch the page across midnight in a real session.

## 0.1.153

0.1.152 broke restore, and this fixes it. The whole story, in order, so the two pages read straight:

0.1.152 taught the backups row in settings to read as a date ("held - 2026-12-31 09:31") instead of
the file name it had been printing. That row's restore button hands the row's first field back to the
handler, and the handler looks a backup up by its file name, so from that release on every restore on
that page answered "that backup is no longer there". 0.1.152 was never handed over; its release page
carries a line at the top saying restore does not work there and that this version is the one to use.

The fix is not to make the label look like a file name. A row now carries the thing behind it in its
own field - the backup's zip - and the restore button hands that back. The label can read however it
likes and nothing that looks something up depends on it. Every row in the window has that field now,
empty where a row has no file behind it, so a row added later cannot quietly borrow its text as an
identity.

The test presses the real restore button on a row for a real backup and asserts the backup is found,
rather than calling the handler, because the handler was never the broken part: a test that called it
would have passed on 0.1.152.

What I have not run: I did not sign in to a Microsoft account, did not install an update through the
sheet, and did not run Windows or macOS. I did not exercise a real Modrinth fetch, a real Geyser
install, or a download with offline mode off. Restore is proved by the test pressing the button and
by a frame from the released build; I did not restore a settings backup, only an instance one.

## 0.1.152

Two counts on the instance page did not keep up with the folder, and one release body said something
the launcher has never done.

- The delete sentence counts backups as well as worlds and mods, and it was rebuilt only when the
  instance page opened or when the delete question armed. Backing up from that same page left it
  saying "There is no backup of it" directly under the line reporting the backup it had just
  written: two surfaces on one screen, and the wrong one was the sentence about what survives. It
  now reads worlds, mods and backups from disk every couple of seconds while the page is open and
  rebuilds itself when any of the three moves, so the two lines cannot disagree.
- The facts grid's mods count was written once when the page opened, and the mods tab under it
  follows the folder. Deleting a mod left the grid saying the old number while the tab below it
  showed the new one. The grid row now follows the folder with the tab.
- 0.1.148's notes quoted a backup file name with a readable stamp, "instance-held-2026-12-31-0320.zip",
  which the launcher has never produced. Backups are named with the timestamp in seconds because the
  backups list reads that number to sort them, so the names are right and the notes were wrong. They
  now quote the real name and say what the number is.

What I have not run: I did not sign in to a Microsoft account, did not install an update through the
sheet, and did not run Windows or macOS. I did not exercise a real Modrinth fetch, a real Geyser
install, or a download with offline mode off. The two count fixes are covered by tests and by frames
from the released build; I did not walk the backups page's own list after deleting a backup there.

## 0.1.151

Two things 0.1.150 got wrong, both of them a surface saying something it did not know.

- The delete row has a sentence in it before the question is asked. 0.1.150 reserved the space for
  the warning and left it empty, which kept the four buttons still and put a hole above the delete
  button instead. It now reads "the button deletes held and everything in it. There is no backup of
  it." from the moment the instance page opens, and swaps to the stronger warning when the question
  arms. Both sentences come from the same pieces: the same cut name, the same count of worlds and
  mods, the same fact about what the backups page keeps. Only the reason - "so this cannot be
  undone" - belongs to the armed one.
- The Java line in the terminal asks before it announces. On 0.1.150, starting a server whose
  version needs a Java this machine does not have printed "no Java 25 on this machine, fetching
  Adoptium Temurin 25 once" and then, under offline mode, "no Java runtime was downloaded": two
  answers to one press, and the person has to work out which to believe. The downloader now has
  permits(), which answers without making a request, and the announcement waits behind it. The
  refusal still comes from the downloader's own guard inside the download, so the announcement
  cannot get ahead of it again even if the order of the code changes.

What I have not run: I did not sign in to a Microsoft account, did not install an update through the
sheet, and did not run Windows or macOS. I did not exercise a real Modrinth fetch, a real Geyser
install, or a download with offline mode off. The two fixes here are proven by the frames in the
release report and by one test each, not by a full pass over every page.

## 0.1.150

Offline mode is now enforced where the socket is opened instead of at the buttons that lead to one.
0.1.149 refused on the java and server pages; this release is what makes the refusal true for
anything that downloads, including a path added later by someone who never read these notes.

- Every download carries its purpose. A job cannot be built without saying what the file is for, and
  the downloader refuses the whole batch when the settings do not allow that purpose, in a sentence
  that names the switch and how to turn it on: "offline mode is on, so no server files were
  downloaded. Turn offline mode off in settings, then try again." The same goes for fetching text,
  which opens the same kind of socket.
- The setting is read at the request, never once at startup. Offline mode can be switched on while a
  page is open, and a launcher that cached the answer from when the window opened would download into
  a screen that says it will not.
- The command line obeys it too. `kokomc ping <address>` refuses under offline mode with that
  sentence. There is no exemption for a command a person typed on purpose: an exemption is the kind
  of thing that grows a second one the first time it is inconvenient.
- The server page's jobs are a type now, not a list of verbs. The old list named "start" while the
  start job actually passes "run", so starting a server was never refused by it. A job now answers
  whether it downloads, and a new one does not compile until it does.

On the instance page, the delete warning and the answer line each keep their own space. Arming
delete used to lift the four buttons above them by 37 px, because the block is anchored at the bottom
of the page and grew upward: the rows that moved were every row except the one that changed. The
warning also names a long instance in at most 28 characters, so it stays two lines.

What I have not run: I have not seen a download refused in this release's own binary yet - the
refusal is proven by tests (a job and a text fetch are both refused and nothing is written to disk)
and by 0.1.149's frames, and the frames from this build come next. I did not sign in to a Microsoft
account, did not install an update through the sheet, and did not run Windows or macOS. I did not
exercise a real Modrinth fetch, a real Geyser install, or a download with offline mode off.

## 0.1.149

Offline mode now covers the last two paths that were still reaching the network, and this release is
where the promise in 0.1.147's notes becomes true. That claim was wrong when it shipped: 0.1.147 and
0.1.148 both downloaded with offline mode switched on.

- The java page's install button fetched a Java runtime anyway. On 0.1.148, with offline mode on, it
  pulled 165 MB of Temurin and said "installed temurin 21". It now refuses: "offline mode is on, so
  no Java runtime was downloaded".
- The server page's set up wrote a Paper server jar the same way, and geyser and start are the same
  class - geyser downloads Geyser, and start fetches a Java runtime when the server's version needs
  one this machine does not have. All three refuse with "offline mode is on, so no server files were
  downloaded". Stop, open and the page's own probes do not download and are not held up.

Both were missed for the same reason the mods commands were missed in 0.1.147: they run through a
child process rather than in the window, so a check in the window never saw them. The check is now in
the window before anything is spawned, and on the server page it sits in the one function every
downloading job goes through, so a button added later cannot skip it.

Three things from the 0.1.148 frames:

- The get mods sheet said why it was empty twice, in the body and again in the footer. The body keeps
  it, where a person is looking when they wonder why nothing came back; the footer is empty when the
  body already says it, and still carries the count when there are results.
- The delete warning ran on from the mods status line with no break, so "nothing to compare" and
  "delete held and everything in it" read as one paragraph. One status line was serving two
  operations. The page's answer line now sits under the delete row, so arming delete while a check
  result is showing cannot stack them.
- The delete button read "delete instance" unarmed and "delete, worlds too" armed, so the label got
  less clear at the moment it mattered more. It reads "delete instance and its worlds" in both
  states; the colour is what changes when it is armed.

The four buttons on the instance page also no longer move when a line appears under them. The row
sat above the answer line, so the first press moved every button up about 15 px - a target moving
under the pointer, which reads as a press that did nothing.

What I have not run: I did not sign in to a Microsoft account, did not install an update through the
sheet, and did not create an instance with offline mode off. I did not run Windows or macOS. The
offline-mode survey covered the window's paths that open a socket and the child commands behind them;
it did not exercise a real Modrinth fetch or a real Geyser install.

## 0.1.148

Every failure a person can see now leaves a record behind and reads as a sentence.

Forty-five places in the window showed an error and wrote it down nowhere: a toast lasts 2.6 seconds,
a status line is overwritten by the next press, and the person reporting the bug had nothing left to
send. Each of those now writes one line to errors.log in the data folder - the local time, the
operation in words, and the error as the code sees it, with its io: or config: prefixes - and shows
the sentence instead: "the disk could not be read or written", "that folder still has files in it",
"that file is not there any more". The file is capped at 256 KB and rotates to errors.log.1, so it
cannot grow without bound. The command line still prints raw errors to the terminal, where a person
is reading them on purpose.

The instance page's buttons answer on the page. duplicate, back up instance, pin mods and check pins
reported through the toast alone, so the answer was gone before a person looked: the page now keeps a
line under that row - "duplicated as wtest copy 2; it is in the list now", "backed up to
instance-held-2026-12-31-0320.zip just now; the full list is on settings" - until another instance is
opened. Zero results say why: pin mods on an instance with no mods says "no mods installed in this
instance, so nothing was pinned" rather than "pinned 0 mods", and check pins over the same instance
says there is nothing to compare rather than "mods match the lockfile".

Duplicating the same instance twice works. The second press used to fail with "io: Directory not empty
(os error 39)" after it had already made the copy, because both copies asked for the same folder. It
now takes the next free name and says which one it made. A running instance is refused with "stop the
game before duplicating it", because the game is writing to the folder the copy would read.

Delete says what survives. The armed note gives both halves before the press - the instance and
everything in it go, and either N of its zips stay on the backups page or there is no backup of it -
and the instances page carries the same sentence afterwards. The zips on the backups page are not
deleted with the instance: that page has its own restore button, and the person who deletes the wrong
instance is the one who needs yesterday's backup to still be there.

Refusals name the setting that refused. Turning launcher update checks off by hand and pressing check
now said "offline mode is on" while offline mode was off; it now names the switch that is actually
off. Signing in has no switch of its own, so offline mode is still the whole story there.

Sentences get the room to finish. The updates row read "offline mode is on, so no update check was
..." and the get mods footer cut the same sentence to "were not con...". Both wrap now, and so does
the mods status line. Names, paths and counts still elide, on the rule that a cut file name is still
a name a person can recognise and a cut sentence is not.

What I have not run: I did not sign in to a Microsoft account, I did not install an update through the
sheet, and I did not create an instance with offline mode off. Windows and macOS were not run.

## 0.1.147

offline mode now means it. The settings page has always promised "offline mode (no network at all)",
and the window kept that promise in exactly one place: everything else it could reach out to went
ahead anyway. On 0.1.146, with offline mode switched on, pressing check now still went to GitHub and
answered "up to date" - a result it had been told not to fetch.

What was reaching out and now does not:
- check now, the update check
- install on the update sheet, which can be on screen from a check made before the toggle was flipped
- Microsoft sign-in
- the technic pack list
- mod project icons
- the game files an instance creation downloads
The version list for the version boxes was the one path that already honoured the setting. The mods
tab's update and apply already refused too, but through the command line child process it runs, not
through the window; that refusal now says offline mode is on instead of "mod APIs are switched off in
settings".

Every refusal names the setting rather than passing on a network error: "offline mode is on, so no
update check was made". The setting is read at the moment the button is pressed, not when the page
was drawn, so flipping it takes effect on a sheet that is already open.

A failed update check used to read "update check failed: 127.0.0.1:9: error sen..." - the row elides
and the reason is the useful part of a failure. The row now says the check failed and the reason gets
its own line underneath, wrapped.

Looked at and nothing to fix: the self-update sheet (checked against a fake release feed on
localhost), the settings backup list (it updates itself after a backup), and the about page's click a
path to copy it (checked against the clipboard).

What I have not run: I did not sign in to a Microsoft account, I did not install an update through
the sheet, and I did not create an instance with offline mode off. Windows and macOS were not run.

One more thing that is not right yet: every refusal names offline mode, so if someone turns the
version-list setting off by hand in settings.toml without turning offline mode on, creating an
instance will blame offline mode for a refusal the version-list setting caused. There is no switch
for that setting on the page, which is why it is written down here rather than fixed in this release.

## 0.1.146
The one place where a stale count sits next to an action that cannot be undone. Arming the delete
button on an instance writes a sentence under it - "delete wtest and everything in it: 1 world. This
cannot be undone." - counted at the moment it arms. A world that lands while the button is armed left
that sentence wrong: measured on 0.1.145, with the button armed I wrote a second world into the
instance's saves folder, and six seconds later the sentence still said "1 world" while the overview
behind it had already moved to 2.
The pass that keeps the instance page honest now recounts that sentence whenever the worlds or the
mods change while the button is armed, so the number beside the press is the number the press would
take.
What I have not run: I did not press the armed button through to the deletion in this frame - the
picture is of the count, not of what the delete did, and the delete path itself is unchanged. The
accounts page's Microsoft sign-in, the backup and world export flows, the about page and the settings
self-update sheet were looked at but not driven to a result I would quote, so I am claiming nothing
about them. Windows and macOS were not run; 0.1.145 shipped without a macOS build because no runner was
handed out.
## 0.1.145
Two pages that never noticed a file change, one of them for the whole life of the window.
The accounts page is drawn from accounts.json once, when the window opens, and nothing ever re-read
that file: an offline profile added with `kokomc account add-offline` while the window was open did not
appear on the page, and leaving the page and coming back did not bring it either, because there was no
refresh on entry to run. Measured on 0.1.144: the page read "no accounts yet" with the profile already
in accounts.json, and only a restart showed it.
The server page is drawn when it is entered, so a server set up by `kokomc local-server setup` while
the page was open did not appear until the page was left and entered again. Measured on 0.1.144.
Both now go through the same two-second pass as the instance tabs, the java page and the activity page:
compare the file with what is on screen, redraw only when they differ. The accounts redraw carries the
line at the bottom of the window with it, because that line names the account in use.
What I have not run: I did not add a Microsoft account or set up a server with a real download; the
frames use the command line's own offline-profile command and a server folder that qualifies by having
a server.jar, which is the rule the page reads. The delete-instance note, what the backup and world
export flows say when they finish, the about page and the settings self-update sheet are still
unprobed and I am not claiming anything about them. Windows and macOS were not run.
## 0.1.144
Three more places read a folder once when a page opened and never looked again, and one of my own
fixes was doing too much work to look.
The mods tab is drawn from the mods folder when the instance page opens, so a jar dropped in by hand
or by another tool left the tab saying "no mods yet. get mods searches Modrinth; import zip adds a
.jar or a pack." Measured on 0.1.142 by writing a jar into the folder behind the open tab: six
seconds later the tab still said it had none.
The java page is drawn from the runtimes kokomc installed when the window opens and again only when
kokomc's own install finishes, so a runtime the command line removed stayed on the page as a row
saying "unused". Measured on 0.1.143 by deleting a runtime directory behind the open page: the row
was still drawn six seconds later.
The activity page draws its recent list when the page is entered, so a launch from another window or
from the command line did not appear while the page was open. Measured on 0.1.143: the list stayed
empty after an instance's play time was written behind the page, and only filled when the page was
left and entered again.
All three now go through the same two-second pass as the worlds, shots and logs tabs: compare what is
on disk with what is on screen, redraw only when they differ, and leave everything else on the page
alone. The comparisons are name-only. The worlds check shipped in 0.1.141 called list_worlds every two
seconds, and that walks every file of every world to add up its bytes, which is a whole tree read for a
comparison that needs the names; it now reads the folder names and sizes nothing. The mods tab skips
the comparison while a filter is typed, because then the rows on screen are deliberately a subset of
the folder.
What I have not run: I did not play a real session, so no world, screenshot, log or play time arrived
from a real game; every frame writes the file behind the open page, which is the same read. The
accounts page and the server page are unclassified, not clean: an accounts.json and a server folder I
wrote behind them changed nothing even after leaving and re-entering the pages, so my fixtures did not
qualify and I could not tell staleness from a rejected file. The delete-instance note and what the
backup and world export flows say when they finish were not probed at all. Windows and macOS were not
run.
## 0.1.143
The third tab of the same read. The logs tab is drawn from the newest log file when the page opens,
so the first launch after that left the tab saying "no log yet. It appears after the first launch."
with the share button drawn disabled, while the log was on disk. Measured on 0.1.142 by writing a log
into the folder behind the open tab: six seconds later the tab still said it had none.
The pass that keeps the worlds and shots tabs honest now covers the log too: when a different log file
becomes the newest one, the tab redraws from it and the share button comes alive with it.
What I have not run: a log growing while the game runs does not redraw the tab; this follows the file
appearing, not its tail. I did not launch a real game to watch its log arrive; the frame writes the
file behind the open tab, which is the same read. The test drives the tab through the testing backend
and fails on the tree without this change.
## 0.1.142
The same read as 0.1.141, on the tab next to it. The shots tab is drawn from the screenshots folder
when the page opens, and nothing looked at that folder again: a screenshot taken with F2 during a
session left the tab saying "no screenshots yet. Press F2 in the game to take one." Measured on
0.1.141 by writing a png into the folder behind the open tab: six seconds later the tab still said it
had none.
The pass that keeps the worlds tab honest now covers the screenshots too, comparing the file names on
disk with the ones on screen and redrawing the tab only when they differ.
What I have not run: I did not take a screenshot in a real game; the frame writes the file into the
folder behind the open tab, which is the same read. The test drives the tab through the testing
backend and fails on the tree without this change.
## 0.1.141
An instance page is read off the folder when it opens, and nothing looked at that folder again. The
worlds tab and the overview's world count therefore went on stating what used to be true: after a
session the tab still read "no worlds yet" for a world the game had just saved, and with a world
deleted behind an open page the tab still listed it and the overview still counted it. Measured on
0.1.140 by deleting a world folder while the worlds tab was open: six seconds later the row was still
drawn, and the overview still said "worlds 2" with one folder on disk.
The page now compares the world folders on disk with the rows it drew, every two seconds while it is
open, and redraws the worlds tab, the world count and the played time only when they differ. The
played time was the same complaint on the same page: the line under the name still said "never played"
after a session. Nothing else on the page is touched, so a half-typed rename and an armed delete
survive the refresh.
What I have not run: I did not play a session against a real game to watch a world arrive that way; the
frames add and remove world folders behind an open page, which is the same read. The rename field and
the armed delete were held across a refresh by hand, and the test drives the same page through the
testing backend, red against the tree without the fix.
## 0.1.140
A failure that has nothing to do with a missing file and a failure that is a missing file were written
as the same kind of error, and the window puts "is not there" on the end of that kind. So asking the
Java page for a runtime nobody published answered "no runtime published for this platform is not
there" - a sentence that says the opposite of what happened. Measured on 0.1.139 by typing 99 into the
version box and pressing install.
The same shape sat in three other places: the Zulu lookup, twice, and a CurseForge mod that has no file
for the game version. All four now raise a sentence instead of a subject, so the window reads "no
runtime is published for this platform", which is what the code meant all along. Nothing else changed:
a genuinely missing file still says "the 1.21.4 manifest is not there", because there the suffix is the
whole point.
What I have not run: the CurseForge one is the same one-line change but I did not drive that path to
watch it. The Java page is the one I watched, from the empty box, through "abc", to the runtime that
does not exist. The test holds the Adoptium lookup to the sentence with an empty answer from the API,
which is the case I hit; it calls nothing that did not exist before, so it is red against 0.1.139, but
the picture of the old words is the better evidence and it is the one I have.
## 0.1.139
The window draws its own controls and words, and it labels them for a screen reader: every button
carries its word, an instance row carries its name, a tab carries its title. None of it ever reached
one, because the build left slint's accessibility support switched off. The labels were written,
compiled and thrown away.
This release switches it on. On Linux the binary now asks the session for the accessibility bus and
joins it, which the previous build never did: with the app running there is one more connection on
that bus than with it stopped, measured in separate sessions with the accessibility registry started
fresh each time. The window is unchanged - same frame, same layout, nothing drawn differently.
What I have not run: I could not read a control's name back over that bus, so this says the subsystem
is compiled in and registering, not that a screen reader hears "play". There is no screen reader on
the build machine, and Windows and macOS were not tested at all, where the same switch pulls in
accesskit instead of atspi. The cost is visible: the development binary goes from 140 MB to 145.7 MB,
and the tree now builds atspi and accesskit_unix on Linux and accesskit on Windows and macOS.
## 0.1.138
The first screen of a new install asks for a player name, and a name it would not take left it silent.
Measured on 0.1.136: typing "a b" and pressing next kept the text in the box, did not move to the next
step, and showed no reason - the frame taken a second after the press and the one taken three seconds
after it are identical. The refusal reason existed only as a notice that had gone before the screen
could be read, so the only thing a person could do was try the same name again.
The reason now stays under the name box while the name is wrong and disappears when it is accepted:
"a player name is 3-16 letters, digits or _". An empty box is unchanged - next is drawn disabled, which
says the same thing without a sentence.
What I have not run: the empty-name path was checked by eye only (the button is drawn disabled), and the
pictures are one display at one scale.
## 0.1.137
The instances list was drawn from the folders on disk when the window opened, and redrawn only when the
app itself changed something. A folder deleted from a file manager, or made by another tool, left its
row behind: the window said "5 instances" and offered a play button for something that was no longer
there. Pressing it is how you found out - "the game did not start: no instance named test" - and only
then did the list catch up.
The list now checks the folders against the rows every two seconds while it is on screen, and redraws
only when the two differ, so nothing moves under the cursor and a row that stops being true stops being
drawn. A folder made outside the app appears the same way.
What I have not run: the frames are one display and the change is a timer, so the proof is the before
picture plus a test. The test makes an instance, deletes its folder behind the window's back, advances
the clock past the tick, and asserts the row is gone; it is red against 0.1.136, where the row stayed
and the count still said one.
## 0.1.136
Copying a Bedrock world wrote the copy straight into the worlds folder, so a copy that stopped partway
left a folder behind. When level.dat had already been copied, the world list drew that folder as a real
world with everything else missing; when it had not, the folder was invisible litter that still took
space and went into every export and backup. Measured on the 0.1.135 code: the copy returns an error and
leaves the copy folder in place - in that run without level.dat, so which of the two states you get
depends on the order the folder happens to be walked.
The copy is now built beside the world and moved into place only once it is whole, and removed when it
is not, the same rule the instance duplicate, the snapshot restore and the pack install already follow.
What I have not run: no frame. The failure needs a world file that cannot be read, and a successful copy
looks like any other. The proof is a test that locks one file inside the world, asserts the copy fails
with the reason, and asserts the worlds folder afterwards holds only the original world.
## 0.1.135
Signing in to a Microsoft account said "signed in. That account is ready to use." whenever the sign-in
process exited without an error, without ever looking at whether an account had actually been added.
If the process finished but saved nothing - a different data folder, a write that failed, a token that
was never written - the page claimed an account was ready and the list stayed empty.
The page now counts the accounts before the sign-in starts and again after it finishes, and only says
the account is ready when that count went up. When it did not, it says so: "the sign-in finished but no
account was added: the list still has 1 account. press sign in again, and check that the launcher is
looking at the same data folder." The toast follows the same evidence.
What I have not run: no frame and no live sign-in. A Microsoft sign-in needs a client id, a browser and
an account, none of which exist here. The proof is a test of the decision itself - same exit code, one
case where the list grew and one where it did not - and the reading of the call site. The test calls a
function that did not exist before, so it cannot be red against 0.1.134; the old behaviour is in the
diff, where the message was built from the exit code alone.
## 0.1.134
Installing a Bedrock pack deleted the copy that was already there and then wrote the new files into its
place. A write that failed halfway left the folder holding part of the new pack, with the version the
person had before it gone, and the only message was "could not install the pack".
Measured rather than reasoned: on the 0.1.133 code, installing a pack over an installed one with a
second entry that cannot be created returns an error and the folder is left holding the new file where
the old one was.
Packs are now written beside the pack folder and moved into place only once every file is down, with the
old folder renamed aside first so a failed move puts it back. A file that holds more than one pack no
longer stops at the first failure either: the ones that landed are named, and so are the ones that did
not.
What I have not run: no frame. A pack file that fails partway cannot be produced from the window, and a
successful install looks like any other. The proof is a test that installs a pack, then installs a
broken one over it, and asserts the failure is named, the old file is still there byte for byte, and no
staging folder is left - plus the old-behaviour measurement above.
## 0.1.133
Applying a loadout switched the mods one file at a time and stopped at the first one it could not
rename, with a single line: "could not apply the loadout: ...". Every mod before that file had already
been switched, so the mods folder came back part loadout and part not, and the message read as though
nothing had happened at all.
That is measured rather than reasoned: on the 0.1.132 code, with a first mod that switches and a second
whose rename is refused, the call returns an error and the first mod has already been renamed.
Applying now attempts every mod and names the ones that stayed: "loadout off: 3 mods changed, 1 could
not be switched: z.jar. the folder is part loadout and part not". The loadouts file is also written
whole or not at all now, like the other stores, so a half-written file cannot read back as no loadouts.
What I have not run: no frame. The failure needs a mod file whose rename is refused, which cannot be
produced from the window, and a successful apply looks like any other. The proof is a test that builds
exactly that case - a folder sitting where the .disabled name would go - and asserts one mod switched,
the blocked one is named, and both files are where they should be, plus the old-behaviour measurement
above.
## 0.1.132
Updating mods printed "updated 3" whether or not the old files could be removed. The removal was a
best-effort call whose error was thrown away, so a mods folder that refused the delete - a locked file,
a read-only folder - ended up holding the old jar and the new one under different names, and the only
thing on screen was a success line. Two files for one mod is what makes Minecraft refuse to start, so
the report was wrong at the moment it mattered most.
The update now names what it could not remove: "2 could not be removed and are still in mods:
x-1.0.jar, y-1.0.jar. Two files for one mod is what stops the game from starting, so delete the old one
by hand."
What I have not run: there is no frame and no run against a real mod update. The path needs a live mod
API and a mods folder that refuses a delete, and neither can be produced here. The proof is a test that
puts one old file it can remove, one it cannot, and one whose name did not change, and asserts that
only the stuck one is named. That test calls a function that did not exist before this change, so it
cannot be red against 0.1.131; the old behaviour is in the diff, where the removal was written as a
call whose result was dropped.
## 0.1.131
Restoring a mods snapshot deleted the mods folder and then wrote the snapshot back into it. If that
write stopped partway - a full disk, a permission problem, an entry that cannot be created - the mods
came back half restored and the originals were already gone. It was the one place in the launcher
where a failure could destroy something the person could not get back.
The files are now streamed into a staging folder beside mods, and the swap happens only once every
entry is written: the old folder is renamed aside, the staged copy takes its place, and the old folder
is removed afterwards. A snapshot that fails partway leaves the staging removed and mods exactly as it
was. If a rename fails, the old folder goes back.
That also replaced the pass that read the whole snapshot into memory first, which held a gigabyte for
a large pack to keep a bad zip harmless. Streaming into staging gives the same guarantee without it.
The destructive window was narrower than the first report of this defect claimed, and it is worth
writing down why: the read-first pass already meant a cut or damaged zip failed before anything was
deleted. The exposure was only the write-back after the delete, and that is what this change removes.
What I have not run: no frame. The failure needs a snapshot that cannot be written back, which cannot
be produced from the window, and a successful restore looks like any other restore. The proof is two
tests. The collision test - a snapshot holding `mods/a.jar` and `mods/a.jar/b.jar`, so the write stops
after the first file - is red against 0.1.130: with the old code the folder came back holding the
snapshot's file where the original had been, which is the defect in one line. The cut-zip test cannot
be red against 0.1.130, because the old read-first pass already made a cut zip harmless; it guards the
guarantee the streaming version has to keep, and it would go red if streaming ever lost it. Said
plainly rather than counted as a second proof.
## 0.1.130
Duplicating an instance that ran into a file it could not read failed with a toast and left the
half-made copy on disk. That copy carries a valid instance.cfg, so the next refresh of the list drew it
as a real instance - "held copy" - with a Play button, a few files missing, and nothing on screen
saying it was the wreck of a failed duplicate. The same shape sat in five more places: an import from
Prism, an instance backup, a settings backup, the mods snapshot taken before a mod update, and the
crash bundle export. Each built its folder or zip where the app looks for real results and left it
there when the build stopped partway, so a list offered a backup that would not restore, or a snapshot
that was the only way back from a mod update and would not open.
There is now one rule in one place: build in a hidden staging path beside the destination, move it
into place only once it is whole, remove the staging on any error. `restore_instance` already worked
that way; the rest now use the same helper.
The sweep found twelve places that create something and then fill it. Six are converted to the helper:
duplicate, the Prism import, both backups, the mods snapshot, and the crash bundle. Five were already
safe and are left alone: the restore path (staged), `Instance::save` (write then rename), forge's jar
merge (writes `.part` then renames), the natives cache (removed and rebuilt at every launch, and a
failure stops the launch instead of presenting it), and the server jar (fetched through the downloader,
which verifies and renames). One is named rather than fixed, and it is the worst of them:
`modupdate::restore` deletes the mods folder and then writes the snapshot back into it, so a failed
write leaves the mods half restored with the original already gone. That is the only defect found
tonight that destroys something the person cannot get back, and it gets the next batch, with a swap of
folders rather than a staging path bolted on. If that swap turns out to be large, the safe half lands
first: do not delete anything until the replacement is staged and checked.
The gate caught a fourth instance of the family while this was being written: the download page could
say "the download for X did not finish" with no reason, because the child's last line of stderr was
still in the reader thread when the page settled on its answer. It now waits briefly for the reason.
0.1.129 is in this release too: switching the active account took a name from the list and looked it
up, and when the name was not there it saved an empty active account and moved on instead of refusing.
No caller could reach it, but the function was wrong, so it refuses now and says why.
What I have not run: the frames are one display, and the failure is produced by an unreadable file in a
fixture data dir, not by a real damaged mod folder. The fixes are covered by tests that make the copy
and the zip fail the same way and assert nothing is left - those tests call cleanup that did not exist
before this change, so they cannot be run against the old build; the evidence the old build was wrong
is the frame from the shipped 0.1.128 showing the failed duplicate and the half-copy in the list. The
backup, snapshot and bundle halves are proved by their tests only: they cannot be photographed without
a broken folder, and their lists are not in the frames. The account-switch refusal has no picture at
all, because that path cannot be reached from the window; its proof is a test and the call-site
reading.
## 0.1.129
Switching the active account took a name from the accounts list and looked it up. When the name was
not in the list it did not refuse: it saved an empty active account and moved on, so the launcher
would have ended up with no active profile and nothing on screen saying why. The page only ever passed
a name it had just drawn, so nothing could reach that path today - which is a fact about today's
callers, not a property of the function, and the next caller would have walked into it.
The lookup now goes through the account list's own resolver, which answers with an error when the name
matches nothing, and the page says "could not switch account: ..." instead of moving the selection.
What I have not run: there is no picture for this one. The path cannot be reached from the window, so
there is no before and no after to photograph. The proof is a test that switches to a name the list
does not carry, asserts the refusal, and asserts the active account did not move, plus the reading of
the one call site. That is stated rather than dressed up with a picture of an unrelated screen.
## 0.1.128
Adding an offline profile cleared the name box whether or not the profile was added. A name the
launcher refuses - under three characters, over sixteen, a space, an accent, or one that already
exists - came back as a toast saying what was wrong, with the box already empty, so the name had to be
typed again. The new-instance sheet had the worse version of the same fault: it stepped forward to the
next page on a profile that was never added, and the person found out later, when the instance had no
account.
The page now asks the add whether it worked. The box keeps what was typed when it did not, and the
sheet stays on its step with the sentence under it.
What I have not run: the frames are one display and they cover the accounts page only. The sheet's step
is the same return value and is covered by reading the call site, not by a picture. No account was
signed in; both frames are offline profiles in a fixture data dir.
## 0.1.127
The settings page's number rows kept the number you typed while the app saved a different one. Each
row clamps before saving - downloads at once to 1 to 32, the smallest memory to between 128 MB and the
largest, the largest to at least 512 MB - and nothing put the clamped number back into the box. Typing
0 and pressing save left the box reading 0, the toast saying "saved", and the file on disk saying
download_concurrency = 1: the page and the app disagreed about the setting until the next restart, when
the box quietly read 1 with no word about why it changed.
A save now puts the saved number in the box, and when that is not what was typed the toast names the
range and the number: "downloads at once is 1 to 32, saved 1".
The same rule now runs on load. Nothing clamped what was stored, so a settings file edited by hand or
written by an older build could hold 0 and hand 0 to the downloader while the box showed 0. A stored
number its own row will not hold is brought into range at startup, written back, and said out loud
once: "downloads at once was stored as 0, and the row keeps 1 to 32, so it is 1 now".
What I have not run: the round-trip test is new and calls a function that did not exist before this
change, so it cannot be run against the old build; the evidence that the old build was wrong is a frame
from the shipped 0.1.126 and the settings file it wrote. The frames are one display. Only the downloads
row was driven in a window; the two memory rows go through the same function and the same tests.
## 0.1.126
The server page's newest button did not fetch anything. The page read the version list cached when it
opened, kept the newest release from that list, and the button copied it into the version field. On a
machine whose cache was written months ago, pressing newest handed back a release that had been newest
back then, and the only thing on screen that said so was the line under the notes: "newest release in
your cached version list". The button's own name promised the current one.
The press now fetches the list. The button says "fetching" and is disabled while it does, so a second
press cannot start a second fetch. A good fetch sets the newest value and the version field and says
"the list was refreshed: newest release is X." A failed fetch says the newest here is still the cached
one, names it, and names the date that list was written, taken from the cache file itself; with no
cached list at all it says there is no newest to offer and to type a version.
Pressing newest also closes the version suggestion list when one is open. The list held the matches for whatever was last typed, and the press put a version in the field that nobody typed, so the page could show two different newest releases at once, one in the field and an older one in the list under it.
What I have not run: the failed-fetch branch has a test and the same shape as the sheet's, which was
driven against a dead proxy, but this page's own failure sentence is not photographed. The frames are
one display. No server was set up or started; the page in both frames is the set-up form with the
fixture's server folder.
## 0.1.125
The new-instance sheet took any well formed version string, including one no release ever had, and
nothing said so: the instance appeared real, play and download files both offered, and the mistake
only surfaced two presses later. The sheet now checks the version list it has cached as create is
pressed. A version the list does not carry holds create and keeps both fields, and says which version,
which list, and the date that list was written, with two ways out: refresh the list, or use the version
anyway.
Refresh says it is fetching while it fetches and holds create until it answers, because the sheet is
mid-answer rather than because the version is bad. A refresh that fails says so in the note's place and
leaves the anyway control working. A refresh that succeeds either clears the note because the version
is now in the list, or brings the note back carrying the new date. With no cached list at all, nothing
is refused: create behaves as it always did.
The instance page says the same thing in the same words, so the two screens agree. Play refuses on a
version the list does not carry before the launch prepares anything, rather than letting the launch
work and fail, and download files reports the same fact instead of the backend's bare "version not
found". The page's line stays where it is while dialogs open over it, and it clears the moment the
version is changed to one the list carries: a standing failure that survives the fix tells the person a
fault that is no longer true. The play button stays enabled and refuses by sentence, which is how this
page reports every refusal.
What I have not run: a real network outage. The failed-refresh frame is a fetch pointed at a dead local
proxy, which is a real failed fetch and a real sentence, but not a pulled cable. No real version was
downloaded in these frames; the instances in them are on a version no release has, which is the point.
The Windows path is unrun: the sheet, the page and every frame here are Linux, and the cached-list
check reads a file on disk, so nothing platform-specific is exercised.
## 0.1.124
The server page only asked whether the port answers. A server that has started but has not opened its
port yet holds the world and answers nothing, so the page stayed quiet and offered start, and the
press died on the world lock with no sentence on the page explaining it.
The page now names that server: a server for the chosen name is using this world right now but is not
answering on its port yet, so it is still starting or it is running where this window cannot see it.
Start is not disabled. Pressing it while a server holds the world refuses with its own sentence,
start refused: a server for that name is already using this world, so it holds the world lock, and
nothing is spawned. The line is re-probed while the page is open, so when the server stops the
sentence goes away on its own and start works again.
The world lock is read on Linux from the lock file being held open by a process, and only looked at,
never taken: taking it, even for an instant, is the one thing that could make a real server fail to
start. Where the platform cannot say, the page stays quiet and the server's own words are what gets
repeated: a start that fails on the world lock now says a server is already using this world instead
of a bare failure line.
What I have not run: a real Minecraft server, on any platform. Both frames are a fixture with a held
world/session.lock and nothing listening on the port. The Windows path is the failure-text half, which
is tested as text and not run on Windows, so what a Windows start says after a world-lock failure is
unproven by anything but that test.

## 0.1.123
The version in the rail's bottom corner had no width of its own, so a long one printed straight over
the footer: a dev build reads "v0.1.122-dev+fc74e0d-dirty" and at 760 px it ran into "account: Koko"
with no gap between them. It now elides inside the rail, so the footer always starts where the rail
ends, whatever the version string is.
What I have not run: a version long enough to elide at a width wider than 760, where the rail is the
same 180 px and the footer has more room than it needs.

## 0.1.122
The window opened at the size the layout is designed for, 980x640, whatever the display was. On a
screen narrower than that the right side of the first screen was off the display: on an 820 px screen
the filter box was cut and the new instance button sat past the edge, with no way to reach it.
The first size is now the smaller of 980x640 and the display, so the whole first screen is on screen.
What I have not run: a display narrower than the window's 760 px minimum width, where the window
still cannot fit, and a display that changes while the window is open.

## 0.1.121
The port line on the server page sat at the end of the form, below the fold at 760 px: typing a name
whose port something else already holds showed the line half cut at the window edge, so the one
sentence that said start would fail was the sentence out of sight. The page now moves to it, just far
enough to show it whole, so the buttons stay in view above it.
Only a pick, a press or an edit of the name moves the page. Arriving on the page, or a job finishing,
refreshes it and leaves the place a person scrolled to alone.
Proved with a name on port 25565 held by a server this window did not start: before, the line was cut
at the bottom edge; after typing, the page moved 62 px and the line reads to "the port." with the
buttons still above it. Arriving on the page again did not move it.
What I have not run: a job finishing while the page is scrolled somewhere the person chose, the line
in the narrow (under 900 px) layout, and a pick that both shows the line and overflows the page, which
did not come up because picking a server clears the hint that makes the page that tall.

## 0.1.120
The bedrock import field asked for "path to your .apk" and showed "path to your .a...", because the hint
is longer than the box and the box ends in an ellipsis: the one word that said what to type was the part
that got cut. It reads "path to .apk" now, which fits.
What I have not run: the hint at widths other than 760 px, where the field is at its narrowest, and the
import itself, which this does not touch.

## 0.1.119
0.1.118 added a line to the server page for a server that is already answering, and the line never
appeared: the probe ran when the page refreshed, which happens before a server is chosen, and not when
one is picked. It runs on the pick now. The wording is narrower than it was as well: the page names the
port and says something is answering on it, which is what the check can see, instead of claiming that
the server it names is the one running. Two servers left on the same port would have made the old
sentence false.
Proved with a Paper server started from a shell on port 25571 and a second server left stopped: the
running one shows "port 25571, which alpha is set to use, is already answering. this window did not
start that server, so it cannot stop it: stop it where it was started. start here would fail on the
port." The stopped one shows no line, and the same start button it had before.
What I have not run: the line from a released binary (the frame is a tree build, footer
v0.1.118-dev+947b77c), and a server that is up but has not opened its port yet, which is still
generating its world and reads as not up. Still unproven from earlier: a bedrock pads tab with a
controller (no js device on this machine), geyser on a server the window itself started, and a Bedrock
client connecting on 19132.

## 0.1.118
Correction: this release does not have that line. The probe ran when the page refreshed, which
happens before a server is picked, so picking one never probed it. 0.1.119 is the release that
does it. The binary is unchanged; this note is wrong for it and says so.
The server page only knew about a server it had started itself. A server started from a terminal looked
stopped: the page offered start, and the press died on the world lock with nothing on the page to explain
it. The page now checks the port the server's own server.properties names (25565 when there is none) and,
when something is answering there, says so under the buttons and says it again if start is pressed: this
window did not start it, so stop it where it was started. The button stays where it is; it is the line
that changes, because a hidden button would leave the same dead end with less to read.
The check reads the port from server.properties and opens a TCP connection to 127.0.0.1 on it with a
250 ms limit, so a firewall or a slow accept cannot hang the page. Three tests cover it: the port comes
from the file, a listener on that port reads as up, and a port nothing is on reads as not up.
What I have not run: the line on the page is checked against a running server only after this release
builds, and only on this machine. A server that is up but not answering on TCP (still generating its
world) reads as not up, and a firewall that drops the local connection would do the same. Still unproven
from earlier: a bedrock pads tab with a controller (no js device on this machine), geyser on a server the
window itself started, and a Bedrock client connecting on 19132.

## 0.1.117
The java page kept "the version is a number, like 21" under the version field after a valid number had
been typed into it: nothing cleared the line when the text changed, so it sat there contradicting the
field until install was pressed again. It clears as soon as the field changes now.
The install itself was checked on this machine from the released 0.1.116: pressing install with 25 showed
"installing..." with the button disabled, and about ten seconds later the row "temurin-25, unused,
200.1 MB" and the line "installed temurin 25".
What I have not run: the clear is a window-side change with no unit test over it, so it is proved by a
frame of the java page at 760 px only. Still unproven from earlier: a bedrock pads tab with a controller
(this machine has no js device), geyser on a server the window itself started, and a Bedrock client
connecting on 19132.

## 0.1.116
Pressing geyser on a Paper server that was already running left the window saying only "kokomc did not
start the server or open any port", because the last line of the geyser result is the whole answer the
window shows. That line now says the plugins are in plugins/, that the server needs a restart to load
them, and that Bedrock players connect on UDP 19132. The part that is true, that kokomc opened no port,
stays.
Checked against a real Paper server, 1.21.1 build 133, with the server process already running: the
button put Geyser-Spigot.jar (54,188,563 bytes) and floodgate-spigot.jar (11,561,378 bytes) into
plugins/, and the window showed the new line. Both jars are hash-checked against the SHA-256 the Geyser
API publishes as they download, so a corrupt or swapped file fails instead of landing.
What I have not run: geyser on a server the window started itself (this one was started from the command
line), a Bedrock client actually connecting on 19132, and the bedrock pads tab with a controller
attached (this machine has no js device and no uinput module, so the pad path is unit-tested only).

## 0.1.115
A confirmation box used the same fill, the same 1 px border and the same radius as a button, and in the
light theme its fill is darker than the page rather than lighter, so a message read as a filled button
sitting in the middle of the settings page. It carries a 3 px accent bar on its left edge now, a shape
no button in this app has, in either theme, and the text starts 4 px further right to clear it.
The fill and the border were proved to be the button's before the change, by sampling the captured
pixels and matching them to the token values: the page is #f5f5f4 and the box #ecebe9 in the light
theme, which are Tokens.surface and Tokens.surface2, and the box is #242423 in the dark theme, the same
token. The capture path is not a guess: those are the exact token values, in the exact places the
source says they go.
What I have not run: the confirmation is checked on the settings page at 760 px in both themes, not on
other pages or at other widths, and the light theme is otherwise unaudited. Still unproven from
earlier: geyser pressed on a running Paper server, the Java install's in-progress state, and a bedrock
pads tab with a controller.

## 0.1.114
The about page's title carried the version, and beside the logo it stopped fitting well before the
smallest window: at 980 px it read "kokomc 0.1.112-dirty", and from 941 px down the version was cut to
"kokomc 0.1.11..." and at 860 px to "kokomc 0.1...", where the logo is still the large one. The version
has its own line under the title now, at every width, so the title is never cut and nothing about the
line depends on how long the version string happens to be.
Measured at 980, 941, 900, 820 and 760 px on the built tree: the title reads "kokomc" and the version
sits whole under it at all five.
What I have not run: the about page is checked at those five widths only. The light theme is framed but
not audited: in light the settings page's save confirmation is a grey box that reads like a button,
which is the next thing to look at. Still unproven from earlier: geyser pressed on a running Paper
server, the Java install's in-progress state, and a bedrock pads tab with a controller.

## 0.1.113
The row that renames an instance said "rename and memory" on a bedrock instance, which has no memory
field: the field was conditional on the edition and the heading was not. The heading follows the same
condition now, at every width.
Below 900 px that row puts the name on one line and the rest on the next. On a bedrock instance the
rest was a save button alone in the line, so it took the whole line: 518 px wide at 760 px. The row
now ends with a spacer before the save, so the button keeps its own width and sits on the column edge.
A java instance had the same fault in a smaller form - its save started right after the MB label and
was 200 px wide - so it is fixed by the same line.
Measured at 760 px and at 980 px on both editions, before on the 0.1.112 binary and after on the built
tree: at 980 px nothing moved, the bedrock save still runs 880 to 943 and the java save 882 to 943; at
760 px both saves now run 660 to 723, 63 px wide, where bedrock had 518 px and java 200 px.
The switch between the two layouts is checked either side of it: at 899 px the name takes the row and
the save sits under it, 799 to 862, and at 901 px they share a line, the name to 792 and the save 801
to 864. The button is 63 px wide on both sides of the switch.
What I have not run: the row is checked at 760, 899, 901 and 980 px, and the bedrock page's other tabs
are still unframed. Still unproven from earlier: geyser pressed on a running Paper server, the Java
install's in-progress state, a bedrock pads tab with a controller, and the light theme.

## 0.1.112
0.1.111 said the memory row splits its slack between its two number fields in one column. It did not.
At 760 px the two fields are still 56 px and 195 px, the same as 0.1.110 to the pixel, because a
`width:` binding on a field wins over `horizontal-stretch`: the stretch flag never had a say, so the
second field took the whole slack. Both fields now carry `preferred-width` and can grow.
Measured at 760 px: the two fields are 125 px each, and the save button is unchanged at 71 px ending
on the column edge at 723 px.
The two-column page is unchanged: at 980 px the same row has the same six edges as 0.1.111, fields of
55 px and 59 px and the save 71 px wide.
What I have not run: the memory row is checked at 760 px and at 980 px, not at every width between,
and the bedrock instance page's rename row still has not been framed. Still unproven from earlier:
geyser pressed on a running Paper server, the Java install's in-progress state, a bedrock pads tab with
a controller, and the light theme.

## 0.1.111
In the one-column settings page a row is the width of the page, so the slack that a two-column row
never has all went into one field: the memory row's second box was 217 px for a four-digit number.
That row now splits the slack between its two number fields when the page is in one column, and keeps
the wide second field when it is in two. The four saves still end on one edge at 760 px, which was the
thing to check after narrowing a field: narrowing one hands width to whatever is beside it.
The gate's disk reserve now measures the directory the build writes to instead of the source tree. It
was written when the build output sat inside the tree; since the output can be pointed elsewhere with
CARGO_TARGET_DIR, a reserve against the tree refuses builds that would have been fine. Same numbers,
measured in the place they describe.
What I have not run: the compact memory row is checked at 760 px only; the bedrock instance page's
rename row still has not been framed. Still unproven from earlier: geyser pressed on a running Paper
server, the Java install's in-progress state, a bedrock pads tab with a controller, and the light theme.

## 0.1.110
The server page's three labels - name, minecraft version, kind - sat hard against the left of their
cell while every other page right-aligns its labels against the field they belong to, so the page read
as a different form from the rest. They are right-aligned now. The cell stays 120 px rather than the
132 the other pages use, because the server page shares its width with the notes panel and a wider
label cell would push the rows into it.
The narrow settings page is checked this time rather than assumed: at 780 px the page is one column,
and the four saves there - memory, downloads, curseforge, microsoft - all end on the same edge.
What I have not run: the narrow page was checked at 780 px only, not at the 760 px minimum, and the
bedrock instance page shares the rename row with the java page and was not framed. Still unproven from
earlier: geyser pressed on a running Paper server, the Java install's in-progress state, a bedrock pads
tab with a controller, and the light theme.

## 0.1.109
The settings page's save buttons did not end on one edge. Two rows were right and two were wrong in
opposite directions: the memory row's two number fields were fixed-width with a spacer after them, so
the row ran 20 px past the column and its save with it, and the downloads row had the same shape but
its save sat short of the edge with a gap after it. A row now gives its field the width the row has
left over and lets the button follow it, which is what the curseforge and microsoft rows already did.
The two rows whose control is a group of tabs - jvm preset and on game launch - were what set the
column's width in the first place, so their label cell is its own measure, 112 px rather than the full
132, and the column now fits the page. The java page's install row had the same fixed-field-and-spacer
shape and got the same fix.
Measured after the change, with the button's right border followed by the page background as the edge:
the four settings saves, the java install, and the instances save, play and sync options all end at the
same x. The server page is different on purpose - its form column ends where the notes panel starts -
and its rows end on that column's edge.
What I have not run: the settings page has not been checked at the narrow width, where it switches to
one column, and the server page's labels are still left-aligned while every other page's sit in a
right-aligned label column - that is the next piece of this work, not something this release claims.
Still unproven from earlier: geyser pressed on a running Paper server, the Java install's in-progress
state, a bedrock pads tab with a controller, and the light theme.

## 0.1.108
The continue-on-error question is answered, and the answer is no. 0.1.107's run had its macOS build
cancelled for want of a runner with the flag set, the retry job and the summary both green, and the run
still concluded failure. So the flag comes out and the trigger change stays: a missed macOS runner
costs a red run, and the two things that say what happened are the summary line, which names the
cancelled job and the absent asset, and the release page, which says the build is pending with no date.
The retry job also asks the release page again before each sample it sends. On 0.1.107 the pair arrived
at 01:38 and the third sample went out at 01:40, so one sample was spent on a release that already had
what it was asking for. A sample takes up to fifteen minutes to give up, and the page can change in
that time.
What I have not run: this release is pipeline only, and the check to look for is the retry job's log -
it should stop with "the release carries a macOS asset now: no more samples" rather than sending a
third one after the pair lands. The other direction, a run where the pair is already on the page when
the retry starts, is still unproven: 0.1.106 and 0.1.107 both had no pair at that moment. Still
unproven from earlier: the settings and server form geometry (before-numbers in PROGRESS.md), geyser
pressed on a running Paper server, the Java install's in-progress state, a bedrock pads tab with a
controller, and the light theme.

## 0.1.107
The retry job could ask for macOS samples on a release that already had the pair. It started as soon as
the macOS build finished and then waited for the release page to appear, so it could look at the page
in the seconds between the release being created and the macOS asset being uploaded: on 0.1.106 the
page appeared at 23:55:48 and the pair landed at 23:56:23. It now waits for the job that uploads the
asset as well as for the build, so the page it reads is finished. That matters more than it looks,
because those samples are the scarce macOS runner minutes the whole retry exists to spend carefully.
What I have not run: this release is pipeline only, and its proof is the next tag run that has a
macOS build - the retry job should reach the page after the pair is on it and say there is nothing to
ask for, rather than dispatching. Still unproven from earlier: the continue-on-error hypothesis for a
capacity-cancelled build (0.1.106's run got a runner, so the experiment did not run), the settings and
server form geometry (before-numbers in PROGRESS.md), geyser pressed on a running Paper server, the
Java install's in-progress state, a bedrock pads tab with a controller, and the light theme.

## 0.1.106
The retry job's trigger was the last place that read the macOS job's conclusion. It now asks the
release page whether the pair is there, which is the same question the run summary and the page
sentence already ask, so a capacity miss and a build defect no longer look the same from there.
With nothing reading that conclusion, build-macos carries continue-on-error, and the run is meant to
stay green when GitHub hands out no macOS runner. That flag is a hypothesis under test rather than a
settled decision: a capacity cancellation cannot be triggered on demand, so the next real miss is the
experiment. If that run is green the flag stays; if it is still red the flag comes out and the trigger
change stays, and the honest answer is that the run conclusion cannot be moved.
What I have not run: this release is pipeline only, and the flag's effect is unproven until a tag run
actually misses a macOS runner - which is what its notes say it is waiting for. Still unproven from
earlier: the settings and server form geometry (before-numbers in PROGRESS.md), geyser pressed on a
running Paper server, the Java install's in-progress state, a bedrock pads tab with a controller, and
the light theme.

## 0.1.105
Two places decided things about the macOS asset without looking at the asset. The release page said
nothing at all when the pair was missing, which reads as nothing being missing; and the run summary
decided the pair existed from the retry job's conclusion, which is success when that job dispatches
samples, not when one of them builds anything - so 0.1.104's own run would have reported a pair that
was not on the page. Both now read the release's own asset list. Present means the page says the build
joined the release; absent means it says the build is pending with no date on it. One script writes
that sentence for the tag run, for the macOS asset job and for a later sample that lands, so a rerun
cannot leave both sentences behind, and the verdict can no longer disagree with the page.
The verdict also fails closed: a caller that does not pass the asset list gets a red with a sentence
saying why, instead of a guess from job words.
What I have not run: this release is pipeline only and its proof is its own tag run's log and release
page - with macOS capacity still short, the page should carry the pending sentence and the summary
should say the asset is absent while staying green. Still unproven from earlier: the settings and
server form geometry (the before-numbers are in PROGRESS.md), geyser pressed on a running Paper server,
the Java install's in-progress state, a bedrock pads tab with a controller, and the light theme.

## 0.1.104
0.1.103's run was red for a reason that has nothing to do with any build: its run-summary job called a
script it had never checked out, so the step died with exit 127 after every build had already passed.
The job now checks the tree out, and a new check reads the workflows and fails when a file they name is
missing, or when a job runs one without checking the tree out - so this class is caught before the push
rather than by a red tag. That is the gap a fixture suite cannot cover: the logic was proved and the
wiring was never proved at all.
The macOS verdict moved into one script called by both the run summary and the retry job. Two places
computing the same verdict from the same words drift, and the day they disagree is a red run nobody can
explain.
An earlier reading of this called the retry job's fault a run-conclusion mistake. It read job
conclusions all along, and a capacity miss reports its job as cancelled, so what was wrong was the
duplication and not what the retry job read.
The order inside it changed too. Success is asked first: a build that succeeded proves this commit
builds on macOS, and a later sample failing on the same commit is a flaky run or a different runner
image, neither of which should colour a release whose macOS asset exists. Only when nothing succeeded
does a failure mean a defect, and a set of samples that all missed for capacity stays green with the
absent asset named. The samples' job conclusions are what get read, not their runs': a job no runner
ever acquired makes its run conclude failure while nothing was built, which is what happened to
0.1.102's second and third samples.
The "every job succeeded or was skipped" line is gone. It printed before the step that then failed, and
a log that says a thing succeeded and then says it did not is worse than a log that says nothing: the
reader who stops at the first line believes the wrong one.
What I have not run: this release is pipeline only, so its proof is the next tag run's log - and for
this fix specifically, that the run-summary step prints a verdict line instead of exiting 127. Still
unproven from earlier: the absent-macOS-asset path end to end, geyser pressed on a running Paper
server, the Java install's in-progress state, a bedrock pads tab with a controller, and the light theme.

## 0.1.103
The macOS verdict in the release summary was broken in a way that looked like a working check: it read
a job's result with `.build-macos.result`, and a hyphenated key is a jq syntax error, so the comparison
never ran and every tag run went red whatever the builds did. 0.1.102's tag run was red for that reason
alone while the release itself published normally, which makes it a red that teaches people to ignore
the column. The verdict is now a script with its own tests: nine cases, one per word a job can come
back with, and they run in a second instead of waiting for a macOS runner to be denied.
One of those words was new to us. A job cancelled before it ever got a runner reports "abandoned", not
"cancelled": that is what the capacity-missed macOS job said on run 52359062384. A check that knew only
"cancelled" would have called the exact case it exists for a defect on macOS, so both words are handled,
and a word nobody has taught the script colours the run red rather than passing quietly.
What I have not run: this release changes the release pipeline, so its proof is the next tag run's own
log - if the macOS build is missed again the run should stay green and say which of the two happened,
and if a macOS build runs and fails the run should be red. The settings and server form geometry is not
in this release: measuring it showed the settings page's body is 28 pixels wider than the other pages'
and that its rows pin their buttons only where the row carries a trailing spacer, so it needs a layout
change rather than a number. Still unproven from earlier: geyser pressed on a running Paper server, the
Java install's in-progress state, a bedrock pads tab with a controller, and the light theme.

## 0.1.102
A release run that missed its macOS build went red even though everything that mattered passed: the
macOS job never got a runner, so it was cancelled, and a cancelled job colours the whole run. That cost
a green run about half the time for an artifact the page already says is pending. The run summary now
tells the two apart. A cancelled macOS job costs a line; a macOS job that ran and failed still fails
the run, because a green run through a real macOS compile error would be a check that cannot fail.
The job that asks for a macOS build now reacts to the release itself - if the page carries no macOS
asset - rather than to a job's conclusion, and it asks three times twenty minutes apart instead of
twice a minute apart. Clustered attempts sample one window: 0.1.100's two were dispatched sixty seconds
apart and both were cancelled at exactly fifteen minutes. It also reads why the last attempt missed and
will not spend the attempts on a build that ran and failed, because those attempts are for capacity,
not for defects.
What I have not run: this release changes the release pipeline, so its proof is the next tag run's own
log rather than a frame - if the macOS build is missed again the run should stay green and say so, and
if it is broken the run should be red. The settings column work (one shared row, one right edge) is
the next release. Still unproven from earlier: geyser pressed on a running Paper server, the Java
install's in-progress state, a bedrock pads tab with a controller, and the light theme.

## 0.1.101
On the settings page the heading "new instances" sat on the same line as the dark theme toggle, with
nothing between them but horizontal space, so at a glance the pair read as one row: a toggle and a
note about it. The heading now has air above it and starts below the first toggle's line, so the
nearest thing to it is the block it names.
Two changes to the release pipeline, both from 0.1.100. Its flatpak job sat for thirty-five minutes on
the flathub install step that takes about a minute on a good day, and the release job waits on that
job, so one mirror's bad afternoon held the release. That job now has a twenty minute timeout.
macOS: the job that asks for a macOS build when the tag run got no runner used to wait for the release
job as well, which meant a stuck packaging job also stranded the macOS pair - two unrelated problems
becoming one. It now waits only on the macOS build it reacts to, and waits for the release page to
exist itself before asking.
What I have not run: the settings heading is checked in a dev build frame, not yet in the released
binary; the light theme, whose colours come from tokens rather than from a frame; geyser pressed on a
running Paper server, where my presses landed on coordinates the page had already moved out from
under; and the Java install's in-progress state.

## 0.1.100
set up writes the server jar and the version into the folder of the server that already has the name in
the field. With a server set up on 1.21.8 and the page filling the version field with 26.4.1, pressing
set up therefore replaced that server in place: same folder, same world, a version file rewritten, and
a world 26.4.1 has opened cannot be opened by 1.21.8 again. The page said none of it.
The rule now lives in the command. kokomc local-server setup refuses to replace a server that is
already on another version unless it is passed --replace, so a script or any other caller gets the
same refusal instead of only the page being careful. The page follows that rule: set up is muted when
the name in the field already has a server on a different version, and the line says what pressing it
would do, that the world cannot go back, and the two ways out - another name for a second server, or
the old version back in the field. Setting up the same version again is a repair, and stays live.
The notes column now says only what is true, "newest release in your cached version list: 26.4.1." or
"no version list cached yet.", and the line under the buttons carries the action. The instruction in
the notes was the same advice twice in one screen, and it went stale the moment the field held that
version.
What I have not run: the replacement refusal pressed by hand on a released binary - the rule and the
page state are both tested, but the frame of the muted button with the warning under it is not taken
yet; the light theme, whose colours come from tokens rather than from a frame; geyser pressed on a
running Paper server, where my presses landed on coordinates the page had already moved out from
under; and the Java install's in-progress state.

## 0.1.99
0.1.98 fixed the line above the server buttons and left the button itself saying something else.
With the EULA ticked and the version field empty, set up was still pressable, the line said it needed
a version, and pressing it raised the "enter a Minecraft version" toast: the same fault the line was
fixed to remove, one element to the right. set up is now muted until it has both the version and the
EULA, so the button and the line agree about what is missing.
The enabled state of set up, geyser and start now comes from the same Rust the line comes from, so
the two cannot drift apart, and a test walks every state asserting they agree: a muted button is
always the one the line names, and the line never names a step whose button is already live.
The three things 0.1.98 left unproven are now proved on its released binary: the version field fills
itself with 26.4.1 from the cached list and the notes read "newest release in your cached version
list: 26.4.1." with nothing to press; with the field cleared the notes and the line both offer newest
and name 26.4.1; and pressing set up with the EULA ticked and no version raised the toast that
0.1.99 turns into a muted button.
What I have not run: the light theme, whose colours come from tokens rather than from a frame; geyser
pressed on a running Paper server, where my presses landed on coordinates the page had already moved
out from under; and the Java install's in-progress state.

## 0.1.98
Two notes on the server page in one day told you to do something the page had already done: "type a
version such as 1.21.8" beside a field that held one, then "press newest to use it" about the version
the page had just filled in itself. Fixing them one at a time was treating the symptom, so this
release sweeps the app for the shape: a line that names a step without first checking whether it is
already done. The line under the server buttons was the last of them. With an empty version field it
now names that gate, because set up checks the version before it checks the EULA and pressing it
there only raised "enter a Minecraft version"; it offers newest only when the field is empty and
newest has something to pick from; and "nothing set up yet" stops asking you to pick a version the
page has already picked.
A test now holds those lines to the state they appear in: for every combination of running, EULA,
server present, kind, version and cached newest, a line may only name a step that is still missing.
The next batch cannot quietly write another one.
0.1.97's macOS pair is still not on its page. The retry sweep asked twice and got no runner either
time, so this release's tag run asks for two macOS attempts itself, in one job, instead of relying on
someone re-dispatching it later.
What I have not run: the light theme, whose colours come from tokens rather than from a frame;
geyser pressed on a running Paper server, where my presses landed on coordinates the page had
already moved out from under; and the Java install's in-progress state.

## 0.1.97
A correction to the 0.1.96 notes: 0.1.95's macOS build did land, at 08:51Z, twenty minutes before those
notes were written. The retry sweep delivered it, and the line saying the release went out without one
was already stale when it was written.
The local server page fills the version field with the newest release from the cached version list when
the field is empty, and then the notes column told you to press newest to use the version it had just
put there. With the field already holding it the line now states it and asks nothing; the instruction
stays for the case it was written for, where the field holds something else.
What I have not run: the light theme, whose colours come from tokens rather than from a frame; and
geyser pressed on a running Paper server, where my two presses landed on coordinates the page had
already moved out from under, so that button is unproven rather than broken.

## 0.1.96
The local server page's notes column told you to "type a version such as 1.21.8" while 1.21.8 was
already in the field and the server it belonged to was running. A line that asks for what you have
already given teaches you to stop reading the column, and that column is where the page explains
itself. What it says about the version list now depends on whether a version is set: with none, it
still says how to get the list; with one, it says only that the list is not cached, so newest has
nothing to pick from.
0.1.95 went out without a macOS build: its build-macos job queued for sixteen minutes without a
runner and was cancelled as the release published, so the page carried thirteen assets instead of
fifteen. The delayed sweep gets one attempt at it, an hour after publish, and that is the only one.
What I have not run: the light theme, whose colours come from tokens rather than from a frame; and
this note on a window narrow enough for the two-column server page to fold into one, where the same
component is used with the version field beside it.

## 0.1.95
The content browser drew each hit's title and its download count as one elided line, so a long name
took the count down with it: Technic's Cobbleverse pack read "7.7M dow..." where every other row read
a whole number. The two are now separate elements on the same line, and only the title gives way, so
the count is always whole.
What I have not run: the light theme, whose colours come from tokens rather than from a frame; and a
window narrow enough to leave the title no room, where the count should still hold and the title
elide to nothing.

## 0.1.94
A page jump from the palette landed on the page with whatever sheet was open still sitting on top of
it, so "go to settings" with the new-instance form open showed a settings page hidden behind the
form, and Escape then took the form away instead of the page. A page jump now shuts the sheets and
the details pane before it switches.
What I have not run: the light theme, whose colours still come from the same tokens rather than from
a frame; and a jump taken from the content browser, which goes through the same close and the same
test.

## 0.1.93
The content browser stopped at its first ten hits: a search that matched thousands showed ten rows
and a count, with nothing on screen saying the list went on. "more" asks for the next ten and
appends them to the same list, and it goes quiet once a page comes back short, which is how the
sheet knows it reached the end. `mods search` grew `--limit` and `--offset` for it, so a script can
walk the same pages.
What I have not run: the end of a list, where a page comes back short and the button goes quiet,
because every page here came back full; and the light theme.

## 0.1.92

The delayed macOS sweep reads the release, not a field that does not exist.

- **Its first live run failed before it decided anything.** 0.1.91 shipped a half-hourly sweep that asks for one
  more macOS attempt an hour after a release publishes. The first real run died on `gh release list --json
  assets` with "Unknown JSON field: assets", so the sweep had never looked at a single release. It now lists
  tags and publish times, and asks each release itself for its assets, which is where the asset names live.
- Nothing else about the decision changed: published an hour to six hours ago, no macOS asset on the page,
  exactly one attempt for that tag, nothing still queued or running, and one ask per tag.

Proven by the live run: the sweep was dispatched by hand once to test it (that is this workflow, not the macos
workflow) and its log shows the failure above, which is what this release fixes; and by the decision test,
still fifteen cases, now written against the two calls the script really makes.

What I have not run: a sweep that finds an eligible release whose dispatched attempt then gets a runner, so the
healing itself is still unproven. 0.1.90 keeps its 13 assets until that happens.

## 0.1.91

A refused macOS runner gets one more try, an hour later.

- **Nothing asked again after the tag run's own attempt.** When no macOS runner was handed out, the tag run
  published without the pair and asked for one attempt straight away; if that attempt was cancelled too, the
  release kept the gap for good. 0.1.90 is such a release: build-macos was cancelled, the retry's dispatched
  run was cancelled before it ran a single step, and the page still carries 13 assets.
- **A half-hourly sweep asks once more, and only once.** It looks at releases published in the last six hours
  that carry no macOS asset, and for each one counts the macos attempts that already exist for its tag: at
  exactly one it asks for a second, at two or more it leaves it alone, and while an attempt is still queued or
  running it waits. The macos workflow attaches the pair to the release page itself, so a second attempt that
  gets a runner heals the release without anyone watching. Releases older than six hours are not touched.

Proven by the decision test (scripts/macos-later-test.sh, fifteen cases on a stub gh): an eligible tag asks for
one more attempt, a tag whose page already carries the asset does not, a tag with two attempts does not, a tag
with an attempt still queued waits, a release twenty minutes old is too soon, one nine hours old is left alone,
a real run dispatches once per tag, and a missing repository is refused rather than silently doing nothing.

What I have not run: a live tag whose runner is refused twice, so the sweep is proven by the test rather than
by a real cancellation; and the scheduled workflow has not fired yet, because it arrives with this release.

## 0.1.90

A failed launch says why, in full.

- **The reason was cut to 26 characters.** A launch that failed leaves one line on the activity page, and that
  line was measured against the 180px detail column it shared with the counts: 26 characters, with the front
  cut off. A reason that began "error: no account yet. Sign in with kokomc login, or play without one" came out
  as "...01; check it or clear it)", a sentence with its subject gone, and that line is the only record of a
  failed launch once the window has been closed and opened again.
- **The reason now gets a line of its own, with both ends kept.** A crashed row puts the reason under the row,
  wrapped, the way a failed import already does. The cut behind it moved from 26 characters to 120, which is
  what two wrapped lines hold at 760 wide, and it keeps the head and the tail with an ellipsis between them
  instead of throwing the head away: the head names the problem, the tail says what to do about it. The row
  itself keeps the counts and the file name its column was sized for.

Proven by hand and pictured, on a tree build (footer v0.1.90-dirty, not a release number): the activity page
with a crashed launch, whose reason now reads "error: no account yet. Sign in with `kokomc login`, or play...a
proxy is set: http://127.0.0.1:8801; check it or clear it)" across two lines under the row.

What I have not run: the dark theme, so its colours come from the same tokens rather than from a frame; and a
download row that is still running, which keeps the single line this change leaves alone.

## 0.1.89

An armed delete says what it would take.

- **The confirm named the worlds but not how many, and said nothing about mods.** Pressing delete armed the
  button to "delete, worlds too", which is the only warning the page gives, and an instance with nine mods and
  two worlds read exactly like an empty one. The armed state now carries a line with the counts, taken from the
  instance at the moment it is armed: "delete fab and everything in it: 2 worlds, 9 mods. This cannot be
  undone." An instance with nothing in it gets the same sentence without the list, and one of each reads
  "1 world, 1 mod".

Proven by hand and pictured, on a tree build (footer v0.1.89-dirty, not a release number): the fab instance,
which holds 9 mods and 2 worlds, with delete pressed once, where the line reads the counts above the two
answers.

What I have not run: the dark theme, so its colours come from the same tokens rather than from a frame; and a
bedrock instance's armed delete, whose counts come from the bedrock world list and the config's mod list rather
than from the Java paths this frame shows.

## 0.1.88

One server job at a time.

- **Pressing set up twice started two set ups.** Nothing on the page stopped a second press while the first
  was still fetching, so two setup children ran at once and both wrote the same server.jar.part. The same slot
  a second child takes over is the one the page uses to reach a running server, so a second press could also
  leave a server that is up with no way to stop it from the page. A press while a job is in flight now answers
  with the job that is running and leaves the first one alone: "a set up is already running here; wait for it
  to finish before pressing again."

Proven by hand and pictured, on a tree build (footer v0.1.88-dirty, not a release number): the server page
with a set up in flight, and the same page after a second press, which shows that line instead of starting a
second fetch. Two setup processes writing one server.jar.part were counted on the machine before the change,
and one after it.

What I have not run: the dark theme, so its colours come from the same tokens rather than from a frame; and a
set up that finishes, because the fetch on this machine ran at about 90 KB/s and was still going when the
frames were taken.

## 0.1.87

Creating an instance opens it.

- **The new instance sheet left the window on whatever page it started from.** Pressing create closed the
  sheet and wrote the instance to disk, but the window stayed put, so the only sign of the instance that had
  just been made was a toast that was gone before the next look. A pack install already opens the pack it
  added; a hand-made instance now goes to the same place, its own page, which is where a click on its row
  lands.
- **The instance to open is the one that was not there before, not the label the create reports.** A create
  reports a label written for a person to read, "opened (Bedrock Edition)" for a bedrock instance, and that
  is not the folder it made, so opening by the label landed on an empty page with no name and no version.
  The handler now records the instance ids before the create and opens the one that appeared.

Proven by hand and pictured, on a tree build (footer v0.1.87-dirty, not a release number): the sheet with a
name typed, and the page the window lands on after create, headed "opened" with 26.4.1, Vanilla, 0 mods and
0 worlds.

What I have not run: the dark theme, so its colours come from the same tokens rather than from a frame; and a
create that names a version, which does its work on the spot rather than on a worker thread. The new headless
test covers that on-the-spot path.

## 0.1.86

The footer's account line keeps up with the accounts page.

- **"account: no account" stayed on screen after adding an offline profile.** Adding a profile, switching to
  another one, and removing one each refreshed the account list but not the footer line that reads from it,
  so the bottom of the window kept saying "account: no account" while the accounts page listed the profile.
  Only a relaunch put the two back in agreement. All three handlers now refresh the instance list and its
  account line together, through the same call the rest of the app uses.
- **The line also named the first profile instead of the one in use.** Adding a profile makes the new one
  active, and the footer kept the older name while the accounts page marked the new one as active. It now
  reads the active profile, and falls back to the first row only when nothing is marked active.

Proven by hand and pictured, on a tree build (footer v0.1.86-dirty, not a release number): two offline
profiles added one after the other, where the footer reads "account: second" and the accounts page marks the
second row active; then "use" pressed on the first row, where the footer reads "account: koko" and the active
mark moves with it; and the instances page afterwards, where the footer still reads "account: koko".

What I have not run: the dark theme, so its footer line comes from the same text as the light one rather than
from a frame; and the Microsoft sign-in path, since every frame here uses offline profiles.

## 0.1.85

The command palette shows which row Enter will run.

- **The selected row was nearly invisible.** The palette marks the row Enter runs with the surface2 token,
  #ecebe9 on a panel of #f5f5f4, a nine-step change, so at rest the row looked unselected even though Enter
  acted on it. It now carries the same 2px accent edge the left rail uses for the page you are on and the
  instance sheet uses for its keyboard row, so the row Enter will take reads at a glance without weighing
  the row down. Nothing else about the row changed: the fill is still surface2, the text sits where it did,
  and the keyboard path is untouched.

Proven by hand and pictured, on a tree build (footer v0.1.85-dirty, not a release number): the palette with
one match typed and with several matches, where the first row carries the accent edge.

What I have not run: the dark theme, so its accent edge comes from the same token rather than from a frame;
and the palette's own scroll with a list longer than its box, which the selection still drives.

## 0.1.84

The bedrock instance page says how far down a long list you are.

- **The options tab had no scrollbar.** A bedrock instance's options tab lists every key kokomc writes into
  options.txt before a start. With 25 keys the list ran past the bottom edge of the page and nothing at the
  side said there was more, while every other list in the app (instances, mods, worlds, logs, screenshots)
  carries a bar on its right edge. The tab now has the same bar, so a list longer than the page shows where
  it is and how much is left.
- **The packs and pads tabs got the same bar.** They are the same shape, and a pack list longer than the page
  had the same problem waiting for it.

Proven by hand and pictured, on a tree build (footer v0.1.83-dirty, not a release number): a bedrock instance
with 25 keys in instance.cfg, where the options tab now shows the bar at its right edge, and the same tab in
the released 0.1.83 build, where the list runs off the page with no bar at all.

What I have not run: the pointer wheel, so I have not scrolled either list by hand - the frames show where the
bar sits, not the list moving; and the packs and pads tabs are pictured with empty lists (no packs installed,
no controller plugged in), so their bars come from the same shape as the options tab rather than from a long
list of their own.

## 0.1.83

The about page keeps the start of a path when it has to shorten one.

- **A shortened path dropped its beginning and stopped short of the room it had.** The settings row read
  "...tmp/w183s/settings.toml" at the default window: the start of the path was gone, so it looked like a
  relative path, and the row ended 47px short of the panel edge. It now reads
  "/data/.../w183s/settings.toml": the first folder stays, the file name stays, and the cut lands after a
  folder name, so no part of a path is shown as half a word. The row uses the width it has now, with 23px
  left at the edge instead of 47.
- **When even the first folder will not fit, the value keeps the longest end that does**, ".../settings.toml",
  rather than starting mid-folder.
- **Paths that fit are untouched**: folder and instances still show whole at the default window.

Proven by hand and pictured, on a tree build (footer v0.1.82-dirty, not a release number): the about page
at the default window with the install at /data/tmp/w183s, where folder and instances read whole and
settings reads "/data/.../w183s/settings.toml"; and the same page with the install at
/data/tmp/w183-long-install-name, where folder reads ".../tmp/w183-long-install-name", instances reads
"/data/.../instances" and settings reads "/data/.../settings.toml".

What I have not run: the narrowest window (760) is covered by the unit test only - the headless walk cannot
resize the window without leaving the previous frame on screen; a click on a path row to check the copied
text, which this release does not touch; and a data directory whose folders are separated by backslashes,
which the cut does not treat as folder breaks.

## 0.1.82

Deleting a world asks a question with two answers, and a missed macOS build heals itself.

- **A world's delete button had no way back either.** It armed into a lone "sure?" and the only button
  left on the row deleted the world. It now puts "keep" beside it, the same shape the instance page
  got in 0.1.80, and the armed label says what the click does: "delete, world".
- **A tag run that never gets a macOS runner now asks for one more attempt.** When the macOS build is
  cancelled or never starts, the release publishes without that pair and the job that would attach it
  is skipped. The tag run now dispatches the macOS workflow once for that tag; that workflow builds
  the pair and attaches the tarball, its checksum file and the merged list to the same release page,
  with a line in the body saying when it joined. It asks once: a second attempt that is also
  cancelled is left alone, and no earlier release is retro-fitted.

Proven by hand and pictured, on a tree build (footer v0.1.81-dirty, not a release number): a world row
with play, backup and delete; the same row after delete, where "keep" appears beside "delete, world"
and nothing is clipped; and the row after "keep", back to play, backup and delete with the world still
on disk. The workflow change cannot be pictured: it runs on GitHub's runners, and its first real
exercise is the next tag run whose macOS job is refused, which by definition has not happened yet.

Checked on Linux: the whole suite, clippy and fmt pass on the tagged commit, and the release is
published by the pipeline from that tag.

What I have not run: anything on Windows, Microsoft sign-in, CurseForge with a real key, log sharing
to mclo.gs, Bedrock with a real APK, and the graphics-backend check that needs a real GPU.
docs/MANUAL-CHECKS.md lists each with what to do and what you should see. A failure that happens after
a pack has written half its files is still not driven. The bars on the instance page and in the
details pane are drawn but not dragged. The macOS retry workflow has not been dispatched for real, so
its upload and checksum merge are unproven until a tag run misses macOS. The frames were taken under a
software display from a tree build in a 980-wide window, so how it looks on a real compositor is still
unverified.

## 0.1.81

The instances list says when it goes on.

- **The list scrolled with nothing to say so.** With more instances than fit in the window, the last
  row was cut at the fold and no bar appeared beside the list. The wheel still moved it, but nothing
  on screen said the list went on, or where in it you were. Every other list in the app (mods, worlds,
  logs, screenshots, the instance page itself) already draws a bar; the instances list now draws the
  same one, in the gutter its rows already leave on the right.

Proven by hand and pictured: nine instances on 0.1.80, the ninth cut at the fold and no bar anywhere
beside the list; the same list on a 0.1.81 tree build with the bar beside it, its handle showing how
much of the list is in view; and the same list after the wheel, where the handle has moved down and
the last row is on screen. The rows keep the width they had.

Checked on Linux: the whole suite, clippy and fmt pass on the tagged commit, and the release is
published by the pipeline from that tag.

What I have not run: anything on Windows, Microsoft sign-in, CurseForge with a real key, log sharing
to mclo.gs, Bedrock with a real APK, and the graphics-backend check that needs a real GPU.
docs/MANUAL-CHECKS.md lists each with what to do and what you should see. A failure that happens after
a pack has written half its files is still not driven. The bar on the instance page's lists is drawn
but not dragged, and the bar in the details pane is drawn but not dragged either, and this new bar is
drawn and followed through a wheel scroll but not dragged. A world's delete button is not pictured.
The frames were taken under a software display from the released binary in a 980-wide window, so how
it looks on a real compositor is still unverified.

## 0.1.80

Deleting an instance asks a question with two answers instead of one.

- **The armed delete button had no way back.** Clicking "delete instance" armed it to a red "sure?
  worlds too", and the only button on screen then deleted the instance and its worlds. Someone who
  armed it by accident had to guess that clicking somewhere else cancels, and the label asked a
  question while offering only the destructive answer. The armed state now puts "keep it" beside it.
- **The armed label says what the click does.** "sure? worlds too" named the consequence but not the
  action; the button now reads "delete, worlds too".

Proven by hand and pictured: the instance page on 0.1.79 with the button armed to "sure? worlds too"
and nothing beside it, and the same page on a 0.1.80 tree build with "keep it" and "delete, worlds too"
side by side, then the page after "keep it", where the pair is gone and "delete instance" is back. The
delete itself was also walked: with the tree build, arming and confirming removed a scratch instance
from a throwaway profile copy and returned to the instance list. The world row's own "sure?" delete is
the same pattern and is left for a later batch; the walked profile has no world to picture it with.
No automated test covers this: the harness renders no text and cannot click a sheet.

Checked on Linux: the whole suite, clippy and fmt pass on the tagged commit, and the release is
published by the pipeline from that tag.

What I have not run: anything on Windows, Microsoft sign-in, CurseForge with a real key, log sharing
to mclo.gs, Bedrock with a real APK, and the graphics-backend check that needs a real GPU.
docs/MANUAL-CHECKS.md lists each with what to do and what you should see. A failure that happens after
a pack has written half its files is still not driven. The bar on the instance page's lists is drawn
but not dragged, and the bar in the details pane is drawn but not dragged either. A world's delete
button is not pictured. The frames were taken under a software display from the released binary in a
980-wide window, so how it looks on a real compositor is still unverified.

## 0.1.79

A modpack's description reads as prose: no ">" markers, no stray reference numbers, no list of link
targets at the end.

- **Every blockquote line showed its ">" marker.** Fabulously Optimized's FAQ section is a blockquote,
  so the details pane read "> A: The answers are in our wiki.12" with the words pushed right, and rows
  that held nothing but ">" took a line each. The markers are stripped now.
- **Reference-style links left their id behind.** "[The answers are in our wiki.][12]" rendered as "The
  answers are in our wiki.12", and "[or see the comparison table][1]." as "or see the comparison
  table1.". The id is dropped, so the sentence ends where the sentence ends.
- **The readme's link definitions were printed as text.** The same pane ended with sixteen lines of
  "1: https://..." through "16: https://...". Those are link targets, not prose, and are skipped now.

Proven by hand and pictured: the Fabulously Optimized details pane on 0.1.78, where the FAQ reads as a
column of ">" and the sentences carry ".12" and "table1."; and the same pane on a 0.1.79 tree build,
where the text is plain prose and the FAQ reads "A: Come and chat with us on Discord!". The list of
link targets is covered by a unit test rather than a picture; the same pane's bottom on 0.1.79 is not
pictured. Three unit tests cover the rules: blockquote_markers_are_stripped, reference_ids_are_dropped
and reference_definitions_are_not_prose in kokomc/src/markdown.rs.

Checked on Linux: the whole suite, clippy and fmt pass on the tagged commit, and the release is
published by the pipeline from that tag.

What I have not run: anything on Windows, Microsoft sign-in, CurseForge with a real key, log sharing
to mclo.gs, Bedrock with a real APK, and the graphics-backend check that needs a real GPU.
docs/MANUAL-CHECKS.md lists each with what to do and what you should see. A failure that happens after
a pack has written half its files is still not driven. The bar on the instance page's lists is drawn
but not dragged, and the bar in the details pane is drawn but not dragged either. A mod's own readme
pane is pictured; a modpack's blurb pane (the path that never fetches a project page) is not. Nested
blockquotes and tables inside a blockquote are not pictured. The frames were taken under a software
display from the released binary in a 980-wide window, so how it looks on a real compositor is still
unverified.

## 0.1.78

A mod's details pane wraps its text inside the pane, and shows a bar when there is more below it.

- **Every long line in the details pane lost its tail.** The pane is 420 wide and its body kept the
  width of its longest line, so a Modrinth description ran past the pane's right edge and was clipped.
  On "(Sodium) Chloride" the overview read "Chloride is a performance and quality-of-life addon fo",
  the settings list stopped at "or only advancements, ]", and the compatibility block at "1.21.1,
  1.21.". The body now takes the pane's width and wraps, so a line ends inside the pane.
- **The pane scrolled with no bar.** A description longer than the sheet looked finished at the last
  visible line, and the only way to find the rest was to try the wheel. The pane now carries the same
  bar as the mods and worlds lists, and it appears only when the text runs past the pane.

Proven by hand and pictured: the details pane for "(Sodium) Chloride" on 0.1.77, where the overview
stops at "addon fo", the settings list at "advancements, ]" and the compatibility block at "1.21.1,
1.21."; and the pane for "Sodium" on 0.1.78, where the same kind of text breaks inside the pane and
the bar sits on its right edge. A pane whose text fits keeps the height of its text: 0.1.77 shows
that for "Iris Extension", and that pane on 0.1.78 is not pictured. The headless harness renders no
text and cannot read a pane off the screen, so there is no automated test for the wrap; the gate
builds the Slint file it lives in.

Checked on Linux: the whole suite, clippy and fmt pass on the tagged commit, and the release is
published by the pipeline from that tag.

What I have not run: anything on Windows, Microsoft sign-in, CurseForge with a real key, log sharing
to mclo.gs, Bedrock with a real APK, and the graphics-backend check that needs a real GPU.
docs/MANUAL-CHECKS.md lists each with what to do and what you should see. A failure that happens after
a pack has written half its files is still not driven. The bar on the instance page's lists is drawn
but not dragged, and the new bar in the details pane is drawn but not dragged either. A modpack's
details pane, which shows the blurb the search already returned, is not pictured. The frames were
taken under a software display from the released binary in a 980-wide window, so how it looks on a
real compositor is still unverified.

## 0.1.77

The command palette says when a query matches nothing instead of leaving a blank box.

- **A query with no match emptied the palette and said nothing.** Typing "wor" after Ctrl+K left a white
  box under the field with no rows and no line, so a palette that found nothing looked the same as one
  that had stopped answering. It now says `no command matches "wor"` where the rows would be.
- **The panel keeps one row of room when the list is empty**, so that line has somewhere to sit rather
  than a hollow sheet under the field.

Proven by hand and pictured: Ctrl+K with "wor" typed on 0.1.76, where the box is empty, and the same
query on 0.1.77, where the line shows. Also pictured: "inst" on 0.1.77, two commands match and the
panel is two rows tall, so a query that does match is unchanged. The headless harness renders no text
and cannot read a line off the screen, so there is no automated test for it; the filtering behind the
list is covered by the palette tests in gui.rs.

Checked on Linux: the whole suite, clippy and fmt pass on the tagged commit, and the release is
published by the pipeline from that tag.

What I have not run: anything on Windows, Microsoft sign-in, CurseForge with a real key, log sharing
to mclo.gs, Bedrock with a real APK, and the graphics-backend check that needs a real GPU.
docs/MANUAL-CHECKS.md lists each with what to do and what you should see. A failure that happens after
a pack has written half its files is still not driven. The bar on the instance page's lists is drawn
but not dragged. A query whose own text is too long for the palette's field is not pictured. The
frames were taken under a software display from the released binary in a 980-wide window, so how it
looks on a real compositor is still unverified.

## 0.1.76

A hint longer than its box ends in an ellipsis instead of being sliced mid-word.

- **The pack code box read "like 96 or bette" with the technic button beside it.** The hint was drawn
  at its full width inside a box too narrow for it, and the box clips, so the last word was cut with
  nothing on screen saying there was more. The hint now takes the box's width and elides.
- **The same component carries every other input on that sheet**, so the mods path row and the worlds
  import row get the same rule; both have room for their hints today and read as before.

Proven by hand and pictured: the get-modpacks sheet on 0.1.75 with the technic button beside the pack
code box, where the hint ends at "like 96 or" with no mark, and the same sheet on 0.1.76, where it
ends at "bette...". The mods tab with the import-zip row open is pictured too: its hint fits, ends
without an ellipsis, and is unchanged. The frames are a hand walk under a software display, because
the headless harness renders no text and cannot measure a hint against its box, so there is no
automated test for this.

Checked on Linux: the whole suite, clippy and fmt pass on the tagged commit, and the release is
published by the pipeline from that tag.

What I have not run: anything on Windows, Microsoft sign-in, CurseForge with a real key, log sharing
to mclo.gs, Bedrock with a real APK, and the graphics-backend check that needs a real GPU.
docs/MANUAL-CHECKS.md lists each with what to do and what you should see. A failure that happens after
a pack has written half its files is still not driven. The bar on the instance page's lists is drawn
but not dragged. The frames were taken under a software display from the released binary in a
980-wide window, so how it looks on a real compositor, and how a hint elides at a font size other
than this one, are still unverified.

## 0.1.75

The instance page's lists say when they go on, the same way the get-content sheet does.

- **The mods, worlds, log and shots lists have a scrollbar.** All four scroll inside a page that
  does not grow with them, and none of them had a bar. A log tail of two hundred lines filled the
  view down to the footer with the last line cut in half and nothing on screen saying the rest was
  there, so the only way to find the way on was to guess at the wheel.
- **The bar's height comes from its column, not from the list.** Taken from the list it would close
  a loop through the layout that sizes both, and Slint refuses to build it.

Proven by hand and pictured: the logs tab with a two-hundred-line tail, before and after, at the top
of the list and then after five notches of the wheel. The bar sits clear of the text, its thumb is
50px tall in a 400px list over about 4000px of lines, and it moves down its track as the log
scrolls. The log shown is a file written into the profile for the check, because no instance on this
machine has been launched and the tab is empty otherwise; the frames prove the layout, not a real
game run. The headless harness cannot drive the wheel, so there is no automated test for the bar.

Checked on Linux: the whole suite, clippy and fmt pass on the tagged commit, and the release is
published by the pipeline from that tag.

What I have not run: the mods, worlds and shots lists have the same change but no frame of their
own, because the profile has no jars and no worlds to fill them. Dragging the thumb, which the
pages' bar does not support either. A log longer than the tail kokomc reads, where the bar's travel
would be capped by the tail rather than by the file. Also not run: anything on Windows, Microsoft
sign-in, CurseForge with a real key, log sharing to mclo.gs, Bedrock with a real APK, and the
graphics-backend check that needs a real GPU. docs/MANUAL-CHECKS.md lists each with what to do and
what you should see. A failure that happens after a pack has written half its files is still not
driven. The frames were taken under a software display from the released binary in a 980-wide
window, so how it looks on a real compositor is still unverified.

## 0.1.74

The get-content sheet says when its results list goes on, instead of ending on a cut row.

- **The results list has a scrollbar.** The sheet stops growing at 480px, so a search that returns
  ten results showed five and a half of them: the rest sat below the footer with nothing on screen
  saying the list scrolled, and the row the footer cut in half read as a broken layout rather than
  as the end of a list that continues. The list now carries the same bar the pages use, and the bar
  appears only while the rows run past the sheet.
- **The bar's height comes from its column, not from the list.** Taken from the list it would close
  a loop through the layout that sizes both, and Slint refuses to build it.

Proven by hand and pictured: the sheet on a search returning ten results, at the top of the list and
then after five notches of the wheel. The thumb is 116px tall in a 262px list over about 600px of
rows, and it moves from the top of its track to the bottom between the two frames, so its size and
its travel both match the content. The headless harness cannot drive the wheel or this sheet, so
there is no automated test for the bar.

Checked on Linux: the whole suite, clippy and fmt pass on the tagged commit, and the release is
published by the pipeline from that tag.

What I have not run: a search short enough that the bar hides itself, which is the other half of the
behaviour and has no frame. Dragging the thumb, which the pages' bar does not support either. Also
not run: anything on Windows, Microsoft sign-in, CurseForge with a real key, log sharing to
mclo.gs, Bedrock with a real APK, and the graphics-backend check that needs a real GPU.
docs/MANUAL-CHECKS.md lists each with what to do and what you should see. A failure that happens
after a pack has written half its files is still not driven. The frames were taken under a software
display from the released binary in a 980-wide window, so how it looks on a real compositor is
still unverified.

## 0.1.73

The command palette's box is sized from the rows it draws, so it no longer ends in an empty band.

- **The box ends where the last command ends.** Its height was worked out from a 30px row while
  its rows are drawn 26px tall, so every listing carried a gap of four pixels per command under
  the last row - eight commands left a 32px strip of nothing inside the border. The height now
  comes from the same number the rows do.
- **Each list has one row height.** The palette's 26px and the picker's 30px are named once and
  used by the drawing, by the screenful that Page Down and Page Up move by, and by the arithmetic
  that scrolls the selected row into view. Those three used to carry the number separately, so
  changing a row's height would have left the jumps landing on the wrong row.

Proven by hand and pictured: the palette open on a fresh profile, then the same palette after the
change, measured against the box border. The headless harness cannot see the cursor, so the keys
still have no automated test.

Checked on Linux: the whole suite, clippy and fmt pass on the tagged commit, and the release is
published by the pipeline from that tag.

What I have not run: the palette still holds fewer commands than the box fits, so the scrolling
list and its screenful are in the code but no frame shows them working; a listing longer than
eleven rows is the case to try. The picker's rows are unchanged at 30px, so its screenful is as it
was. Also not run: anything on Windows, Microsoft sign-in, CurseForge with a real key, log sharing
to mclo.gs, Bedrock with a real APK, and the graphics-backend check that needs a real GPU.
docs/MANUAL-CHECKS.md lists each with what to do and what you should see. A failure that happens
after a pack has written half its files is still not driven. The frames were taken under a software
display from the released binary in a 980-wide window, so how it looks on a real compositor is
still unverified.

## 0.1.72

The command palette's list can be crossed in jumps, and the list follows the selection.

- **Page Down and Page Up move the selection by a screenful**, Home and End go to the first and
  last command, and all four stop at the ends. The arrows and Enter work as before.
- **The results sit in a scrolling list.** When the selection moves past the rows the box shows,
  the list scrolls so the selected command stays visible.

Proven by hand and pictured: with the query `s` the palette listed eight commands. End put the
highlight on the last one (`duplicate second38`), Home put it back on the first (`go to instances`),
Page Down took it to the last row and Page Up brought it back to the first. The headless harness
cannot see which control holds the cursor, so this has no automated test.

Checked on Linux: the whole suite, clippy and fmt pass on the tagged commit, and the release is
published by the pipeline from that tag.

What I have not run: the palette holds fewer commands than the box fits today, so in that walk the
list never had to scroll - the code that follows the selection is in place, but no frame shows the
list moving under it. The screenful is worked out from a fixed 26px row height, so rows drawn at
another height would jump by the wrong amount. Also not run: anything on Windows, Microsoft
sign-in, CurseForge with a real key, log sharing to mclo.gs, Bedrock with a real APK, and the
graphics-backend check that needs a real GPU. docs/MANUAL-CHECKS.md lists each with what to do and
what you should see. A failure that happens after a pack has written half its files is still not
driven. The frames were taken under a software display from a development build in a 980-wide
window, so how it looks on a real compositor is still unverified.

## 0.1.71

The apk picker's list can be crossed in jumps, not only one row at a time.

- **Page Down and Page Up move by a screenful.** In a folder with more rows than fit, Page Down
  moves the ring down by as many rows as the list shows at once and Page Up brings it back, both
  stopping at the ends.
- **Home and End go to the ends** of the listing in one press.
- The arrow keys and Tab work as before, and the hint line under the list now names the jumps.

Proven by hand and pictured: in a folder of twelve folders and eight apks, End put the ring on the
last row with the list scrolled to it, Home put it back on the first, Page Down moved it ten rows
down and Page Up brought it back. The headless harness cannot see which control holds the cursor, so
this has no automated test.

Checked on Linux: the whole suite, clippy and fmt pass on the tagged commit, and the release is
published by the pipeline from that tag.

What I have not run: anything on Windows, Microsoft sign-in, CurseForge with a real key, log
sharing to mclo.gs, Bedrock with a real APK, and the graphics-backend check that needs a real GPU.
docs/MANUAL-CHECKS.md lists each with what to do and what you should see. A failure that happens
after a pack has written half its files is still not driven. The picker's jumps use a fixed 30px row
height to work out a screenful, so a folder whose rows are drawn at another height would jump by the
wrong amount. The frames were taken under a software display from a development build in a 980-wide
window, so how it looks on a real compositor is still unverified.

## 0.1.70

The apk picker's list answers to the arrow keys.

- **Up and Down move the ring in the listing.** 0.1.68 put the rows in the tab order, so Tab walked
  them, but the arrow keys did nothing. Up and Down now move the ring one row at a time and stop at
  the ends instead of wrapping, and the list scrolls to keep the row on screen. Tab still walks the
  list and still wraps to the sheet's buttons at either end, and Enter still opens the focused row.
- **The line under the list says so**: "up and down move, enter opens".

Proven by hand and pictured: with the ring on the first row, Down moved it down the list one row per
press, Up moved it back, and five Downs walked five rows on. The headless harness cannot see which
control holds the cursor, so this has no automated test.

Checked on Linux: the whole suite, clippy and fmt pass on the tagged commit, and the release is
published by the pipeline from that tag.

What I have not run: anything on Windows, Microsoft sign-in, CurseForge with a real key, log
sharing to mclo.gs, Bedrock with a real APK, and the graphics-backend check that needs a real GPU.
docs/MANUAL-CHECKS.md lists each with what to do and what you should see. A failure that happens
after a pack has written half its files is still not driven. Page Up and Page Down do nothing in the
picker, and there is still no shortcut that jumps to the first or last row. One more thing worth
knowing, found while chasing it and not a defect: Tab past the last control on a page moves the
cursor to the window itself, which has nothing to draw, so one press looks like nothing happened
before the title-bar buttons take it. The frames were taken under a software display from a
development build in a 980-wide window, so how it looks on a real compositor is still unverified.

## 0.1.69

A disabled button no longer stops Tab on nothing.

- **Disabled buttons are out of the tab chain.** A disabled button draws no ring, on purpose: a
  control that cannot be pressed must not look live. Tab still landed on it, so for one press the
  cursor was on something the eye could not see. The bedrock page showed it plainly: Tab went from
  the label box to a disabled "import" button and the ring simply vanished, then came back on
  "download it now". Every disabled button in the app is skipped now, on every page.

Proven by hand and pictured: on the bedrock page with nothing imported, Tab went path box, "browse",
label box, then "download it now", with no stop in between where the ring disappeared.

Two limits found while walking it. The page still has stops after "download it now" that draw
nothing, so the cursor can still vanish later in the chain; that is the next batch, and it is not
fixed here. And the headless harness cannot see which control holds the cursor, so neither the fix
nor the remaining stops have an automated test.

Checked on Linux: the whole suite, clippy and fmt pass on the tagged commit, and the release is
published by the pipeline from that tag.

What I have not run: anything on Windows, Microsoft sign-in, CurseForge with a real key, log
sharing to mclo.gs, Bedrock with a real APK, and the graphics-backend check that needs a real GPU.
docs/MANUAL-CHECKS.md lists each with what to do and what you should see. A failure that happens
after a pack has written half its files is still not driven. The picker's rows still do not respond
to arrow keys. The frames were taken under a software display from a development build in a
980-wide window, so how it looks on a real compositor is still unverified.

## 0.1.68

The apk picker's file list can be reached from the keyboard.

- **Tab walks the listing.** The rows in the picker were mouse targets and nothing else, so the
  keyboard could reach "up" and "close" and never the folders or the .apk files between them. Tab
  now moves from "up" to "close" and on into the list, one row at a time, and the row that holds the
  ring is drawn with a tinted band and the accent edge the left rail uses.
- **The list follows.** A row below the fold is scrolled into view when it takes the ring, so Tab
  through a long folder never leaves the ring somewhere off screen.
- **The ends wrap.** Tab on the last row goes back to "up", Shift+Tab on "up" goes to the last row,
  and Shift+Tab on the first row goes to "close". Nothing walks out of the sheet.
- **Enter opens the focused row**, the same as clicking it.
- **Escape still closes the sheet while a row holds the ring**, and closing puts the ring back on
  "browse". A row passes keys it does not use on to the page the way the buttons do; without that,
  Escape did nothing at all while the ring was in the list, which is how this was found.

Proven by hand and pictured: 20 Tabs from "up" walked a 20-row folder to its last row, the next Tab
wrapped to "up", Shift+Tab went back to the last row, and Escape closed the sheet with the ring on
"browse". The headless harness cannot see which control holds the cursor, so this has no automated
test.

Checked on Linux: the whole suite, clippy and fmt pass on the tagged commit, and the release is
published by the pipeline from that tag.

What I have not run: anything on Windows, Microsoft sign-in, CurseForge with a real key, log
sharing to mclo.gs, Bedrock with a real APK, and the graphics-backend check that needs a real GPU.
docs/MANUAL-CHECKS.md lists each with what to do and what you should see. A failure that happens
after a pack has written half its files is still not driven. The picker's rows still do not scroll
with the arrow keys, only with Tab and the mouse wheel, and a row is opened with Enter or Space but
there is no shortcut that jumps to the first or last row. The frames were taken under a software
display from a development build in a 980-wide window, so how it looks on a real compositor is
still unverified.

## 0.1.67

The update dialog and the crash dialog keep the keyboard inside themselves.

- **Both dialogs take the ring when they open.** They used to open with the cursor still on the page
  behind them, so the first Tab moved focus to a control hidden under the scrim: from the update
  dialog one Tab put the ring on "back up settings", a button on the Settings page behind it. Each
  dialog now puts the ring on its own first button as soon as it is up, "later" for the update
  dialog and "close" for the crash dialog.
- **Tab cannot leave.** Tab on the last button that is on screen wraps back to the first, and
  Shift+Tab on the first goes to that last button. The update dialog's last button is "install"
  when this build can install its own update and "release notes" when it cannot; the crash dialog's
  last button is "open logs" when there is a log to open and "close" when there is not, in which
  case Tab stays on "close".
- **Closing hands focus back.** "later", "close", "open logs", a click on the scrim and Escape all
  return key focus to the window, so no control that is no longer on screen keeps the cursor.

Proven by hand and pictured: "check now" on the Settings page opened the update dialog with the
ring already on "later", one Tab put it on "release notes", the next on "install", the next wrapped
back to "later", Shift+Tab went back to "install", and Escape closed the dialog. Playing an
instance with no account raised the crash dialog with the ring on "close" and Tab stayed on it.
The headless harness cannot see which control holds the cursor, so this has no automated test.

The update walk needs a build whose version parses, because the check compares it with the newest
release; a build from main prints 0.1.65-dev+<sha> and the check then reports "up to date". The walk
was therefore taken on a build made the way the release build is made, and its footer reads v0.1.65.

Checked on Linux: the whole suite, clippy and fmt pass on the tagged commit, and the release is
published by the pipeline from that tag.

What I have not run: anything on Windows, Microsoft sign-in, CurseForge with a real key, log
sharing to mclo.gs, Bedrock with a real APK, and the graphics-backend check that needs a real GPU.
docs/MANUAL-CHECKS.md lists each with what to do and what you should see. A failure that happens
after a pack has written half its files is still not driven. The "install" button in the update
dialog was walked to and not pressed, so the self-update itself is still unrun; the crash dialog
with a log present was not raised, so its "open logs" wrap is written but unwalked. The picker is
still not a strict focus trap in the sense that its rows are mouse targets. The frames were taken
under a software display from the Linux build in a 980-wide window, so how it looks on a real
compositor is still unverified.

## 0.1.66

The apk picker opens with the cursor already inside it, and hands the cursor back when it closes.

- **The picker takes the ring when it opens.** Opening it from "browse" used to leave the cursor on
  the page behind the sheet: three Tab presses moved focus around controls hidden under the sheet
  and only the fourth reached "up". The sheet's own first control now takes the ring as soon as the
  sheet is up, so Tab from there goes to "close", Tab on "close" wraps back to "up", and Shift+Tab
  goes the other way.
- **Closing gives the ring back.** The "close" button, a click on the scrim behind the sheet and
  Escape all put the cursor back on the "browse" button that opened the picker, so the page is not
  left with no visible cursor.

Proven by hand and pictured: "browse" opened the picker with the ring already on "up", one Tab put
it on "close", the next came back to "up", Shift+Tab returned to "close", and Escape closed the
picker with the ring back on "browse". The headless harness cannot see which control holds the
cursor, so this has no automated test.

Checked on Linux: the whole suite, clippy and fmt pass on the tagged commit, and the release is
published by the pipeline from that tag.

What I have not run: anything on Windows, Microsoft sign-in, CurseForge with a real key, log
sharing to mclo.gs, Bedrock with a real APK, and the graphics-backend check that needs a real GPU.
docs/MANUAL-CHECKS.md lists each with what to do and what you should see. A failure that happens
after a pack has written half its files is still not driven. The picker is not a focus trap in the
strict sense: its rows are mouse targets, so the keyboard only ever reaches "up" and "close", and a
mouse click on a row closes the sheet. The update dialog and the crash dialog still let Tab walk out
of them; neither can be opened by hand while the app is on the newest release and a crash needs a
real crash. The frames were taken under a software display from the Linux build in a 980-wide
window, so how it looks on a real compositor is still unverified.

## 0.1.65

The apk picker's two buttons wrap, and a correction to 0.1.64's notes.

- **Tab stays in the picker.** From the Bedrock page's "browse" the picker opens over the page, and
  Tab past its "close" button walked out to the window's title bar with the picker still on screen.
  Its folder and file rows are mouse targets, so "up" and "close" are the whole tab chain: they now
  wrap between themselves, Tab on "close" back to "up" and Shift+Tab on "up" forward to "close".
- **Correction.** 0.1.64's notes said Tab did not visibly reach the picker's "up" and "close"
  buttons. It does. From "browse", three Tabs put the ring on "download it now" behind the sheet,
  the fourth on "up" and the fifth on "close"; the earlier note came from a walk that stopped after
  three Tabs, and the two presses before "download it now" move focus without lighting anything up,
  which is what made it look like the picker had no chain at all.

Proven by hand and pictured: "browse" opened the picker at /data/home, five Tabs put the ring on
"close", the sixth came back to "up", Shift+Tab returned to "close", and Escape closed the picker.
The headless harness cannot see which control holds the cursor, so this has no automated test.

Checked on Linux: the whole suite, clippy and fmt pass on the tagged commit, and the release is
published by the pipeline from that tag.

What I have not run: anything on Windows, Microsoft sign-in, CurseForge with a real key, log
sharing to mclo.gs, Bedrock with a real APK, and the graphics-backend check that needs a real GPU.
docs/MANUAL-CHECKS.md lists each with what to do and what you should see. A failure that happens
after a pack has written half its files is still not driven. Two Tab presses between "browse" and
"download it now" move focus without changing a single pixel anywhere on screen, and I have not
worked out which controls they land on. The update dialog and the crash dialog still let Tab walk
out of them; neither can be opened by hand while the app is on the newest release and a crash needs
a real crash. The frames were taken under a software display from the Linux build in a 980-wide
window, so how it looks on a real compositor is still unverified.
## 0.1.64

Two dialogs stop handing the keyboard back to the window behind them.

- **The command palette keeps Tab.** Ctrl+K, a few letters, then Tab used to close the palette and
  leave the cursor on the rail behind it: the command you were reaching for was gone and the cursor
  sat somewhere you had not put it. The palette has one control, its field, so Tab stays there now.
  Escape closes the palette, Enter runs the highlighted command and the arrows move the highlight,
  all as before.
- **The apk picker answers Escape.** Escape did nothing at all while the picker was up. It closes
  the picker now, like every other sheet.

Proven by hand and pictured: Ctrl+K with "sett" typed, then three Tabs, with the palette still up,
the cursor still in its field and its one match ("go settings") still listed; Escape then closed
it. On the Bedrock page, "browse" opened the picker at /data/home and Escape closed it again. The
headless harness cannot see which control holds the cursor, so this has no automated test.

Checked on Linux: the whole suite, clippy and fmt pass on the tagged commit, and the release is
published by the pipeline from that tag.

What I have not run: anything on Windows, Microsoft sign-in, CurseForge with a real key, log
sharing to mclo.gs, Bedrock with a real APK, and the graphics-backend check that needs a real GPU.
docs/MANUAL-CHECKS.md lists each with what to do and what you should see. A failure that happens
after a pack has written half its files is still not driven. Tab did not visibly reach the apk
picker's own "up" and "close" buttons: from "browse", three Tabs put the ring on "download it now"
behind the sheet while nothing inside the picker lit up, so the picker's tab chain needs its own
look, and its folder rows are mouse targets that were not keyboard-driven either. The update dialog
and the crash dialog still let Tab walk out of them; neither could be opened by hand here, since
the app is on the newest release and a crash needs a crash. The frames were taken under a software
display from the Linux build in a 980-wide window, so how it looks on a real compositor is still
unverified.
## 0.1.63

The Technic pack list in the get-modpacks sheet is reachable, visible, and walks with Tab.

- **The list had no room.** Opening "technic" over an empty search left the sheet at its 300px
  floor with nothing to grow it, and the pack list was squeezed to nothing: nine packs loaded
  behind a zero-height scroll area and none of them showed. The sheet now counts the Technic rows
  in its height, so the list appears as soon as it arrives.
- **Tab skipped the pack code box and the pack list.** With an empty search the wrap hook on the
  search button - and the one on "install from code" - fired on the way past, so Tab went from the
  search box straight back to "import zip" and nothing below it could be reached. The wrap now sits
  on the control that really ends the sheet: "technic" while its list is closed or still empty, the
  last pack row's "install" once the rows are there, the last result's "details" when the search
  has results of its own.
- The duplicate count under the pack rows is gone. With Technic's list open the sheet said "0
  results" under the packs and "0 results in the search" at the bottom, and the first read as a
  count of the packs.

Proven by hand and pictured: on the modpacks tab, "technic" listed nine packs (Attack of the
B-Team, Blightfall, Hexxit, Hexxit II, Tekkit, Tekkit 2, Tekkit Legends, Tekkit SMP, Vanilla);
with a search of "zzzqqq" leaving no results, Tab from the search box walked the search button, the
pack code box, "technic" and all nine install buttons, the list scrolling to keep the cursor in
view, and the 14th Tab came back to "import zip", "close" next. The headless harness cannot see
which control holds the cursor, so this one has no automated test.

Checked on Linux: the whole suite, clippy and fmt pass on the tagged commit, and the release is
published by the pipeline from that tag.

What I have not run: anything on Windows, Microsoft sign-in, CurseForge with a real key, log
sharing to mclo.gs, Bedrock with a real APK, and the graphics-backend check that needs a real GPU.
docs/MANUAL-CHECKS.md lists each with what to do and what you should see. A failure that happens
after a pack has written half its files is still not driven. "install from code" was disabled (its
box empty) through the walk, so its place in the chain is checked only with it greyed out. The
frames were taken under a software display from the Linux build in a 980-wide window, so how it
looks on a real compositor is still unverified.
## 0.1.62

The get-mods sheet keeps the keyboard.

- **Tab no longer leaves the sheet.** Walking the results with Tab and running off the end put the
  cursor on the page behind the sheet - the instance page's own overview and mods tabs - with the
  sheet still open and nothing saying where the cursor had gone. The sheet carried the same
  zero-height FocusScope trap as the new-instance sheet, and it never moved the cursor either. The
  wrap sits on the controls now: Tab on the last result, or on "download selected", comes back to
  "import zip", and Shift+Tab on "import zip" goes to the last control the sheet has - the download
  button when something is selected, the search box when nothing is.
- The empty list is covered too: with no results, Tab from the search button, from "install from
  code" or from "technic" comes back to "import zip" instead of dropping behind the sheet.
- Also checked in this release, no change needed: the per-item icons render on both surfaces, the
  instance's mods tab and the get-mods list, with each mod's own artwork and the drawn fallback when
  a result has none.

Proven by hand and pictured: 26 Tabs from the search box, the list scrolling down to its last
result, then "import zip" on the 22nd, "close" next, and the sheet's own kind tabs after that. The
headless harness cannot see which control holds the cursor, so this one has no automated test.

Checked on Linux: the whole suite, clippy and fmt pass on the tagged commit, and the release is
published by the pipeline from that tag.

What I have not run: anything on Windows, Microsoft sign-in, CurseForge with a real key, log
sharing to mclo.gs, Bedrock with a real APK, and the graphics-backend check that needs a real GPU.
docs/MANUAL-CHECKS.md lists each with what to do and what you should see. A failure that happens
after a pack has written half its files is still not driven. The Technic pack rows inside the
get-mods sheet are not wrapped, so Tab can still leave the sheet there. The frames were taken under
a software display from the Linux build in a 980-wide window, so how it looks on a real compositor
is still unverified.

## 0.1.61

Tab at the end of the new-instance sheet comes back to the start.

- **The keyboard walk no longer dead-ends.** Tab past the last button in the new-instance sheet used to
  do nothing at all: the cursor stayed on "cancel", and the name box could only be reached again with
  Shift+Tab. The sheet carried two zero-height FocusScopes meant to trap the keyboard, and both were
  in the tab chain, but their focus-gained never moved the cursor. The wrap sits on the controls now:
  Tab on "cancel" or "create" moves to the name box, and Shift+Tab on the name box goes back to the
  last button.
- Proven by hand, and pictured: a walk of fourteen Tabs from the name box goes name, version, the six
  loader tabs, "bedrock edition", "get a modpack", "cancel", and then back to the name box. The
  headless harness cannot see which control holds the cursor, so there is no automated test for this
  one; the walk is the evidence. The same walk on the get-mods sheet has not been redone, so that
  sheet is unchanged by this release.

Checked on Linux: the whole suite, clippy and fmt pass on the tagged commit, and the release is
published by the pipeline from that tag.

What I have not run: anything on Windows, Microsoft sign-in, CurseForge with a real key, log
sharing to mclo.gs, Bedrock with a real APK, and the graphics-backend check that needs a real GPU.
docs/MANUAL-CHECKS.md lists each with what to do and what you should see. A failure that happens
after a pack has written half its files is still not driven. The frames were taken under a software
display from the Linux build in a 980-wide window, so how it looks on a real compositor is still
unverified.

## 0.1.60

An instance's files can be fetched without starting the game.

- **"download files" sits next to "play".** The instance page has a second button in the header, on
  Java instances only; Bedrock instances do not show it. It runs the same fetch "play" runs before
  it launches - the same `launch --print-command` the queue uses - so libraries, assets and the
  loader land in the instance folder and the game window never opens. While it runs the button reads
  "stop download" and a line under the instance name carries what the child last reported:
  "5/4120 - 0.4 MB so far - 9.10.1/asm-util-9.10.1.jar" on a 1.21.4 Fabric instance, then
  "files ready: fab" when it ends.
- **A second press stops it.** It interrupts the child, and the line says "stopped fab: files already
  downloaded are kept". The next press continues from what is on disk, because the fetch skips files
  it already has.
- **A fetch that fails says why** on that same line instead of going quiet: "the download for <id>
  did not finish: <reason>", the reason being the child's last line.

Checked on Linux: the whole suite, clippy and fmt pass on the tagged commit, and the release is
published by the pipeline from that tag.

What I have not run: anything on Windows, Microsoft sign-in, CurseForge with a real key, log
sharing to mclo.gs, Bedrock with a real APK, and the graphics-backend check that needs a real GPU.
docs/MANUAL-CHECKS.md lists each with what to do and what you should see. A failure that happens
after a pack has written half its files is still not driven. The download button is driven by hand
against a real fetch of a 1.21.4 Fabric instance and pictured in all three states; the automated
test runs a stand-in child that prints the progress lines the real fetch prints, so it covers the
page's wiring and the stop, not the fetch itself. The frames were taken under a software display
from the released Linux binary in a 980-wide window, so how it looks on a real compositor is still
unverified.

## 0.1.59

The version list gets a panel of its own.

- **The suggestion list has a fill.** It was drawn over the sheet with a transparent background, so
  the page behind it showed through: on the new-instance sheet the loader tabs ran across the
  suggestions and a line of the sheet struck through one of them. The rows were legible only because
  the sheet behind them was nearly empty there. The list now sits in a panel in the sheet's own
  colour with its border, on the new-instance sheet and on the instance page's version box, which
  had the same gap.
- Carries the two changes from 0.1.58: the list is drawn over the sheet so it cannot move the
  buttons (typing a version used to slide "create" 58 pixels down, and a click where it had been hit
  the sheet's background and did nothing), and an exact version sorts first in the list, so typing
  "1.21.1" offers 1.21.1 before 1.21.11.

Checked on Linux: the whole suite, clippy and fmt pass on the tagged commit, and the release is
published by the pipeline from that tag.

What I have not run: anything on Windows, Microsoft sign-in, CurseForge with a real key, log
sharing to mclo.gs, Bedrock with a real APK, and the graphics-backend check that needs a real GPU.
docs/MANUAL-CHECKS.md lists each with what to do and what you should see. A failure that happens
after a pack has written half its files is still not driven. The click on "create" with the list
open is proven by hand against a build and pictured; the automated test covers the button holding
its place, not the press itself, because the sheet's name box cannot be typed into from the test
harness. The frames were taken under a software display from the released Linux binary in a
980-wide window, so how it looks on a real compositor is still unverified.

## 0.1.58

Two things on the new-instance sheet, both about what happens under the pointer.

- **The version list no longer moves the buttons.** Typing a version opened a suggestion list that
  grew the sheet, and "create" slid 58 pixels down while the list was open. A person who typed a
  version and then clicked where the button had been hit the sheet's background: nothing happened,
  no message, no press. The list is drawn over the sheet now, clipped inside it, so the buttons keep
  their place and a click on "create" lands on "create". The test reads the button's position before
  and after the list opens and fails if it moves.
- **An exact match comes first.** Typing "1.21.1" suggested 1.21.11 and 1.21.10 above the version
  that had been typed exactly, so the first row was a version the person did not ask for. The exact
  match now sorts first, and the prefix matches follow it.

Checked on Linux: the whole suite, clippy and fmt pass on the tagged commit, and the release is
published by the pipeline from that tag.

What I have not run: anything on Windows, Microsoft sign-in, CurseForge with a real key, log
sharing to mclo.gs, Bedrock with a real APK, and the graphics-backend check that needs a real GPU.
docs/MANUAL-CHECKS.md lists each with what to do and what you should see. A failure that happens
after a pack has written half its files is still not driven. The click on "create" with the list
open was driven by hand against a local build and pictured; the automated test covers the button
holding its place, not the press itself, because the sheet's name box cannot be typed into from the
test harness. The frames were taken under a software display from the released Linux binary in a
980-wide window, so how it looks on a real compositor is still unverified.

## 0.1.57

The window stops asking a person to use a terminal, and the instances list stops hiding the loader.

- **Play with nothing signed in says what to do in the window.** The dialog read "no account yet.
  Sign in with `kokomc login`, or play without one: `kokomc account add-offline NAME`" - two shell
  commands, in a window that has an accounts page with both. It now reads "no account yet. Add one
  on the accounts page: sign in with Microsoft, or add an offline profile to play without one."
  When a proxy is set for downloads the dialog still says so, because a dead proxy looks exactly
  like no internet, but it no longer sends anyone to a page that has no field for it.
- **The instances list says the loader, not the pack name.** A pack-imported instance's cell
  carried the pack's name, and in that narrow column it was cut to a fragment: an instance from a
  pack called "queuedemo8-a" read "1.21.4 · queued..." where the cell exists to say what kind of
  game it is. The cell now says the loader ("1.21.4 · Fabric"); the card keeps the pack name,
  where there is room for it.
- Carries the two line fixes from 0.1.56: the undo line says "restored 10 files from the last
  snapshot" instead of a path inside the launcher's own folder, and a failed download's reason
  starts at the host and the error instead of the file name.

Checked on Linux: the whole suite, clippy and fmt pass on the tagged commit, and the release is
published by the pipeline from that tag.

What I have not run: anything on Windows, Microsoft sign-in, CurseForge with a real key, log
sharing to mclo.gs, Bedrock with a real APK, and the graphics-backend check that needs a real GPU.
docs/MANUAL-CHECKS.md lists each with what to do and what you should see. A failure that happens
after a pack has written half its files is still not driven. The play dialog is pictured with no
account signed in and a proxy set; it is not pictured with a live proxy, or with an account that
fails for some other reason. The frames were taken under a software display from the released
Linux binary in a 980-wide window, so how it looks on a real compositor is still unverified.

## 0.1.56

Two lines that said more than a person could use.

- **The undo line names what happened, not a path.** After "apply updates" the mods tab read
  "restored 10 files from /…/instances/fab/.koko/snapshots/mods-1797877269.zip". That path is a file
  inside the launcher's own folder and there is nothing to do with it, so the line now says
  "restored 10 files from the last snapshot".
- **A failed download's reason starts where it is useful.** The line read "distanthorizons: failed -
  error: DistantHorizons-3.4.1-1.21.4-fabric-neoforge.jar: cdn.modrinth.com: e…": the file name took
  the room and the reason was cut off. The "error: " prefix and the file name are dropped before the
  line is shortened, so it reads "failed - cdn.modrinth.com: error decoding response body". The line
  shows the first sentence and no more; the activity row carries the whole note, which is where
  someone diagnosing it should look.

Checked on Linux: the whole suite, clippy and fmt pass on the tagged commit, and the release is
published by the pipeline from that tag.

What I have not run: anything on Windows, Microsoft sign-in, CurseForge with a real key, log
sharing to mclo.gs, Bedrock with a real APK, and the graphics-backend check that needs a real GPU.
docs/MANUAL-CHECKS.md lists each with what to do and what you should see. A failure that happens
after a pack has written half its files is still not driven. The frames were taken under a
software display from the released Linux binary in a 980-wide window, so how it looks on a real
compositor is still unverified.

## 0.1.55

The mods tab stops showing state that is not true.

Three things on the page a person uses every time, found by driving the released 0.1.54:

- **An install shows up in the list as it lands.** Installing a mod left the tab exactly as it was -
  the count still said "6 mods" and the new jar was not in the list, while both files were already in
  the mods folder - until the page was left and opened again. The tab is now rebuilt when the command
  finishes, from the same routine it uses when the page opens.
- **The get-mods search box and its list cannot disagree.** Opening get mods a second time kept the
  words from the last search in the box and ran a blank one under them, so a person who had typed a
  name saw the top-downloaded mods beneath their own words. The box now shows the query that runs,
  and opening the sheet clears the box and the list together.
- **The tab's line says what happened to the job.** A failed download left "distanthorizons: 0/1" on
  the tab with no state word, no reason, and the half-downloaded file still on disk; the only place
  that said "failed" was the activity page. That line now reads "failed - <first sentence of the
  reason>", "installed", or "cancelled". The activity row still carries the retry, so the tab reports
  and does not offer a second button for the same job.

Checked on Linux: the whole suite, clippy and fmt pass on the tagged commit, and the release is
published by the pipeline from that tag.

What I have not run: anything on Windows, Microsoft sign-in, CurseForge with a real key, log
sharing to mclo.gs, Bedrock with a real APK, and the graphics-backend check that needs a real GPU.
docs/MANUAL-CHECKS.md lists each with what to do and what you should see. A failure that happens
after a pack has written half its files is still not driven. The frames were taken under a
software display from the released Linux binary in a 980-wide window, so how it looks on a real
compositor is still unverified.

## 0.1.54

A download's count now moves while it moves, not once every twentieth of the file.

0.1.53 made the count appear. On a large file it then sat still: the line was only built once a
twentieth of the total had gone by, so a 30 MB download read "0.0 of 30 MB" for the first half
minute - the same "it is not doing anything" that the count was meant to answer.

- **The line moves on a quarter of a megabyte or a fifth of a second, whichever comes first.** A
  finished file still always prints, and a download that has stopped prints nothing however long it
  waits. The number keeps one decimal of a megabyte, so it moves without flickering.
- **A CurseForge install counts when the catalogue gives the size.** The file list it already reads
  carries a length per file, and that length is now used where a zero used to be. Without a
  CurseForge key this half is unverified, and the list below still says so.

Checked on Linux: the whole suite, clippy and fmt pass on the tagged commit, and the release is
published by the pipeline from that tag.

What I have not run: anything on Windows, Microsoft sign-in, CurseForge with a real key, log
sharing to mclo.gs, Bedrock with a real APK, and the graphics-backend check that needs a real GPU.
docs/MANUAL-CHECKS.md lists each with what to do and what you should see. A failure that happens
after a pack has written half its files is still not driven. The frames were taken under a
software display from the released Linux binary in a 980-wide window, so how it looks on a real
compositor is still unverified.

## 0.1.53

A mod download's count actually reaches the window.

0.1.52 said this count would appear and it did not: the size was carried, but the mod path never
handed the progress callback to the downloader, so no line was ever built from it. This is the build
that shows it.

- **0.1.52 had the size but nothing printed it.** The planned mod carried the size Modrinth
  publishes, and the progress line that turns it into "files 1/1 · 4.2 of 38.1 MB · mods/x.jar" was
  never handed to the downloader on the mod path - the call passed no callback at all, so the line
  was built nowhere. The mod install, its dependency pass and the CurseForge install now pass the
  same one-line callback the pack path has always used.
- **Where a size is published, the row and the mods tab count.** Where none is, nothing shows.

Checked on Linux: the whole suite, clippy and fmt pass on the tagged commit, and the release is
published by the pipeline from that tag.

What I have not run: anything on Windows, Microsoft sign-in, CurseForge with a real key, log
sharing to mclo.gs, Bedrock with a real APK, and the graphics-backend check that needs a real GPU.
docs/MANUAL-CHECKS.md lists each with what to do and what you should see. A failure that happens
after a pack has written half its files is still not driven. The frames were taken under a
software display from the released Linux binary in a 980-wide window, so how it looks on a real
compositor is still unverified.

## 0.1.52

A mod download says how far it has got.

- **The count.** A mod download used to say "downloading distanthorizons" and never another word, so
  a slow download looked stuck and a retried one looked like it had started over. Modrinth publishes
  the size of every file, so the row and the mods tab now read "files 1/1 · 4.2 of 38.1 MB ·
  mods/DistantHorizons-3.4.1-1.21.4-fabric-neoforge.jar" and the number moves.
- **The count never decides anything.** The published size is used only to divide; the file is still
  checked against its hash and never against that number, so a wrong size in a catalogue cannot fail
  a good download - it can only stop the count from being shown.
- **Where no size is published, nothing is shown.** CurseForge does not give one where we read, so
  those downloads stay silent rather than showing a made-up total or a bar that lies.
- **A retry is visible now.** With a count, pressing retry on a failed row shows the download
  continuing from the byte it stopped at instead of starting over.

Checked on Linux: the whole suite, clippy and fmt pass on the tagged commit, and the release is
published by the pipeline from that tag. A download test holds both halves: a job with a published
size reports a real total, and a job with no size anywhere reports none.

What I have not run: anything on Windows, Microsoft sign-in, CurseForge with a real key, log
sharing to mclo.gs, Bedrock with a real APK, and the graphics-backend check that needs a real GPU.
docs/MANUAL-CHECKS.md lists each with what to do and what you should see. A failure that happens
after a pack has written half its files is still not driven. The frames were taken under a
software display from the released Linux binary in a 980-wide window, so how it looks on a real
compositor is still unverified.

## 0.1.51

A failed row can be asked again, and a queue of packs is one row each.

- **Retry.** A failed row offers "retry" beside "dismiss". It starts the same job with the same
  arguments, so the child picks up the half-downloaded file instead of starting over, and the row
  goes back to running with the byte count continuing from where it stopped. The sentence now says
  only what the button cannot: the file is kept and a retry resumes it.
- **One row per pack.** Queuing six packs shows six rows at once, in the order they will run, each
  one queued and saying which pack it is waiting behind, instead of a single row called "6 packs"
  that could not say which pack broke. Every row is a job, so every row is retryable by the same
  path, and a failure names the pack it belongs to.
- **One starter for every import.** The four places that built a command inline - the file import,
  the sheet's single pack, the sheet's queue, and the mod download - now build a small argument
  list and hand it to one function. That is what lets a row keep the job it ran, which is what the
  retry button re-runs.

Checked on Linux: the whole suite, clippy and fmt pass on the tagged commit, and the release is
published by the pipeline from that tag. A window test fails an import, starts another, and checks
that a failed row offers retry only when it kept its job; the retry itself is pressed on the
released binary and framed.

What I have not run: anything on Windows, Microsoft sign-in, CurseForge with a real key, log
sharing to mclo.gs, Bedrock with a real APK, and the graphics-backend check that needs a real GPU.
docs/MANUAL-CHECKS.md lists each with what to do and what you should see. A failure that happens
after a pack has written half its files is still not driven. The frames were taken under a
software display from the released Linux binary in a 980-wide window, so how it looks on a real
compositor is still unverified.

## 0.1.50

A failed row says what to do, and its button says what it does.

- **The sentence names the action.** It used to say a retry resumes the kept file, which left a
  person to work out that the retry is the download button they pressed before. It reads "a
  half-downloaded file is kept, so pressing the download again picks up where it stopped" now.
- **A failed row's button says "dismiss".** Nothing is running to cancel at that point; the button
  takes the row off the page. A row that is still running keeps "cancel", and the queue rows keep
  it too, because those really are cancellable.
- **A comment claimed less than the code did.** The note on a failed import said the row stays until
  it is dismissed or another import into the same instance starts. A window test now fails an import,
  starts another into the same instance, and asserts both rows are still on the page - so the comment
  was corrected rather than the behaviour.

Checked on Linux: the whole suite, clippy and fmt pass on the tagged commit, and the release is
published by the pipeline from that tag.

What I have not run: anything on Windows, Microsoft sign-in, CurseForge with a real key, log
sharing to mclo.gs, Bedrock with a real APK, and the graphics-backend check that needs a real GPU.
docs/MANUAL-CHECKS.md lists each with what to do and what you should see. A failure that happens
after a pack has written half its files is still not driven. The frames were taken under a
software display from the released Linux binary in a 980-wide window, so how it looks on a real
compositor is still unverified.

## 0.1.49

A failed download shows the file and the host, not the download link.

- **The row no longer prints the address.** A failure read "error: <full path>: <full url>: ...". A
  mirror url can carry a signed token in its query and a destination path can name the account, and
  these rows end up in screenshots. The row shows the file name and the host now: "error:
  DistantHorizons-3.4.1-1.21.4-fabric-neoforge.jar: cdn.modrinth.com: error decoding response body;
  a half-downloaded file is kept so a retry resumes it; ...". The log still records the full link.
- **A test holds it.** A download test with a synthetic "?token=deadbeef" asserts the sentence
  carries neither the token nor the query, and does not carry the folder; it was seen failing on the
  old text first. A failure that names a url now names the host, so the nested http error cannot put
  the link back underneath.
- **A failed row stays when the next job starts.** A window test fails an import, starts another job,
  and asserts both rows are on the page. The sentence the row shows says it stays, so a check holds
  that now instead of two frames.

Checked on Linux: the whole suite, clippy and fmt pass on the tagged commit, and the release is
published by the pipeline from that tag.

What I have not run: anything on Windows, Microsoft sign-in, CurseForge with a real key, log
sharing to mclo.gs, Bedrock with a real APK, and the graphics-backend check that needs a real GPU.
docs/MANUAL-CHECKS.md lists each with what to do and what you should see. A failure that happens
after a pack has written half its files is still not driven. The frames were taken under a
software display from the released Linux binary in a 980-wide window, so how it looks on a real
compositor is still unverified.

## 0.1.48

A failed download names the file once and the address once.

- **The reason said the address twice.** A failed transfer read "<file>: <address>: <address>: http
  404" - the address was added once where the attempt failed and again where the run wrapped it up,
  so a sentence with three facts in it took five lines on the activity page. It reads "<file>:
  <address>: http 404" now: one file, one address, one reason.
- **The row keeps its order.** The reason, then the file that was kept for a retry, then what
  stayed - unchanged from 0.1.47, now short enough to be read at 980 wide without wrapping to five
  lines.

Checked on Linux: the whole suite, clippy and fmt pass on the tagged commit, and the release is
published by the pipeline from that tag. A new check in the download tests fails if the sentence
names the file or the address more than once; it was seen failing on the old text - "<file>: <url>:
<url>: http 404" - before the fix.

What I have not run: anything on Windows, Microsoft sign-in, CurseForge with a real key, log
sharing to mclo.gs, Bedrock with a real APK, and the graphics-backend check that needs a real GPU.
docs/MANUAL-CHECKS.md lists each with what to do and what you should see. A failure that happens
after a pack has written half its files is still not driven. The frames were taken under a
software display from the released Linux binary in a 980-wide window, so how it looks on a real
compositor is still unverified.

## 0.1.47

A failed download leads with the reason, and the sentence about the file a retry resumes is on a
line where it can be read.

- **The row no longer says "failed" twice.** 0.1.46 removed the doubling but the sentence after the
  state column still began with "failed: error: ...". The state column carries the word, so the
  sentence starts at the reason now: "error: <file>: the download stopped after 30 s ...". The page
  status line, which has no state column, still says "failed".
- **The kept-file clause comes right after the reason.** A download that dies mid-file keeps its
  half-written file and a retry resumes it; that is the part a person needs at that moment, and at
  980 wide the single elided line cut it off. It now follows the reason, before the sentence about
  the instance staying.
- **A failed row wraps onto a second line.** The sentence gets its own full-width line under the
  name, the state and the cancel, so the whole of it is readable at a narrow width instead of being
  elided at the window edge. A row that is still running keeps one line, because its detail is
  counts and a file name and those fit.

Checked on Linux: the whole suite, clippy and fmt pass on the tagged commit, and the release is
published by the pipeline from that tag. The window suite now fails if the row repeats the state
word or puts the kept-file clause after the instance clause, so the shape is held by a check and
not only by the frames.

What I have not run: anything on Windows, Microsoft sign-in, CurseForge with a real key, log
sharing to mclo.gs, Bedrock with a real APK, and the graphics-backend check that needs a real GPU.
docs/MANUAL-CHECKS.md lists each with what to do and what you should see. A failure that happens
after a pack has written half its files is still not driven. The frames were taken under a
software display from the released Linux binary in a 980-wide window, so how it looks on a real
compositor is still unverified.

## 0.1.46

The failure row says the reason once.

- **A failed row read "failed  failed: failed: error: ...".** The importer's own sentence already
  starts with "failed: " and the row prints the state word in its own column, so 0.1.45's row said
  it three times and pushed the actual reason off the end of the line. The sentence is stripped of
  that prefix before the row is built, so a failed import reads "failed" in the state column and the
  reason after it.

Checked on Linux: the whole suite, clippy and fmt pass on the tagged commit, and the release is
published by the pipeline from that tag. The doubling was seen in the 0.1.45 release frames - a
failed import of a 12 MB pack against a closed proxy, row "qf1.mrpack  failed  failed: failed:
error: /data/tmp/w38/instances/failedpack-1/m..." - and the same run is repeated against this
build's binary for the frames below.

What I have not run: anything on Windows, Microsoft sign-in, CurseForge with a real key, log
sharing to mclo.gs, Bedrock with a real APK, and the graphics-backend check that needs a real GPU.
docs/MANUAL-CHECKS.md lists each with what to do and what you should see. A failure that happens
after a pack has written half its files is still not driven. The frames were taken under a
software display from the released Linux binary in a 980-wide window, so how it looks on a real
compositor is still unverified.

## 0.1.45

A failed install says so instead of vanishing, and it does not leave an empty instance behind.

- **The failure sentence was always there and was being thrown away with the row.** Every import ends by removing its activity row, whether it worked or not, so a pack that failed took its own message with it: the page went back to "nothing running", the sheet's line cleared, and the only trace was an instance folder with nothing in it. A failed import keeps its row now, with the reason the importer gave, until it is dismissed or another import starts in that instance. A failed mod download gets the same row, and its sentence says the half-downloaded file is kept so a retry resumes it, so the file on disk is explained rather than mysterious.
- **Cleanup after a failure follows the rule cancel already used.** Only the folder the importer itself named may be removed, and only when that import created it. An instance that existed before the import started, or the destination of an import into an existing instance, is never touched. Where ownership cannot be proved the folder stays and the sentence says where to look, because a folder left behind is an annoyance and a folder deleted that was not ours is not.
- **A queued batch reads the same on the mods tab as on the activity page.** The tab that started a batch said "importing <pack>..." for one the activity page was calling queued; both take their words from the batch's own row now.
- **A failed import no longer counts as an instance.** The half-built folder used to stay in the list, so a failed install looked like a sixth instance with nothing in it.

Checked on Linux: the whole suite, clippy and fmt pass on the tagged commit, and the release is published by the pipeline from that tag. The defect was driven before it was fixed: with the proxy pointed at a closed port, importing a 12 MB pack left the status line "0.0 of 12.6 MB" for about five seconds, then nothing at all - no row, no message, and instances/queuedc-2 holding only instance.cfg, counted as an instance. The test that covers it failed first against the old behaviour with "a failed import keeps its row: left: 0, right: 1" and passes with the fix.

What I have not run: anything on Windows, Microsoft sign-in, CurseForge with a real key, log sharing to mclo.gs, Bedrock with a real APK, and the graphics-backend check that needs a real GPU. docs/MANUAL-CHECKS.md lists each with what to do and what you should see. The failure path was driven through a refused connection and a stalled download; a failure that happens after a pack has written half its files was not driven. The frames for this release were taken under a software display from the released Linux binary in a 980-wide window, so how it looks on a real compositor is still unverified.

## 0.1.44

The browse sheet and the activity page say the same thing about a batch that has to wait.

- **A queued batch reads "queued" on both screens, in the same words.** Pressing "install selected" while another pack was installing started a batch the activity page called "queued  waiting for essential-sodium to finish" and the sheet called "installing 1 pack…". One batch, two answers. The sheet takes its words from the batch's own row now: "queued: waiting for essential-sodium to finish", and a batch with nothing ahead of it still reads "installing 1 pack…".
- **That sentence stays where it can be read.** The running batch's byte count owns the sheet's status line and rewrites it several times a second, so the queued sentence was gone before anyone could read it. The sheet keeps a note of its own for the batch it just started: the note holds the queued sentence, the running batch's bytes keep their line under it, and the note clears when the batch's turn comes.

Checked on Linux: the whole suite, clippy and fmt pass on the tagged commit, and the release is published by the pipeline from that tag. Seen in the window on the tree that became this build: a pack installing (essential-sodium: 3/44, 3.0 of 299.8 MB · mods/placeholder-api-3.2.0+26.3.jar) with a second pack ticked and pressed, the sheet reading "queued: waiting for essential-sodium to finish" above the running bytes, and the activity page carrying the same sentence on its own row.

What I have not run: anything on Windows, Microsoft sign-in, CurseForge with a real key, log sharing to mclo.gs, Bedrock with a real APK, and the graphics-backend check that needs a real GPU. docs/MANUAL-CHECKS.md lists each with what to do and what you should see. Cancelling the middle row of three imports is still not driven: the pack's jar is cached by the time it would be slow, so the imports finish before anything can queue. A pack install that fails was seen once leaving no row, no instance and no message once the sheet was closed, and it has not been reproduced since; a failing pack install may still be quiet. The frames for this release were taken under a software display from the released Linux binary in a 980-wide window, so how it looks on a real compositor is still unverified.

## 0.1.43

One tick cannot install the same pack twice.

- **The browse sheet clears its ticks when an install starts.** "Install selected" left every tick where it was, so pressing it a second time sent the pack that was already installing again. The queue ran the copy once the first finished and the app ended up with `essential-sodium` and `essential-sodium-2` from one ticked row, with nothing on screen saying why. The ticks clear when the press starts an install now, and what is installing is on the activity page, where it already had its own row with its own cancel. With nothing ticked the button is unavailable rather than ready and inert, and the sheet says "nothing selected" if the handler is reached with an empty selection.

Checked on Linux: the whole suite, clippy and fmt pass on the tagged commit, and the release is published by the pipeline from that tag. The duplicate was reproduced on 0.1.42 first: two presses of "install selected" over one ticked pack left two instance folders behind. On the tree that became this build, the same presses clear the tick and leave the button unavailable, a second press starts nothing, and the instances directory gained no second folder.

What I have not run: anything on Windows, Microsoft sign-in, CurseForge with a real key, log sharing to mclo.gs, Bedrock with a real APK, and the graphics-backend check that needs a real GPU. docs/MANUAL-CHECKS.md lists each with what to do and what you should see. Of the three import cases 0.1.42 left open: three imports at once were driven and the last queued row was cancelled (not the middle one); a queued import cancelled while the running one was a mod download was driven; and a second batch started from the browse sheet with one already in flight was driven, and it queues behind the first with its own row, its own "waiting for essential-sodium to finish" and its own cancel. Cancelling the middle row of three is still not driven, because the pack's jar is cached by then and the imports finish too fast to queue. One failed pack install was seen leaving no row, no instance and no message with the sheet closed; it could not be reproduced, so a pack install that fails may still be quiet, and that is the next thing to pin down. The frames for this release were taken under a software display from the released Linux binary in a 980-wide window, so how it looks on a real compositor is still unverified.

## 0.1.42

Starting a second install while the first one is still running.

- **Two installs, two rows, and the second one waits its turn.** Starting a pack install while another was running put both imports on one row: its name, its bytes and its cancel were whichever import printed last, so cancelling it stopped one import and left the other writing into an instance the page no longer showed. Each import has its own row now, with its own state and its own cancel. The one holding the importer reads "installing" and leads with the bytes it has written; the one behind it reads "queued" and "waiting for slowpack3.mrpack to finish" until its turn comes. Cancelling a queued row takes the row away, starts nothing, and says so: "cancelled slowpack2.mrpack before it started; nothing was downloaded". A queued import has no folder and no download of its own, so nothing is left behind, and the instance list stays what it was. When the running install finishes, the next one starts by itself and the page goes back to empty when the last one is done.

Checked on Linux: the whole suite, clippy and fmt pass on the tagged commit, and the release is published by the pipeline from that tag. Both installs were driven in the window on the tree that became this build, against a throttled local pack server: two rows with the second queued and naming the first, the bytes moving on the running row, a queued cancel that removed its row and started nothing, and, in a separate run, the queued install starting by itself once the first finished and landing as its own instance. The instances directory was read while the second import was queued and again after its cancel: no folder and no .part for it either time.

What I have not run: anything on Windows, Microsoft sign-in, CurseForge with a real key, log sharing to mclo.gs, Bedrock with a real APK, and the graphics-backend check that needs a real GPU. docs/MANUAL-CHECKS.md lists each with what to do and what you should see. Three or more imports at once were not driven, only two; a queued import cancelled while the running one is a mod download rather than a pack install was not driven; and starting a second batch from the Modrinth browse sheet, which puts one row on the page for a batch of packs, was not driven either. The frames for this release were taken under a software display from the released Linux binary in a 980-wide window, so how it looks on a real compositor is still unverified.

## 0.1.41

A pack install you can stop, and a mods list you can search.

- **The version suggestions close when you click away.** Typing a version opened the
  suggestion list and it stayed there over the rest of the page, so the loader tabs and
  the buttons under it could not be reached without pressing Esc first. Clicking anywhere
  else on the page closes it now; Esc and picking a row still do.

- **A cancelled pack install removes the instance it made, and says "cancelled".** Two
  things were wrong on the mods tab's import path. The importer names the instance it is
  building on its output, and that reader never picked the name up, so a cancel had no
  instance it was allowed to touch and left a half-built folder behind while saying
  "something may be unfinished". It parses the name now, and it removes only that path,
  never an instance that was there before the import started; the .part file goes with it.
  A cancel was also reported as "failed: files 0/1" when the import was cancelled rather
  than failing, and the row says "cancelled".

- **The install row shows the bytes while a file streams.** A single 2 MB file sat on
  "files 0/1" from start to finish, which looks like nothing is happening. The importer
  prints the bytes it has written, and the row leads with them: "0.3 of 2.1 MB ·
  mods/slow.jar". When a pack does not declare its file sizes the row falls back to the
  file count, which is all that is known.

- **A filter on the mods tab, counted like the instances list.** The mods tab listed every
  jar with no way to find one. It has a filter box in the same place the instances list
  keeps its own, matching a mod's name, its version and its file name, and a count that
  reads "2 mods", "1 of 2 mods" or "0 of 2 mods" by the same rule. An empty tab and a
  filter that leaves nothing are now different messages: the tab used to say "no mods yet"
  over an instance holding two jars as soon as a query missed.

Checked on Linux: the whole suite, clippy and fmt pass on the tagged commit, and the
release is published by the pipeline from that tag. The click-away, the cancel, the
bytes row and the mods filter were all seen in the window on the tree that became this
build, from the debug binary: the cancel removed the instance it made and left the three
that existed before it, with no .part left on disk; the row read "0.3 of 2.1 MB" while a
throttled pack streamed; the filter read "1 of 2 mods" over the one jar that matched and
"Nothing matches zzz" over the instance's two. The version suggestions were checked at
760 wide as well as 980, because the list is the widest thing the sheet draws.

What I have not run: anything on Windows, Microsoft sign-in, CurseForge with a real key,
log sharing to mclo.gs, Bedrock with a real APK, and the graphics-backend check that
needs a real GPU. docs/MANUAL-CHECKS.md lists each with what to do and what you should
see. The mods filter was driven over a two-mod instance: how it behaves at 340 mods is
not measured, and the count is the only thing that changes with the size of the list.
Multi-import tracking is not in this build. The frames for this release were taken under
a software display from the released Linux binary in a 980-wide window, so how it looks
on a real compositor is still unverified.

## 0.1.40

Two places where the window knew something the person did not.

- **A settings save says whether it saved.** Every settings control wrote silently: change a preset or a number, press save, and nothing on the page moved, so the only way to know it took was to leave the page and come back. Both setting handlers now compare the value before and after the write and put "saved" or "nothing changed" on the message row, which also stops a dead click looking like a save.

- **The instance header counts what the filter leaves.** A filtered list still said "4 instances" over the one row that matched, which reads like a miscount. It says "1 of 4 instances" while the filter hides something and stays "4 instances" when it hides nothing, and the same label is set after a delete. Renaming an instance with a filter on used to drop the filter: the list went back to every instance while the box still held the query, so a row renamed out of the match stayed on screen. It re-applies the filter that is on screen now.

Checked on Linux: the whole suite, clippy and fmt pass on the tagged commit, and the release is published by the pipeline from that tag. Both fixes were seen in the window on the tree that became this build. The rename path was checked three ways: with no filter, under a filter where the row left the list and the header went from "2 of 4" to "1 of 4", and on disk, where the folder does not follow the name (the id is the folder, so a second rename still finds it). The delete two-press was checked on an instance that held a world: the button armed to "sure? worlds too", the second press removed the instance, and the world went with it.

What I have not run: anything on Windows, Microsoft sign-in, CurseForge with a real key, log sharing to mclo.gs, Bedrock with a real APK, and the graphics-backend check that needs a real GPU. docs/MANUAL-CHECKS.md lists each with what to do and what you should see. The cancel of a pack install after the importer has named its instance is still not re-run, and the import sheets and closing a sheet mid-action were not reached this round either. A mods list still has no filter: the old launcher never had one, so this is not a port that went missing, and a pack with hundreds of mods is still found by scrolling. Found this round and not fixed: the version field suggestion list stays open when you click elsewhere on the page; Esc or picking a row closes it. The frames for this release were taken under a software display from the released Linux binary in a 980-wide window, so how it looks on a real compositor is still unverified.

## 0.1.39

What the window showed when the app was used instead of tested.

- **Check pins called an ordinary state a failure.** Pressing it on an instance with nothing pinned said "lockfile check failed: no lockfile yet, press pin mods first". Nothing had failed. It now says "nothing is pinned yet; press pin mods to pin this instance's files", and the failure wording stays for a check that really did fail.

- **The version and loader controls sat on the fold.** The version field, apply version and the five loader tabs were the last thing in the instance body, and the message row takes its height off that body, so with a message up on a 980x640 window the fold cut the field through the glyphs and the tabs were gone, with the action row sitting right under the cut. The block now comes first, above the facts grid: a short window cuts numbers instead of controls. Seen at 980x640 and at 760x640 with a message up.

- **The About page cut its own attribution.** A long version string widened the left column past its share, pushed the "this install" panel past the right edge, cut its values mid-glyph with no ellipsis, and took the Slint logo, its version and the slint.dev link off the window with it. That attribution is the only one the app ships, so it has to be whole at every width the app supports. The left column now takes exactly what the panel leaves, the title elides before it can collide, the panel tail-elides its version so "0.1.38-dev+..." still says which version is running at 760, paths keep their middle elided, and the logo is 64px below 820 wide so the sentences beside it keep their lines. At 760 the logo, the "Made with Slint" mark, the Slint version, the link and the licence sentence are all in shot.

- **What the hunt found and what it did not.** Duplicate, back up instance, back up settings, the server page with no server set up, the bedrock page with nothing imported, the accounts page with no account and the settings page at 980 were driven and read correctly. The three defects above are what the same pass found, and they were all found by using the window, not by reading the code.

Checked on Linux: the whole suite, clippy and fmt pass on the tagged commit, and the release is published by the pipeline from that tag. Each of the three fixes was seen in the window on the tree that became this build, at 980x640 and, for the layout ones, at 760x640 as well.

What I have not run: anything on Windows, Microsoft sign-in, CurseForge with a real key, log sharing to mclo.gs, Bedrock with a real APK, and the graphics-backend check that needs a real GPU. docs/MANUAL-CHECKS.md lists each with what to do and what you should see. A Technic pack from somebody's own Solder (--solder), and a Technic build that does name its Forge version, are still untested. Self-update's wrong-checksum refusal and its Windows and macOS paths are unrun. The cancel of a pack install after the importer has named its instance was still not re-run on a released build: at 8 KB/s the pack never named its instance before the cancel landed. The frames for this release were taken under a software display from the released Linux binary in a 980-wide window, so how it looks on a real compositor is still unverified.

## 0.1.38

An install you can see and stop.

- **A row on the activity page, and a cancel on it.** A pack install or a mod download used to live only inside the sheet that started it: closing the sheet lost it from view, and nothing could stop it. Every install now goes up on the activity page the moment it starts, naming the instance and what it is fetching, with cancel on the row. Closing the sheet leaves the row there, and the list refreshes when the install finishes.

- **Cancel stops the child before it removes anything.** It used to send one signal, delete the folder and say "stopped" while the importer could still be writing into it. It now sends INT, then TERM, then KILL, waiting between them, and if the process survives all three it removes nothing and says it could not stop it.

- **What cancel says, per path.** A pack install creates an instance, so cancelling it removes that partial instance: "stopped 1 min 26 s; the half-built instance was removed". A cancel before the importer has named the instance it is building removes nothing: "stopped 8 s, at downloading fabulously-optimized; nothing was left behind", or "something may be unfinished. Check the instance list before you play" when a folder did appear. A mod download, and any import into an instance that already exists, is not the app's to delete: "stopped 6 s, at downloading iris; fab is still there and whatever landed stays".

- **Ownership comes from the importer, not from a difference.** The instances before and after an install can show that something appeared; they cannot show who made it. The importer names the exact instance path it is building when it starts, and only that path is ever removed. Checked live: a pack install cancelled with a second instance created during it removed only the cancelled import's partial, and the second instance and every existing one stayed.

- **The sentences have tests, and one of them caught a bug in this work.** The first version decided "nothing was left behind" by reading the instance list, which does not show a half-built folder, so it would have said that over a partial folder on disk. It reads the instances directory now.

Checked on Linux: the whole suite, clippy and fmt pass on the tagged commit, and the release is published by the pipeline from that tag. The ownership check was run live on the build before this one, where the code that decides what to remove is unchanged; on this build the early cancel and the mod download paths were run live, and every instance was still there afterwards.

What I have not run: anything on Windows, Microsoft sign-in, CurseForge with a real key, log sharing to mclo.gs, Bedrock with a real APK, and the graphics-backend check that needs a real GPU. docs/MANUAL-CHECKS.md lists each with what to do and what you should see. A Technic pack from somebody's own Solder (--solder), and a Technic build that does name its Forge version, are still untested. Self-update's wrong-checksum refusal and its Windows and macOS paths are unrun. A cancel of a pack install after the importer has named its instance was not re-run on this build itself; the code that decides what to remove is unchanged from the build where it was run. The frames for this release were taken under a software display from the released Linux binary in a 980-wide window, so how it looks on a real compositor is still unverified.

## 0.1.37

A finished download no longer reports a live server as stopped.

- **The page could offer start while a server was answering.** Every job the page started was treated as the server, so when the geyser download finished the buttons went back to "start" with the server still up: stop was gone, and taking start collided on port 25565. Only the child that is the server changes that state now. It was found in the window, in the frame taken right after pressing geyser, and it is the kind of thing that makes an app look broken.

- **Geyser can be added while the server runs.** The line under the buttons used to read "a server is running here, so set up and geyser are muted: press stop in the row above first", so adding Bedrock meant stopping a server people were playing on. geyser only writes `plugins/`, which the server reads when it starts, so the button stays live and the line says what happens: "geyser can be added now; it applies on the next start." set up still waits for stop, because it replaces the jar underneath a running server.

- **Checked in the window against a real Paper server.** A 1.21.1 Paper server was set up and started, and with it running geyser was pressed: Geyser-Spigot.jar and floodgate-spigot.jar were written to plugins/ while the server stayed up and loaded neither, the page said it applies on the next start, and after stop and start Paper loaded Geyser-Spigot 2.12.2-SNAPSHOT and floodgate 2.2.5-SNAPSHOT. The Geyser notes now say to restart the server if it is already running, not only to start it once.

- **The new line has a test that fails without it.** It asserts the running line says geyser can be added and when it takes effect, that a vanilla server never gets that sentence, and that the running line still does not mention the EULA. Run against the old wording, it fails with the old sentence in the message.

Checked on Linux: the whole suite, clippy and fmt pass on the tagged commit, and the release is published by the pipeline from that tag.

What I have not run: anything on Windows, Microsoft sign-in, CurseForge with a real key, log sharing to mclo.gs, Bedrock with a real APK, and the graphics-backend check that needs a real GPU. docs/MANUAL-CHECKS.md lists each with what to do and what you should see. A Technic pack from somebody's own Solder (--solder), and a Technic build that does name its Forge version, are still untested. Self-update's wrong-checksum refusal and its Windows and macOS paths are unrun. A Bedrock player joining through Geyser is unverified: the plugins loaded on a Paper server here, but no Bedrock client has connected. The frames for this release were taken under a software display from the released Linux binary in a 980-wide window, so how it looks on a real compositor is still unverified.

## 0.1.36

The activity page says how long the download has left.

- **A time left, in the line above the rows.** While files are coming it reads "Alpha Long Instance Name, running since 22:54 - about 4 min left". It is a sentence there rather than a column in a row, because a sentence in the header cannot take width from a name, a count or a button: the row is exactly as 0.1.35 left it, at 760 and at 980.

- **Silent when it cannot be honest.** Nothing is said until eight seconds and two megabytes have gone by, because two readings a second apart are not a rate. The rate is the last three seconds rather than the average since the start, so a burst of small files at the beginning cannot keep an optimistic number alive, and if the rate has halved or doubled it keeps the last honest words instead of jumping. Minutes are floored: 3:40 reads "about 3 min", never 4, the same rule as the counts.

- **The line names the launch the way the row does.** It said "last launch: alpha" above a row reading "Alpha Long Instance Name", because 0.1.33 gave the row the instance's own name and left this line on the id. With the words "last launch:" gone it also fits on one line at 760 with the longest name, so the rows below do not move when the estimate appears.

- **A red run now says which job went red.** The workflow ends with a line naming every job that did not succeed, "run summary: build-macos=cancelled" for example, and when something was cancelled it says that a cancelled job never ran, so its artifact was not built. It cannot fail a run. That is what the three red pushes on 2026-12-18 were: a macOS runner that never arrived, while every test passed.

- **Five things the docs called open are closed**, each with the test or file that proves it: an image inside a link in a mod description (image_inside_link_vanishes in kokomc/src/markdown.rs), the get-mods search box taking focus when the sheet opens, both sheets' focus traps, no TODO or FIXME left anywhere in the tree, and the Technic and ATLauncher imports that `kokomc import` already takes by name.

Checked on Linux: the whole suite, clippy and fmt pass on the tagged commit, and the release is published by the pipeline from that tag.

What I have not run: anything on Windows, Microsoft sign-in, CurseForge with a real key, log sharing to mclo.gs, Bedrock with a real APK, and the graphics-backend check that needs a real GPU. docs/MANUAL-CHECKS.md lists each with what to do and what you should see. A Technic pack from somebody's own Solder (--solder), and a Technic build that does name its Forge version, are still untested. Self-update's wrong-checksum refusal and its Windows and macOS paths are unrun. The frames for this release were taken under a software display from the released Linux binary in a 980-wide and a 760-wide window, so how it looks on a real compositor is still unverified.

## 0.1.35

The name keeps enough room to be told apart.

- **The ceiling was only half of it.** 0.1.34 capped the detail column so the counts would stop eating the row, and the frame showed what that left: the name went to its 60px floor and read "Alpha ..." while the row had a hundred pixels going spare. A floor is what a name gets when the row has no room, not what it gets when it has.

- **The name has a floor of its own now**, 100px on a task row, and the detail's ceiling comes down to 180px, which still holds the widest real counts. What that buys is a name you can tell apart from another one - "Alpha Long I..." against "Alpha Two..." - not a long name that fits. The rule is written into the row: the buttons keep their room, then the state, then the counts, then the name, then the file.

- **The checksum list covers every file in the release.** SHA256SUMS.txt has one line per payload on the page, the macOS build included, and the list is checked against the page before the release is called done.

Checked on Linux: the whole suite, clippy and fmt pass on the tagged commit, and the release is published by the pipeline from that tag.

What I have not run: anything on Windows, Microsoft sign-in, CurseForge with a real key, log sharing to mclo.gs, Bedrock with a real APK, and the graphics-backend check that needs a real GPU. docs/MANUAL-CHECKS.md lists each with what to do and what you should see. A Technic pack from somebody's own Solder (--solder), and a Technic build that does name its Forge version, are still untested. Self-update's wrong-checksum refusal and its Windows and macOS paths are unrun. The frames for this release were taken under a software display from the released Linux binary in a 980-wide and a 760-wide window, so how it looks on a real compositor is still unverified.

## 0.1.34

The detail column stops eating the instance name.

- **A ceiling as well as a floor.** 0.1.32 and 0.1.33 gave the counts a minimum width so the numbers would stop being cut. A detail line that takes its whole preferred width still leaves the name nothing, and at 760 the running row read "Alpha ..." with its counts and both buttons on it. The column is clamped now - 210px on a task row - so the counts stay whole, the buttons stay on the row, and the name gets what is left. At 980 the file name still fits behind the counts; at 760 it is the first thing to go, as it should be.

- **What the order is.** A control never loses to text. When the row runs out of width: buttons keep their room, then the state word, then the counts, then the name, then the file. This release is that order actually enforced rather than merely intended.

Checked on Linux: the whole suite, clippy and fmt pass on the tagged commit, and the release is published by the pipeline from that tag.

What I have not run: anything on Windows, Microsoft sign-in, CurseForge with a real key, log sharing to mclo.gs, Bedrock with a real APK, and the graphics-backend check that needs a real GPU. docs/MANUAL-CHECKS.md lists each with what to do and what you should see. A Technic pack from somebody's own Solder (--solder), and a Technic build that does name its Forge version, are still untested. Self-update's wrong-checksum refusal and its Windows and macOS paths are unrun. The frames for this release were taken under a software display from the released Linux binary in a 980-wide and a 760-wide window, so how it looks on a real compositor is still unverified.

## 0.1.33

An activity row names the instance, not the verb.

- **"launch survival" is "Survival".** The running row said "launch <name>" while the queued rows under it said just the name, and at 760 the word "launch" cost seven characters of a name that was already down to six: the row read "launch forge..." beside a queue row that could say the whole thing. The row uses the instance's own name now, and its state column still says what it is doing.

- **A row with no instance behind it still names something.** If the folder is gone, the row falls back to the id, which is all there is.

Checked on Linux: the whole suite, clippy and fmt pass on the tagged commit, and the release is published by the pipeline from that tag.

What I have not run: anything on Windows, Microsoft sign-in, CurseForge with a real key, log sharing to mclo.gs, Bedrock with a real APK, and the graphics-backend check that needs a real GPU. docs/MANUAL-CHECKS.md lists each with what to do and what you should see. A Technic pack from somebody's own Solder (--solder), and a Technic build that does name its Forge version, are still untested. Self-update's wrong-checksum refusal and its Windows and macOS paths are unrun. The frames for this release were taken under a software display from the released Linux binary in a 980-wide and a 760-wide window, so how it looks on a real compositor is still unverified.

## 0.1.32

The counts fit a narrow row, and a control still never loses to text.

- **Whole megabytes, and never rounded up.** The row reads "3941/3948 · 882/917 MB" now instead of "3941/3948 files, 882.7 MB of 917.7 MB", and it no longer says "downloaded" in front of them, because the row already says running. Truncated, not rounded: a progress reading that rounds up claims more has moved than has, and on a long download that is the one number a person is watching.

- **The column keeps 210px, the name keeps the rest.** The widest real reading (a total over a gigabyte, "1234/3948 · 1024/1301 MB") needs about 207px at the size the row uses, so the counts stay whole at 760 and both of the running row's buttons stay on it with a long instance name. What gives way is the file name, then the instance name.

- **This supersedes the row layout of 0.1.30 and 0.1.31.** 0.1.30 gave the detail line a 240px minimum and pushed the pause button off the row at 760; 0.1.31 shortened the counts but left the word "downloaded" in them, which squeezed the instance name to six characters. Both are replaced by what is described above.

Checked on Linux: the whole suite, clippy and fmt pass on the tagged commit, and the release is published by the pipeline from that tag.

What I have not run: anything on Windows, Microsoft sign-in, CurseForge with a real key, log sharing to mclo.gs, Bedrock with a real APK, and the graphics-backend check that needs a real GPU. docs/MANUAL-CHECKS.md lists each with what to do and what you should see. A Technic pack from somebody's own Solder (--solder), and a Technic build that does name its Forge version, are still untested. Self-update's wrong-checksum refusal and its Windows and macOS paths are unrun. The frames for this release were taken under a software display from the released Linux binary in a 980-wide and a 760-wide window, so how it looks on a real compositor is still unverified.

## 0.1.31

A row gives up words before numbers, and never a button.

- **A control never loses to text.** 0.1.30 gave the detail line a minimum width so the counts would stop being the thing that got cut. At 760 that minimum pushed the pause button half off the running row, and a button half off the edge is worse than a missing file name. The order is fixed now: the buttons keep their room, then the state word, then the counts, then the file name.

- **The counts say the same thing in less room.** They read "3938/3948 · 878.1/917.7 MB" instead of "3938/3948 files, 878.1 MB of 917.7 MB". Every number is whole; the words "files" and "of" are what went. The detail line's minimum is 185px now, which leaves both buttons on the row at 760 with a long instance name, and the file name elides before any number does.

Checked on Linux: the whole suite, clippy and fmt pass on the tagged commit, and the release is published by the pipeline from that tag.

What I have not run: anything on Windows, Microsoft sign-in, CurseForge with a real key, log sharing to mclo.gs, Bedrock with a real APK, and the graphics-backend check that needs a real GPU. docs/MANUAL-CHECKS.md lists each with what to do and what you should see. A Technic pack from somebody's own Solder (--solder), and a Technic build that does name its Forge version, are still untested. Self-update's wrong-checksum refusal and its Windows and macOS paths are unrun. The frames for this release were taken under a software display from the released Linux binary in a 980-wide and a 760-wide window, so how it looks on a real compositor is still unverified.

## 0.1.30

A row that keeps its numbers when the window is narrow.

- **The counts stop being the part that gets cut.** At 760 an activity row read "12.3 MB of 52..." and "3941/394..." - the progress, which is what a person is watching, was what elided, while the file name behind it survived. The counts hold a width of their own now and the file name is what elides when there is not room for both. A queued row that is fetching reads the same way.

- **Pause sits on the row while files move, at both widths.** That was already true; 0.1.29's frames made it look otherwise because the two widths were photographed at different stages. Pause belongs to a launch that is still fetching, and a launch whose game is up offers stop only, because the game itself is never paused. Both widths are photographed in the same stage now.

Checked on Linux: the whole suite, clippy and fmt pass on the tagged commit, and the release is published by the pipeline from that tag.

What I have not run: anything on Windows, Microsoft sign-in, CurseForge with a real key, log sharing to mclo.gs, Bedrock with a real APK, and the graphics-backend check that needs a real GPU. docs/MANUAL-CHECKS.md lists each with what to do and what you should see. A Technic pack from somebody's own Solder (--solder), and a Technic build that does name its Forge version, are still untested. Self-update's wrong-checksum refusal and its Windows and macOS paths are unrun. The frames for this release were taken under a software display from the released Linux binary in a 980-wide and a 760-wide window, so how it looks on a real compositor is still unverified.

## 0.1.29

A row that says what really happened, and a download that runs beside a game.

- **A cancelled fetch is not play time.** A launch stopped while it was still fetching files said "ran 3 s" on the activity row, which reads as three seconds of play beside a game that never started. It says "stopped after 3 s" now. A launch stopped once the game was up still says "ran ...", because that is time played.

- **The next launch fetches its files while a game is open.** The slot is held by the game, not by the line. Pressing play behind a running game used to leave the request doing nothing until the game ended; the head of the line now starts fetching its files at once, through the same prepare phase a real launch runs, and only the game start waits for the slot. The row says "fetching" with the counts and the file it is on, then "ready" with what it is waiting for. Still one game at a time.

- **Cancel ends the fetch it started.** A request cancelled while it was fetching had a process of its own; it gets the same Ctrl+C a launch gets, so the files it already has are kept, and the row goes.

- **Play on the game that is already running says so.** It used to queue a second launch of the same game, which would have started a second copy after the first stopped. It answers "already running" now.

- **Cancelling a download needs another go.** A download cancelled part way keeps what it fetched, leaves the instance at "never played", and starts no half-launch. Playing it again fetches only what is left and starts. That is what cancelling a download means, not a broken state, and it is written down here so it does not read as one.

Checked on Linux: the whole suite, clippy and fmt pass on the tagged commit, and the release is published by the pipeline from that tag.

What I have not run: anything on Windows, Microsoft sign-in, CurseForge with a real key, log sharing to mclo.gs, Bedrock with a real APK, and the graphics-backend check that needs a real GPU. docs/MANUAL-CHECKS.md lists each with what to do and what you should see. A Technic pack from somebody's own Solder (the --solder flag), and a Technic build that does name its Forge version, are still untested. Self-update's wrong-checksum refusal and its Windows and macOS paths are unrun. The frames for this release were taken under a software display from the released Linux binary in a 980-wide and a 760-wide window, so how it looks on a real compositor is still unverified. The fetch beside a game was photographed on Linux only: that two launches share one libraries folder without a file going wrong mid-copy is what Windows would test.

## 0.1.28

One action, one word, and a row that does not claim a game is playing when nothing is.

- **The card's button follows the launch.** It said "cancel" for a whole launch, including while the game was already up, where the activity row's button for the same launch said "stop". The word now comes from the same stage the row reads: while files are still being fetched it says "cancel", because nothing is lost, and once the game is up it says "stop".

- **"playing now" only while this window is running it.** 0.1.27 asked the last-launch record, which a closed or killed launcher leaves saying "running" - so after closing kokomc mid-game the activity page said "playing now" beside a game that was not running. The row asks the window's own running instance now, and a stale record cannot make it lie.

Checked on Linux: the whole suite, clippy and fmt pass on the tagged commit, and the release is published by the pipeline from that tag.

What I have not run: anything on Windows, Microsoft sign-in, CurseForge with a real key, log sharing to mclo.gs, Bedrock with a real APK, and the graphics-backend check that needs a real GPU. docs/MANUAL-CHECKS.md lists each with what to do and what you should see. A Technic pack from somebody's own Solder (the --solder flag), and a Technic build that does name its Forge version, are still untested. Self-update's wrong-checksum refusal and its Windows and macOS paths are unrun. The frames for this release were taken under a software display from the released Linux binary in a 980-wide and a 760-wide window, so how it looks on a real compositor is still unverified.

## 0.1.27

A running instance no longer reads as "never played".

- **What was wrong.** Play time is written when a game exits, so for the whole session the instance in front of you still had a stored count of zero, and the list and the recently played rows said "never played" about the game that was playing. The screen knew something and said the opposite.

- **What it says now.** A row asks the launcher's own last-launch record what is running: that instance reads "playing now", and every other row keeps its stored count. When the game exits, the row goes back to what was played, which now includes the session.

Checked on Linux: the whole suite, clippy and fmt pass on the tagged commit, and the release is published by the pipeline from that tag.

What I have not run: anything on Windows, Microsoft sign-in, CurseForge with a real key, log sharing to mclo.gs, Bedrock with a real APK, and the graphics-backend check that needs a real GPU. docs/MANUAL-CHECKS.md lists each with what to do and what you should see. A Technic pack from somebody's own Solder (the --solder flag), and a Technic build that does name its Forge version, are still untested. Self-update's wrong-checksum refusal and its Windows and macOS paths are unrun. The frames for this release were taken under a software display from the released Linux binary in a 980-wide and a 760-wide window, so how it looks on a real compositor is still unverified.

## 0.1.26

A second launch waits its turn instead of being refused, and the activity page is the panel.

- **The queue.** Pressing play while a game runs used to answer "a game is already running; stop it first" and do nothing. Now the request joins a queue, the activity page shows it as a queued row, and it starts on its own when the running game stops. A double click on the same instance still waits once, not twice.

- **The queued row.** One line: the instance, "queued", where it stands in the line ("next", "2 in line"), and one cancel button. A queued task has not started, so it can be cancelled and not paused. Cancelling takes it out of the line and it does not start.

- **What did not ship.** docs/TASKS-PANEL.md also describes a pack import that keeps going while a game runs, and a per-row time left computed from the bytes already moved. Neither is in this release. The panel, the queue and the states are.

Checked on Linux: the whole suite, clippy and fmt pass on the tagged commit, and the release is published by the pipeline from that tag.

What I have not run: anything on Windows, Microsoft sign-in, CurseForge with a real key, log sharing to mclo.gs, Bedrock with a real APK, and the graphics-backend check that needs a real GPU. docs/MANUAL-CHECKS.md lists each with what to do and what you should see. A Technic pack from somebody's own Solder (the --solder flag), and a Technic build that does name its Forge version, are still untested. Self-update's wrong-checksum refusal and its Windows and macOS paths are unrun. The frames for this release were taken under a software display from the released Linux binary in a 980-wide and a 760-wide window, so how it looks on a real compositor is still unverified.

## 0.1.25

The failed row gives up the time before it gives up the reason.

- **What 0.1.24 still got wrong.** It cut the reason to 26 characters so it would fit, and then put " · 0 s" on the end, which pushed the last two words back outside the column: the frame at 760 read "...ava is not a working Java · ..." with the timing dangling off the edge. A cap on one half of a string says nothing about the whole of it.

- **What it does now.** The whole line is measured against what the row holds at 760 wide. If it fits, it is shown with the time. If it does not, the time is dropped and the reason is cut to fit on its own, so the row reads "...ava is not a working Java" at both widths. The time is still in the dialog and the log, and the row's job is to say what went wrong.

Checked on Linux: the whole suite, clippy and fmt pass on the tagged commit, and the release is published by the pipeline from that tag.

What I have not run: anything on Windows, Microsoft sign-in, CurseForge with a real key, log sharing to mclo.gs, Bedrock with a real APK, and the graphics-backend check that needs a real GPU. docs/MANUAL-CHECKS.md lists each with what to do and what you should see. A Technic pack from somebody's own Solder (the --solder flag), and a Technic build that does name its Forge version, are still untested. Self-update's wrong-checksum refusal and its Windows and macOS paths are unrun. The frames for this release were taken under a software display from the released Linux binary in a 980-wide and a 760-wide window, so how it looks on a real compositor is still unverified.

## 0.1.24

The reason on a failed row fits the narrowest window, so it says the same thing at any width.

- **What 0.1.23 got half right.** It started cutting a reason from the front so that its end survived, but it handed the row 44 characters and the reason column at 760 holds about 30. The row then cut the end off again: the frame at 760 read ".../nonexistent/bin/java is not..." while the same row at 980 read "...is not a working Java". Keeping the end of a string only helps when the string fits.

- **What it does now.** The reason is cut to 30 characters, which fits at both widths, so a failed row reads "not a working Java · 0 s" at 980 and at 760 and does not change meaning with the window. The path and the full sentence stay in the dialog and the logs, where there is room for them; the row's job is to say what went wrong.

- **Also in this release.** docs/TASKS-PANEL.md records the decision for the tasks panel - a queue of tasks with per-row pause, cancel and retry - and docs/FEATURES.md points at it. Nothing of that panel is built yet; it is the next batch.

Checked on Linux: the whole suite, clippy and fmt pass on the tagged commit, and the release is published by the pipeline from that tag.

What I have not run: anything on Windows, Microsoft sign-in, CurseForge with a real key, log sharing to mclo.gs, Bedrock with a real APK, and the graphics-backend check that needs a real GPU. docs/MANUAL-CHECKS.md lists each with what to do and what you should see. A Technic pack from somebody's own Solder (the --solder flag), and a Technic build that does name its Forge version, are still untested. Self-update's wrong-checksum refusal and its Windows and macOS paths are unrun. The frames for this release were taken under a software display from the released Linux binary in a 980-wide and a 760-wide window, so how it looks on a real compositor is still unverified.

## 0.1.23

A reason and a file name keep their end when a row is too narrow; a count and a state keep their start.

- **What was wrong.** At 760 wide the failed-launch row read "error: /nonexistent/bin/java ..." and the part that says what is wrong - "is not a working Java" - was the part cut off. A long file name in a download row lost its name the same way, keeping the folder in front of it.

- **The rule now, per kind of text.** A reason or a file name is identified by its tail, so a row shortens those from the front and keeps the end, with a leading ellipsis: the failed row now reads ".../nonexistent/bin/java is not a working Java". A count, a state or a progress line is identified by its start - "downloaded 29/3948 files" says nothing useful backwards - so those are left alone and elide from the right as before. One helper decides which way a string is cut, and the tests cover both directions plus the case where nothing needs cutting.

Checked on Linux: the whole suite, clippy and fmt pass on the tagged commit, and the release is published by the pipeline from that tag.

What I have not run: anything on Windows, Microsoft sign-in, CurseForge with a real key, log sharing to mclo.gs, Bedrock with a real APK, and the graphics-backend check that needs a real GPU. docs/MANUAL-CHECKS.md lists each with what to do and what you should see. A Technic pack from somebody's own Solder (the --solder flag), and a Technic build that does name its Forge version, are still untested. Self-update's wrong-checksum refusal and its Windows and macOS paths are unrun. The frames for this release were taken under a software display from the released Linux binary in a 980-wide and a 760-wide window, so how it looks on a real compositor is still unverified.

## 0.1.22

A release page now carries its own notes, which is also what unbreaks the macOS job.

- **What went wrong on 0.1.21.** Its macOS job failed after it had already uploaded the tarball: the step that appends a line to the release body was refused with "body is too long (maximum is 125000 characters)". The page was being given all of RELEASE_NOTES.md, which grows by a section every release, so every page since the beginning has carried the whole history and the file had just passed the limit. The files on 0.1.21 are all there and correct; only that one job is red.

- **What changed.** The release step now cuts the newest section out of RELEASE_NOTES.md and publishes that as the page, so a page describes its own release and the file keeps the history. It fails before publishing if the cut comes out empty, if its first line does not name the tag being released, or if it is anywhere near the limit the append needs.

- **What this means for older pages.** They are untouched, as always - 0.1.21 and everything before it still show the full history. This release is the first whose page carries only its own notes.

Checked on Linux: the whole suite, clippy and fmt pass on the tagged commit, and the release is published by the pipeline from that tag.

What I have not run: anything on Windows, Microsoft sign-in, CurseForge with a real key, log sharing to mclo.gs, Bedrock with a real APK, and the graphics-backend check that needs a real GPU. docs/MANUAL-CHECKS.md lists each with what to do and what you should see. A Technic pack from somebody's own Solder (the --solder flag), and a Technic build that does name its Forge version, are still untested. Self-update's wrong-checksum refusal and its Windows and macOS paths are unrun. The frames for this release were taken under a software display from the released Linux binary in a 980-wide and a 760-wide window, so how it looks on a real compositor is still unverified.

## 0.1.21

Self-update and rollback were run against the real feed, and the docs now say so instead of asking someone to try it.

- **What was run, on Linux, on 2026-12-18.** An installed 0.1.18 ran `kokomc update --apply`. It fetched 0.1.20 from the published release, checked its SHA-256, replaced the binary and kept the old one beside it as kokomc.koko-old. `kokomc --version` then printed kokomc 0.1.20. `kokomc update --rollback` put 0.1.18 back, and `--version` printed kokomc 0.1.18 again. Both commands said what they had done, including the way to undo the update.

- **What the docs said before.** docs/MANUAL-CHECKS.md asked for this to be run and said self-update had only ever been tested against a fake feed; docs/ROADMAP.md listed self-update and rollback among the live checks nobody had run. Both now record the run and name what is still unrun: the refusal path against a release with a wrong checksum, self-update on Windows and macOS, and applying an update from the Settings page rather than the command line.

Checked on Linux: the whole suite, clippy and fmt pass on the tagged commit, and the release is published by the pipeline from that tag.

What I have not run: anything on Windows, Microsoft sign-in, CurseForge with a real key, log sharing to mclo.gs, Bedrock with a real APK, and the graphics-backend check that needs a real GPU. docs/MANUAL-CHECKS.md lists each with what to do and what you should see. A Technic pack from somebody's own Solder (the --solder flag), and a Technic build that does name its Forge version, are still untested. Self-update's wrong-checksum refusal and its Windows and macOS paths are unrun, as above. The frames for this release were taken under a software display from the released Linux binary in a 980-wide and a 760-wide window, so how it looks on a real compositor is still unverified.

## 0.1.20

The row for a launch that failed says the reason it stopped, not the note it printed first.

- **0.1.19 took the wrong line.** It put the first line a launch printed onto the activity row, and a launch prints notes as it goes: the row read "offline profile Player: online-mode servers and Realms need an account" for a launch that had actually stopped because "error: /nonexistent/bin/java is not a working Java". The reason a launch gives up is the line it ends on, so the row takes the last line now, cut to 72 characters with an ellipsis when it is longer, and falls back to the timing only when the launch printed nothing at all. The test carries the real three-line output that exposed it.

Checked on Linux: the whole suite, clippy and fmt pass on the tagged commit, and the release is published by the pipeline from that tag.

What I have not run: anything on Windows, Microsoft sign-in, CurseForge with a real key, self-update against the real feed, log sharing to mclo.gs, Bedrock with a real APK, and the graphics-backend check that needs a real GPU. docs/MANUAL-CHECKS.md lists each with what to do and what you should see. A Technic pack from somebody's own Solder (the --solder flag), and a Technic build that does name its Forge version, are still untested. The frames for this release were taken under a software display from the released Linux binary in a 980-wide and a 760-wide window, so how it looks on a real compositor is still unverified.

## 0.1.19

A launch that fails says why, on the row that stays.

- **The reason moved from the dialog to the row.** A launch that does not start opens a dialog with the reason, and once that dialog is dismissed the activity row only said "did not start after 0 s" or "after 3 s, see logs tab". The row now carries the reason the launch gave, cut to 72 characters with an ellipsis when it is longer, and falls back to the timing only when the launch said nothing. The row is what is left on the page after the dialog is gone, so the reason belongs there.

- **A correction to 0.1.18's notes.** They said the retry button on a failed row was not photographed. It has been since, on 0.1.18's released binary: a copy of the vanilla instance with its java path pointed at a file that is not there, launched from the window, gives two rows reading "launch broken   crashed   did not start after 0 s" with a retry button on each. The button was there and worked; the note was written before the picture was taken.

Checked on Linux: the whole suite, clippy and fmt pass on the tagged commit, and the release is published by the pipeline from that tag.

What I have not run: anything on Windows, Microsoft sign-in, CurseForge with a real key, self-update against the real feed, log sharing to mclo.gs, Bedrock with a real APK, and the graphics-backend check that needs a real GPU. docs/MANUAL-CHECKS.md lists each with what to do and what you should see. A Technic pack from somebody's own Solder (the --solder flag), and a Technic build that does name its Forge version, are still untested. The frames for this release were taken under a software display from the released Linux binary in a 980-wide and a 760-wide window, so how it looks on a real compositor is still unverified.

## 0.1.18

The activity row keeps the name and the state of a task readable beside the task's own buttons.

- **0.1.17's row was cramped, and the frame showed it.** Moving stop, pause and retry onto the row was right; what 0.1.17 got wrong is that the buttons took their room from the two columns that say what the task is, so at 980 wide the row read "launch vani…" and "runn…". The label keeps 120px now and the state 60px, and the progress text is the column that gives way - what a task is doing can be shortened, what it is cannot. Photographed at 980 and at 760 on the released binary.

Checked on Linux: the whole suite, clippy and fmt pass on the tagged commit, and the release is published by the pipeline from that tag.

What I have not run: anything on Windows, Microsoft sign-in, CurseForge with a real key, self-update against the real feed, log sharing to mclo.gs, Bedrock with a real APK, and the graphics-backend check that needs a real GPU. docs/MANUAL-CHECKS.md lists each with what to do and what you should see. A Technic pack from somebody's own Solder (the --solder flag), and a Technic build that does name its Forge version, are still untested. The frames for this release were taken under a software display from the released Linux binary in a 980-wide and a 760-wide window, so how it looks on a real compositor is still unverified. The retry button on a row that ended badly is driven by the same callback the header button used and was not photographed on a real failure; the stop and pause buttons on a running row were.

## 0.1.17

The activity page puts each control on the task it acts on.

- **Stop, pause and retry moved onto the row.** They sat in a header above the list and acted on whatever was running, while the list below is the tasks themselves. A row that is a launch now carries its own stop button, its own pause and resume while files are downloading, and a retry when it ended badly; a row that finished carries nothing, because there is nothing to do to it. After a restart there is no row yet, so the page keeps one retry button for the last launch.

- **What this is not.** The launcher runs one task at a time, and a second play press answers "a game is already running; stop it first". So this is the controls sitting where they belong, not a panel of parallel tasks that can be paused and resumed on their own. A panel like that needs the launcher to run several at once, which it does not do.

- **Two documentation corrections.** docs/FEATURES.md said the window has no surface for mod loadouts, options sync or log sharing, which was wrong - all three have been in the window since 0.0.7 to 0.0.9 - and it still called the Technic and ATLauncher imports "not started", though an ATLauncher SkyFactory4 import has run here. docs/ROADMAP.md's pack-name entry is closed with the frames that closed it.

Checked on Linux: the whole suite, clippy and fmt pass on the tagged commit, and the release is published by the pipeline from that tag.

What I have not run: anything on Windows, Microsoft sign-in, CurseForge with a real key, self-update against the real feed, log sharing to mclo.gs, Bedrock with a real APK, and the graphics-backend check that needs a real GPU. docs/MANUAL-CHECKS.md lists each with what to do and what you should see. A Technic pack from somebody's own Solder (the --solder flag), and a Technic build that does name its Forge version, are still untested. The frames for this release were taken under a software display from the released Linux binary in a 980-wide and a 760-wide window, so how it looks on a real compositor is still unverified.

## 0.1.16

A correction to what these notes said about pack files, and the instrument that shows the launch row's folder label.

- **Pack files carry real names, and these notes said otherwise.** 0.1.11 and 0.1.12 recorded that every file in a pack download is named by its hash, so no frame could ever show a readable one. That was one pack format's behaviour written down as if it were all of them. A Technic import on the released binary prints "files 53/55 - mods/twilightforest-v1.18.1.zip" and names every jar the same way. What is true is narrower: a vanilla install's asset objects are stored under their hashes, and those rows name the folder instead. The two old pages are left exactly as they were - history is not rewritten here - and this is the correction.

- **scripts/throttle-proxy.py: a download slow enough to photograph.** On this machine a launch fetches the whole asset set in under two seconds, so the row that names what it is fetching had a test and no picture. The proxy accepts an HTTP CONNECT tunnel, forwards it and paces the bytes, so the same fetch takes minutes. With the libraries folder and the launcher's cache deleted first, the row reads "downloaded 9/3948 files, 1.8 MB of 917.7 MB - libraries" at 980 and at 760, and then names each jar as it lands ("6.4.10/oshi-core-6.4.10.jar"). docs/RUNBOOK.md says how to run it, including the cache, because without deleting it the files come back from the cache and the row jumps straight to starting the game.

Checked on Linux: the whole suite, clippy and fmt pass on the tagged commit, and the release is published by the pipeline from that tag.

What I have not run: anything on Windows, Microsoft sign-in, CurseForge with a real key, self-update against the real feed, log sharing to mclo.gs, Bedrock with a real APK, and the graphics-backend check that needs a real GPU. docs/MANUAL-CHECKS.md lists each with what to do and what you should see. A Technic pack from somebody's own Solder (the --solder flag), and a Technic build that does name its Forge version, are still untested. The frames for this were taken under a software display from the released Linux binary in a 980-wide and a 760-wide window, so how it looks on a real compositor is still unverified. The throttled frames were taken on 0.1.15, which carries the same row code as this release.

## 0.1.15

The launch row names the folder it is fetching, not the word "assets" for everything.

- **The kind comes from the folder the file lives in.** 0.1.14 put "assets" beside the counts when a file was stored under its hash, which was right for a vanilla install and wrong for everything else: a pack's jars and a game's libraries are stored under hashes too, and the row called all of them assets. The label now comes from the folder the file is in, so a download of asset objects says "assets", one of a pack's jars says "mods", and one of a runtime says "libraries". A file with a name a person can read is still shown as it is, and a name too long for the row now reads as its folder rather than nothing.

Checked on Linux: the whole suite, clippy and fmt pass on the tagged commit, and the release is published by the pipeline from that tag.

What I have not run: anything on Windows, Microsoft sign-in, CurseForge with a real key, self-update against the real feed, log sharing to mclo.gs, Bedrock with a real APK, and the graphics-backend check that needs a real GPU. docs/MANUAL-CHECKS.md lists each with what to do and what you should see. A Technic pack from somebody's own Solder (the --solder flag), and a Technic build that does name its Forge version, are still untested. The frames for this were taken under a software display from the released Linux binary in a 980-wide and a 760-wide window, so how it looks on a real compositor is still unverified. The vanilla case is photographed; the pack case is covered by a test over the label and not by a frame, because there is no pack installed on this machine right now.

## 0.1.14

The launch row says what it is fetching, and the gate says when the disk is the reason.

- **A launch row names the kind of file it is on.** Every file a vanilla install fetches is an asset object stored under its hash, and the row hid those names on purpose, because a hash tells a person nothing. That left the row saying only how many files were left for the whole of a download. It puts the kind in the hash's place now, so a vanilla launch reads the counts with "assets" beside them, and a file with a name a person can read is still shown as it is. A name too long for the row is still dropped.

- **The gate says when the disk is the reason it failed.** Twice in two days a full volume produced a failure that read like broken code: once slint's generated file, once the linker dying with a bus error at 28 MB free. The pre-push check now prints the free space when it is under 4 GB, clears a leftover debug build and the throwaway data dirs the window work leaves behind, and looks again right before the tests link, which is where a build that grew past the disk dies. If it is still short it fails with the disk as the stated reason and its own exit code, so a red gate can never again be the machine wearing a code fault's clothes.

0.1.13 was tagged and its whole pipeline built, but the release job refused it: the version in Cargo.toml
was still 0.1.12, so every file was named 0.1.12 and the naming check would not publish it. The tag stays
where it is and this release is the one that carries those two fixes, with the version bumped. The gate
now refuses to run on a tree whose version still matches the newest tag, so the next batch cannot make
the same mistake quietly.

Checked on Linux: the whole suite, clippy and fmt pass on the tagged commit, and the release is published by the pipeline from that tag.

What I have not run: anything on Windows, Microsoft sign-in, CurseForge with a real key, self-update against the real feed, log sharing to mclo.gs, Bedrock with a real APK, and the graphics-backend check that needs a real GPU. docs/MANUAL-CHECKS.md lists each with what to do and what you should see. A Technic pack from somebody's own Solder (the --solder flag), and a Technic build that does name its Forge version, are still untested. The frames for this were taken under a software display from the released Linux binary in a 980-wide and a 760-wide window, so how it looks on a real compositor is still unverified. The launch row names a file when the name reads as one and the kind when it does not; a pack's own files are named by their hash, so a pack download says "assets" too, and no frame shows a pack naming a readable file.

## 0.1.12

The failure toast gets a row of its own, and 0.1.11's macOS files are missing.

- **A toast can no longer land on a control.** The message floated over the page just above the footer, so at 760 wide "could not save: io: Permission denied (os error 13)" was drawn across the delete instance button and the two read as one line. It takes its own row above the footer now: the page above it gives up exactly the message's height, so nothing can sit under the message at any width. While a toast is up a long page scrolls a little further; that is the price of the message never covering a button.

Checked on Linux: the whole suite, clippy and fmt pass on the tagged commit, and the release is published by the pipeline from that tag.

What I have not run: anything on Windows, Microsoft sign-in, CurseForge with a real key, self-update against the real feed, log sharing to mclo.gs, Bedrock with a real APK, and the graphics-backend check that needs a real GPU. docs/MANUAL-CHECKS.md lists each with what to do and what you should see. A Technic pack from somebody's own Solder (the --solder flag), and a Technic build that does name its Forge version, are still untested. The frames for this were taken under a software display from the released Linux binary in a 980-wide and a 760-wide window, so how it looks on a real compositor is still unverified. One line in the progress picture from 0.1.10 is still owed: the sentence names the file that finished, but every file in a pack download is named by its hash, so no frame shows a readable name yet.

## 0.1.11

The failure paths now have tests, and the window is pictured saying so.

- **A save that cannot write says so, and a delete that cannot happen says so.** Both were reachable only by making a folder read-only by hand, so neither had a test: the suite now makes an instance folder read-only on purpose, presses save and presses delete, and checks the words the window shows and that nothing was half-written. Both were proven able to fail. With the folder writable again the save test reported "saved" for a write that could not land, which is the sentence that had no test until now.

Checked on Linux: the whole suite, clippy and fmt pass on the tagged commit, and the release is published by the pipeline from that tag.

What I have not run: anything on Windows, Microsoft sign-in, CurseForge with a real key, self-update against the real feed, log sharing to mclo.gs, Bedrock with a real APK, and the graphics-backend check that needs a real GPU. docs/MANUAL-CHECKS.md lists each with what to do and what you should see. A Technic pack from somebody's own Solder (the --solder flag), and a Technic build that does name its Forge version, are still untested. The frames for this were taken under a software display from the released Linux binary in a 980-wide and a 760-wide window, so how it looks on a real compositor is still unverified. One line in the progress picture from 0.1.10 is still owed: the sentence names the file that finished, but every file in a pack download is named by its hash, so no frame shows a readable name yet.

## 0.1.10

Two real packs imported from their public endpoints and launched, and the five things that turned up.

This was run on the imports themselves rather than on a fixture: Technic's Hexxit (Solder build 1.0.11) and ATLauncher's Sky Factory 4 (4.2.4), both with the released 0.1.9 binary into an empty data directory. Neither API needs a key or an account.

- **Technic: `import technic:hexxit`.** 55 files from Solder, an instance on 1.5.2 Forge 7.8.1.738. That build names no Forge version, so the newest for 1.5.2 is picked and the instance notes say so. It fetched Temurin 8 by itself, and the game started and sat on its title screen: Forge loaded and every texture animation registered.
- **ATLauncher: `import atl:SkyFactory4`.** 203 files, an instance on 1.12.2 Forge, with config, scripts, resources, fontfiles and oresources unpacked and 202 jars in mods. One server-only file was skipped and named. Same Java 8, and the game started: Forge and 200 mods loaded.

What running them turned up:

- **A launch records that it started.** Only a game that exited cleanly was ever recorded, so an instance somebody had just played still read "never played". The launcher notes the start before the game runs a second, and a plain kill (SIGTERM, which is also what a timeout sends) ends the game and records the time the way Ctrl+C already did.
- **The progress line names the file that just landed.** The name was set when a file started, so with several downloads at once every completion in a batch printed the same name: Hexxit's last twelve lines all said z-hexxit-configs, though every name in that build is unique.
- **The bytes total is only printed when every file's size is known.** A pack that leaves one out makes the sum a lower bound, which is how "53 MB of 51.7 MB" happened. It says "53 MB so far" instead.
- **The classpath keeps one entry per path.** Forge 1.5.2's json repeats launchwrapper, jopt-simple, jinput, jutils and both lwjgl jars from the 1.5.2 json it builds on.
- **The ATLauncher skip line names the file** and has its grammar: "one file cannot be downloaded by a launcher, so it was not installed: SF4 Server Configs 0.0.1 (server only)".

Checked on Linux: the whole suite, clippy and fmt pass on the tagged commit, and the release is published by the pipeline from that tag. Each of the five has a test, and the one that checks the named file caught my own change naming the wrong one.

What I have not run: anything on Windows, Microsoft sign-in, CurseForge with a real key, self-update against the real feed, log sharing to mclo.gs, Bedrock with a real APK, and the graphics-backend check that needs a real GPU. docs/MANUAL-CHECKS.md lists each with what to do and what you should see. A Technic pack from somebody's own Solder (the --solder flag), and a Technic build that does name its Forge version, are still untested. The frames for this were taken under a software display from the released Linux binary in a 980-wide and a 760-wide window, so how it looks on a real compositor is still unverified.
## 0.1.9

Two fixes on the mods tab and one on the version string.

- **The progress bar fills from its left edge.** 0.1.8's bar drew its fill in the middle of the track: a child narrower than its parent inside a layout is centred, so a launch a fifth of the way through put a fifth of a bar in the centre with empty track on both sides. It starts at the left edge and grows to the right.
- **The bar and the sentence beside it count the same thing.** The bar followed the file count while the sentence reported bytes, because the line writes the unit in two places: "136.3 MB of 743.1 MB". It reads either form now, so the bar is 34 per cent of the track when the words say 251.1 of 743.1 MB.
- **A launch says what it is doing from the moment play is pressed.** Between pressing play and the first progress line the mods tab showed nothing, and once the launch reached "starting the game" it printed that line twice, because a line with no counts was written into the counts. The stage and the counts have separate homes now: "preparing", then "downloading files" with the counts and the file, then "starting the game".
- **A build of a dirty tree says so.** A tree with uncommitted work at a tagged commit called itself the release, which is how a picture of a local build could pass for a picture of one: 0.1.8's own frames were made that way before it was caught. It reads 0.1.9-dirty at a tag and 0.1.9-dev+abc1234-dirty away from one.

Checked on Linux: the whole suite, clippy and fmt pass on the tagged commit, and the release is published by the pipeline from that tag. The bar and the stage have tests: the fraction from "136.3 MB of 743.1 MB" is 0.18 rather than 160 of 3844 files, and the tab names "preparing" before any counts exist, which fails when the condition that required a count is put back.

What I have not run: anything on Windows, Microsoft sign-in, CurseForge with a real key, self-update against the real feed, log sharing to mclo.gs, Bedrock with a real APK, and the graphics-backend check that needs a real GPU. docs/MANUAL-CHECKS.md lists each with what to do and what you should see. The frames for this were taken under a software display from the released Linux binary in a 980-wide and a 760-wide window, so how it looks on a real compositor is still unverified.
## 0.1.8

One bug a person hits: a launch fetches the instance's files, and the mods tab said nothing about it.

- **The mods tab shows the launch that is running.** A first launch downloads the game, the libraries and the mods, and the counts, the file and the bar for that lived on the activity row alone. Opening the mods tab during that download showed an empty list and no sign that anything was happening, which reads as a launch that did nothing. The tab draws the launch's own line now: the stage, then the counts with the file when it reads as a name, then the same bar. One component draws it for the tab's own work and for a launch, so the two cannot drift into different shapes. It shows that only for the instance whose page is open: another instance's download is not passed off as this one's, and a test checks both halves.

Checked on Linux: the whole suite, clippy and fmt pass on the tagged commit, and the release is published by the pipeline from that tag.

What I have not run: anything on Windows, Microsoft sign-in, CurseForge with a real key, self-update against the real feed, log sharing to mclo.gs, Bedrock with a real APK, and the graphics-backend check that needs a real GPU. docs/MANUAL-CHECKS.md lists each with what to do and what you should see. The frames for this were taken under a software display from the released Linux binary in a 980-wide and a 760-wide window, so how it looks on a real compositor is still unverified.
## 0.1.7

The instance page, after the four fixes in 0.1.6. All four put the page's furniture on the same edge as its rows, measured on the released Linux binary in a 980-wide and a 760-wide window.

- **A build from main says which build it is.** Every build took its version from Cargo.toml, which carries the last release's number until the next bump, so a build of main printed the released version and a picture of it could pass for a picture of the release. At a tag the version is the plain number; anywhere else it is that number with -dev and the short commit, in the footer, the about page and --version.
- **The instance page's header, info line, tabs and rule share the rows' edge.** They sat in the full page width while the rows below sat in a body that reserves the scroll bar, so they ended 12 pixels further right. They take the same width now: 943 in a 980-wide window and 723 at 760, the same edge the rows end on.
- **The actions band takes that width too**, so delete instance ends inside the same edge instead of 12 pixels past it.
- **The rename row is two rows under 900 pixels wide**: the name on its own, then memory, MB and save together. At 760 the name field takes the body's width and ends on 723, the same edge the rows end on, and the second row ends inside that edge; the page's own bar is at the right edge, and scrolling reaches the memory field, its MB label and save. At 980 the row is one row, ending on 943.

Checked on Linux: the whole suite, clippy and fmt pass on the tagged commit, and the release is published by the pipeline from that tag.

What I have not run: anything on Windows, Microsoft sign-in, CurseForge with a real key, self-update against the real feed, log sharing to mclo.gs, Bedrock with a real APK, and the graphics-backend check that needs a real GPU. docs/MANUAL-CHECKS.md lists each with what to do and what you should see. The frames for this were taken under a software display from the released Linux binary in a 980-wide and a 760-wide window, so how it looks on a real compositor is still unverified.
## 0.1.6

Four fixes on one page, three of them found by looking at the fourth.

- **The scroll bar's handle follows the page.** Every page that scrolls drew a bar whose handle ran the wrong way: it started near the top, moved up as the page went down, and could leave the scroll area altogether. On the instance page in a 760-wide window the handle sat at y 164 to 453 at the top of the page and at 54 to 360 once the page was scrolled to the bottom, which is above the scroll area's own top edge at 152. The handle was placed from the content offset as it stands, and that offset is negative once a page is scrolled; with the sign taken off it sits at 164 to 453 at the top and 258 to 547 at the bottom, inside the scroll area and at its foot. All seven page bars passed the same expression, so all seven were wrong, and nothing caught it until a page long enough to scroll got a bar of its own.
- **The instance page draws a scroll bar.** It was the only page that scrolled without saying so, so a page with more below it looked like a page with nothing below it. It uses the same bar as the other pages, in the same place.
- **The instance page's body reserves the scroll bar**, so its rows end at 943 in a 980-wide window and 723 at 760, the same edge as every other page, instead of 12 pixels past it. The body was also centred inside its scroll area, which meant taking 12 pixels off its width moved each edge by 6; it starts at the left edge now.
- **The memory field says what its number is.** The unit lived only in the placeholder, so once the box held a value it read "4096" beside the name with nothing saying what of. The unit sits next to the field now, the way the settings page labels its memory field.

Checked on Linux: the whole suite, clippy and fmt pass on the tagged commit, and the release is published by the pipeline from that tag.

What I have not run: anything on Windows, Microsoft sign-in, CurseForge with a real key, self-update against the real feed, log sharing to mclo.gs, Bedrock with a real APK, and the graphics-backend check that needs a real GPU. docs/MANUAL-CHECKS.md lists each with what to do and what you should see. The frames for these were taken under a software display in a 980-wide and a 760-wide window, so how they look on a real compositor is still unverified.
## 0.1.5

Two things a narrow window got wrong, and nothing else.

- **A modded instance says so at any width.** The list kept the loader in its own column, and a narrow window dropped that column to protect the name, so at 760 a Forge instance read "1.20.4" and looked vanilla. The column is gone at both widths now and the version cell carries the loader only when it is not vanilla: "1.21.1" for a vanilla instance, "1.20.4 · Forge" for anything else. The cell is built in one place, so the list and the activity page's recent rows cannot disagree about it, and the name still takes the row's leftover width.
- **The settings keys hint no longer splits a file name.** "microsoft from docs/microsoft-login.md" wrapped inside the path at 980, so the file it named read as two words. Each source is on its own line now, and both lines start on the same edge as the controls under them.

Checked on Linux: the whole suite, clippy and fmt pass on the tagged commit, and the release is published by the pipeline from that tag.

What I have not run: anything on Windows, Microsoft sign-in, CurseForge with a real key, self-update against the real feed, log sharing to mclo.gs, Bedrock with a real APK, and the graphics-backend check that needs a real GPU. docs/MANUAL-CHECKS.md lists each with what to do and what you should see. The frames for these two were taken under a software display in a 980-wide and a 760-wide window, so how they look on a real compositor is still unverified.
## 0.1.4

The third batch from walking the app page by page at 1024 and at 760. Two of these are bugs a person would hit: a 26.4 server could not start, and a start that failed lost the reason it failed.

- **A 26.4 server starts on the Java it needs.** The version check only understood 1.x, so "26.4" was read as needing Java 8, the launcher started the jar on the Java 21 that was here, and the jar refused: "Minecraft 26.1 and newer requires running the server with Java 25 or above". The mapping is in one place now, and the server launcher, the game launcher and the server page all ask it. What it cannot answer, a snapshot or a version past the table, is "unknown" rather than 8, and the server then runs on the newest Java on the machine instead of a guessed number. Checked by running it: a Paper 26.4 server on this Java 21 machine fetched Temurin 25 into the data directory and started.
- **The running page names the Java the server is on.** It said "this machine has Java 21, so starting it fetches Temurin 25 once" while that server was already running on the Temurin 25 it had just fetched. "running on Java 25 from <path>" sits above the status line now, and the sentence about fetching goes quiet.
- **A start that fails keeps the server's own last line.** The page ended at "server stopped (exit status: 1)" and the jar's reason went past it. It reads "failed: Minecraft 26.1 and newer requires running the server with Java 25 or above. (exit status: 1)" now. A failure with nothing to say still gets a sentence of its own.
- **The server page says which Java the version needs** before you press start, every field has a label, and the EULA is a toggle rather than a box to type in.
- **A disabled button says what would light it up**, and it no longer takes the accent, so it does not look like the next step when it cannot be pressed.
- **The instance list is a list.** It was a grid of cards, which is on the list of things this app does not do. One row per instance, spanning the page: name, version, loader and last played on the left, the chevron and play on the right. Checked with one instance and with three.
- **The accent marks the next step and only that.** It was on the new-instance button and on three play buttons in one frame, which stops it saying anything. On a list the row's own action carries it and the page's "new" action stays ink while there are rows; on a form the button that moves you on carries it. A checked toggle stays in ink, because it is a state rather than a step. The rule is written in the components file so the next page follows it.
- **The command palette follows the rail and acts on instances.** With nothing typed it lists the pages in the rail's order, server included. Typing an instance's name offers play, open, duplicate and back up, and delete on a second press under the same 700 ms rule the instance page uses. Entries that start with what was typed come before entries that only contain it.
- **The new-instance sheet keeps the loaders in their row** instead of letting them wrap under the field.
- **The settings page reads as one form.** The labels sit on one edge in one column, a section header is not a row label, the columns take the width the page leaves them so no row runs under the scroll bar, and at 760 the bottom section appears once, after the columns, instead of twice. The update row says "updates" rather than naming only its button.
- **Every page body takes the width it is given and reserves the scroll bar.** Rows end on the same edge whether or not the page scrolls. The instances page was the last one letting its rows run the 12 pixels into the scroll bar.
- Two tests came with this. The palette's delete lives inside the GUI suite, and the reason it has to is written next to it: Slint's backend binds to one thread, so a window test written on its own passes alone and dies beside the other GUI tests.

Checked on Linux: the whole suite, clippy and fmt pass on the tagged commit, and the release is published by the pipeline from that tag.

What I have not run: anything on Windows, Microsoft sign-in, CurseForge with a real key, self-update against the real feed, log sharing to mclo.gs, Bedrock with a real APK, and the graphics-backend check that needs a real GPU. docs/MANUAL-CHECKS.md lists each with what to do and what you should see. The walk was done under a software display at 1024x700 and 760x480, so how any of it looks on a real compositor is still unverified.
## 0.1.3

The second batch from my own walk through the app. Nothing here came from the roadmap.

- **A page cannot draw over the footer any more.** The footer that names the account was an overlay, and every page sized itself as the window height minus 22 pixels to keep clear of it. At 760 by 480 the settings page put "check for kokomc updates" on top of the account line, and it did it again once you scrolled. The pages area and the footer are one column now: the pages take what is left and clip at their own edge, the footer takes its own measured height, and no page subtracts a constant. The scroll bar is visible at the right edge and its handle moves with the page.
- **Every page fills the width it is given.** The instance page sized itself to its widest child, so at 1024 it stopped at 565 pixels and the overview's right column elided every value ("aut...", "not...", "nev...") while 400 pixels of window sat empty.
- **The version row wraps at the smallest window.** It put the field, five loader tabs and apply version on one line, which pushed the button off the right edge at 760 and cut the sentence above it mid-word. It is two rows now, the field and its button together, the loader tabs below.
- **The action band wraps instead of eliding its labels.** At 760 the five instance actions squeezed each button until its own label was cut ("duplicat", "back up instanc"). It is two rows now, with delete instance on its own row at the right.
- **The bedrock page says what the backend download costs.** "download backend" was the page's primary button, named no size, and did the same thing pressing play already does. The page now reads "the official build, 118.1 MB", says that play fetches it one time, and the button is a plain "download it now". The size comes from the pinned asset in the code, so it cannot drift from what is actually downloaded.
- Behind those, a test holds the layout: every page root has to be exactly as tall as the pages area at 760x480 and 1024x700, and the bottom band of every page has to match, at the top of the page and scrolled to the bottom. It failed on the old tree with "page 2 (settings) is 458 tall in an area of 419", which is the defect this release fixes.

Checked on Linux: the whole suite, clippy and fmt pass on the tagged commit, and the release is published by the pipeline from that tag.

What I have not run: anything on Windows, Microsoft sign-in, CurseForge with a real key, self-update against the real feed, log sharing to mclo.gs, Bedrock with a real APK, and the graphics-backend check that needs a real GPU. docs/MANUAL-CHECKS.md lists each with what to do and what you should see. The walk was done under a software display, so how any of it looks on a real compositor is still unverified.

## 0.1.2

I walked the app the way a person does, one page at a time, and fixed what the walk turned up. None of this came from the roadmap.

- **Play time reads the same everywhere.** The activity header said "total played 51 s" while the row under it said "played 0 min" for the same instance. One formatter now, and a zero remainder is left off, so it says "played 1 min" rather than "played 1 min 00 s".
- **The new-instance sheet opens clean.** It used to show "a name is needed before the instance can be created" from the moment it opened, which reads as a scolding for something nobody has done yet. Pressing create without a name still says what is wrong.
- **An instance card says it opens.** Clicking the card has always opened the instance, but the only visible control on it was play, so the way in was found by guessing. The card carries a chevron now, and it takes the accent colour on hover and focus.
- **The account and the shortcuts stay on every page.** The footer that names the signed-in account and lists Ctrl+K, Ctrl+N and Ctrl+1..8 lived inside the instances page, so it disappeared on every other page, which is exactly where a person wonders how to get out. It belongs to the window now.
- **The activity page shows only controls that can act.** Stop game, pause and retry last launch sat greyed on an empty page. Each appears only when it can do its job.
- **Three buttons that sat greyed now say what they need.** Save loadout and apply loadout answer "name the loadout first", add offline answers "type a name for the offline profile", and install answers "the version is a number, like 21". Each has a test that drives the real callback.
- **The about page's key list says what the letter does.** "o    open it" named no object; it opens the instance the cursor is on.

Checked on Linux: the whole suite, clippy and fmt pass on the tagged commit, and the release is published by the pipeline from that tag.

What I have not run: anything on Windows, Microsoft sign-in, CurseForge with a real key, self-update against the real feed, log sharing to mclo.gs, Bedrock with a real APK, and the graphics-backend check that needs a real GPU. docs/MANUAL-CHECKS.md lists each with what to do and what you should see. The walk itself was done under a software display at 1024x700, so how any of it looks on a real compositor or another window size is still unverified.

## 0.1.1

One thing a person can feel, and two tests behind it.

- **The window controls answer the keyboard.** On a frameless window the dash, the square and the cross are the only way to minimise, maximise or close, and they were mouse only: Tab never reached them, so a keyboard user could not close the app at all. Each one now takes focus, shows an accent ring when it has it, and answers Space and Return. Checked under Xvfb by pressing Tab until the ring was on close and then Space, which exited the process.
- Two error paths in the instance sheet have tests for the words they show: saving a version with the box empty, and asking whether the mods match a lockfile that was never written. Neither behaviour changed; what changed is that the words are now checked rather than read.
- The function that splits a progress line into the counts and the file name has a test, and the roadmap line about the mods tab showing a status line is marked done: the bar and the file line have been there, at kokomc/ui/main.slint:980, and the roadmap was stale.

Checked on Linux: the whole suite, clippy and fmt pass on the tagged commit, and the release is published by the pipeline from that tag.

What I have not run: anything on Windows, and the same keyboard walk on Windows, where the frame and title bar differ. docs/MANUAL-CHECKS.md lists the rest.
## 0.1.0

The launch is fixed, and the window looks like a window.

- **The launcher is visible in about 50 ms instead of 1134 ms.** The window was always created in about 40 ms; what sat on top of it was a launch overlay that faded over 1760 ms and drew its mark in from nothing, so the first thing a person saw was an empty dark rectangle for over a second. Now the mark is there on the first frame and the overlay clears in 120 ms. Measured on the same machine and the same instance, five runs each: first visible frame 1134 ms -> 50-60 ms, the screen settled 1212 ms -> 150 ms.
- **The window controls are a dash, a square and a cross.** They were the words "min", "max" and "close" in the corner of a frameless window, which reads as a placeholder. Drawn from three primitives, no icon set, same hit targets, and the words are still what a screen reader announces.
- **Reduce-motion skips the launch overlay entirely** rather than shortening it. Before, the setting was read after the animation had already started, so it had no effect on it.
- **The performance document now has both launchers on the same job**, not one column. On a 1.21.1 vanilla instance: the old launcher opens a window in 22-28 ms, shows its first frame at 37-44 ms and settles at about 100 ms; this one opens in 44-53 ms, shows its first frame at 50-60 ms and settles at 150-153 ms. We are still slower on all three, and the remaining 50 ms is the fade by design rather than a cost we could not remove.
- **Memory with a game running:** the launcher holds 24.3 MB while a game runs against 22.3 MB for the old one, which is the same gap it already had sitting idle. Holding a running game costs the launcher nothing.
- **docs/MANUAL-CHECKS.md** lists the eleven things no test here can settle, one per line, with what to do and what you should see.

Checked on Linux: the whole suite, clippy and fmt pass on the tagged commit, and the release is published by the pipeline from that tag. A real 1.21.1 game was launched by both launchers on a machine with no graphics card, through software GL, and the numbers above come from that box.

What I have not run: Microsoft sign-in, CurseForge without an API key, self-update against the real feed, log sharing to mclo.gs, Bedrock with a real APK, and anything on real Windows or macOS hardware. docs/MANUAL-CHECKS.md says what each of those needs.
## 0.0.101

The same program with four things it can now prove, and one real fix.

- A launcher no longer says "running" for four seconds after the game is gone. When the game exited while a child of its own still held its output pipes, the wait was two seconds per pipe; it is one timeout around all of them now, two seconds at worst. Found by a new test, which failed on its first run.
- Fabric install is tested. It was the one core path with nothing driving it, and the version picker offers fabric. A test serves Fabric's own loader list from a socket on localhost, so it never reaches the internet, and checks the path asked for, the newest-first order and that a beta keeps its unstable flag. Run for real as well: a 1.21.1 Fabric instance installed 3956 files and produced a launch command with fabric-loader-0.20.1.jar and the Fabric KnotClient main class, not vanilla.
- A pack update that fails leaves the instance exactly as it was. The code already put the backup back; nothing proved it. The test points a new file at a closed port, applies, and checks nothing the update touched changed and the pack record still names the old version.
- The screenshots list is tested: newest first, only .png, and a missing folder is an empty list rather than a panic.
- docs/AUDIT.md says where this stands against the old app, feature by feature: 298 tests counted by asking the test binaries rather than by grepping the source, and three states per feature, run here with what was seen, unit-tested only, and not run with the reason.
- scripts/pre-push-check.sh runs the same gates CI runs, on the tree about to be pushed, and now refuses to start when the disk is too full, with its own verdict and exit code. A full disk had failed five unrelated tests and looked like a code failure.
- README and qa/REPORT.md carry the current version and the recounted file counts (14,267 in the old repo against 235 here).

Checked on Linux: the whole suite, clippy and fmt pass on the tagged commit, and the release is published by the pipeline from that tag. What I have not run: Microsoft sign-in, CurseForge without a key, self-update against the real feed, log sharing to mclo.gs, Bedrock with a real APK, and anything on real Windows or macOS hardware. The audit document lists each of those with what it would take.

## 0.0.100

The same code as 0.0.99, plus one fix that 0.0.99 never published without.

- 0.0.99's tag has no release behind it. Its test job failed on `cargo fmt --check` in two files I had formatted on the machine I build on but committed from a copy that was not: nothing about the program was wrong, the tree just was not formatted. This release is that tree, formatted, with the same contents.
- An ATLauncher pack's client-side extract entry now has a test that runs it. An entry of type "extract" is a zip that must be unpacked where the entry says, not dropped in `mods/` as a jar the game would try to load. The pack used for the live test before, SkyFactory4, only has server-only extract entries, so that path had never been run. `scripts/fixture-atlauncher.py` serves a pack with a client-side extract, a mod and a server-only file; imported through the real command line, the zip's files land under `config/fixture/`, the mod lands in `mods/`, the server-only file is reported and not written, and the instance says Forge 14.23.5.2860.
- `import atl:PACK` takes `--atl-api` and `--atl-cdn`, the same way `import technic:PACK` takes `--solder`, so a pack can be read from somewhere other than the public endpoints. That is also what let the fixture run.

Everything in 0.0.99 is here too: the Technic pack list in the sheet, a jar's `${file.jarVersion}` filled or dropped, `.zip` mods counted, the notes on their own row with a scrolling overview, both counts in the sheet saying what they count, and `--solder`.

Checked on Linux: the whole test suite, clippy and fmt pass on the tagged commit, and the release is published by the pipeline from that tag. What I did not run: anything on real Windows or macOS hardware.

## 0.0.99

Six changes since 0.0.98, all of them things you can see or that were quietly wrong.

- The modpacks tab lists Technic's own packs. Technic's Solder publishes one list of them and no search, so the only way in was to know a slug; there is now a "technic" button beside the code box that shows all nine by name, with the slug beside each and an install button. Installing uses the same code path as typing the ref.
- A mod's `${file.jarVersion}` no longer shows up in its name. Forge fills that token from the jar's own manifest when the game loads a mod, and nothing fills it in a launcher, so it was reaching the mod list as text ("Protect Your Moa ${file.jarVersion}"). The manifest's version goes in its place; with no manifest it comes from the file name, and with neither the token is dropped rather than printed.
- The mods count is right on old packs. Hexxit is a 1.5.2 pack and its mods are `.zip` files, and the list counted only `.jar`, so a finished 55-mod install read "mods 0", which looks exactly like a failed import.
- The notes on an instance get their own full-width row. They shared a row with the java path and were cut off mid-sentence; the overview page scrolls now, so a taller page cannot push the last rows off the bottom.
- The pack sheet's two counts say what they count: "10 results in the search" beside the search, and "(9)" in Technic's header, instead of one number that looked like it belonged to the other list.
- `import technic:PACK --solder URL` reads a pack from a Solder someone runs themselves, which the code already supported and nothing exposed.

Two of those are checked end to end rather than by a unit test. The branch that reads a Forge version out of a loader jar the pack ships has no public pack to try it against, so `scripts/fixture-solder.py` serves one: two 1.12.2 packs, one shipping `forge-1.12.2-14.23.5.2860-universal.jar` and one shipping no loader at all. Imported through the real command line, the first makes a Forge 14.23.5.2860 instance with no warning and the second falls back to the newest Forge for 1.12.2 and says so, so the two branches are told apart rather than both passing. The Technic row was pressed too: installing Hexxit from it made the Hexxit instance, Forge 7.8.1.738, 55 files on disk.

Checked on Linux: clippy, fmt and the test suite pass on the tagged commit, and the release is published by the pipeline from that tag with the naming check and the checksums written by the build. What I did not run: an ATLauncher pack whose configs entry is client-side rather than server-only (still unit-tested only), and anything on real Windows or macOS hardware.

## 0.0.98

The same code as 0.0.97 plus the fixes that came after it, and the first release whose checksum file a build wrote correctly.

- The mods tab undoes an update itself. Applying used to end by printing "Undo with: kokomc mods undo ...", a command to type; the window now says "updated 1." and puts an "undo update" button beside it, because undoing is one call over a snapshot the apply already took.
- The progress bar no longer flashes. It went up the instant a command started, so a 400 ms update flashed a bar and pulled it away; it now waits 350 ms and never appears at all when the work finishes first. The words still change at once. The apply path also had no bar at all before this, only imports did.
- The line a command ends with has its own full-width row on the mods tab. Sharing the row with four buttons cut it off: the update line stopped after the old file name, and the undo hint lost the snapshot.
- Every count now picks its noun through one helper, so it says "restored 1 file" and "1 mod" rather than "1 files". This was the second time a count read wrong, so it is one helper used everywhere rather than a fixed sentence.
- The checksum file is right. 0.0.97's SHA256SUMS.txt failed to verify on three lines, because each build job wrote its sums with `sha256sum * > SHA256SUMS-<platform>.txt` and the shell creates that file before the sums are taken, so it listed its own empty self. The four packages (deb, rpm, AppImage, flatpak) had no checksum at all. Both are fixed: one script writes the sums and leaves out the checksum files, and the package and flatpak jobs write sums of their own.
- The macOS file carries the version in its name, kokomc-0.0.98-macos-arm64.tar.gz, like everything else. On 0.0.97 it was plain kokomc-macos-arm64.tar.gz, which the release check refused, and it was right to.
- scripts/release-names-allowlist.txt lists, with a reason each, the files that may go on a release without its number, so adding an artifact is a line in that file rather than a guess at a failure.
- The Technic pack index reader is in the code with a test on a saved response: Technic's Solder publishes one list of its own packs and the website's search API wants a key. The sheet does not offer that list yet; that is the next change, not this one.

Checked on Linux: clippy, fmt and the whole test suite pass on the tagged commit, and the release is published by the pipeline from that tag, with the naming check and the checksums written by the build itself. What I did not run: anything on real Windows or macOS hardware, a Technic pack whose Solder ships its own Forge jar, and an ATLauncher client-side extract entry.

## 0.0.97

Two things you can use, and the fix for why 0.0.96 has no release.

- 0.0.96's tag exists but there is no release behind it. The new check that every packaged file carries the release's number refused to publish it, because the check was reading the folders the build artifacts arrive in rather than the files inside them, and a folder called "kokomc-flatpak" does not carry a version. The check walks files now, and I tested it against a folder tree with one correctly named file and one wrongly named one before pushing it. So 0.0.96 is a tag and nothing else; this release is the same code with that fixed.
- The mods tab can apply the updates it finds. "check updates" only ever listed them, so the safe update the command line has had all along, with a snapshot and an undo, had no way in from the window. The button appears with the count ("apply 3 updates"), shows the same progress bar while it runs, and refreshes the list when it is done.
- An instance a Technic or ATLauncher pack made says which pack it was on its overview, instead of "not from a pack". The source is kept in its own field on the instance, apart from your notes, and a .mrpack's recorded pack still wins where there is one.

Checked on Linux: clippy clean, the count parser, the pack row and the import parsers all unit-tested and passing, and the build runs on all three platforms. What I did not run: the apply button has not been photographed yet (no instance on this machine has out-of-date mods, and seeding one is the next step), a Technic pack whose Solder ships its own Forge jar, an ATLauncher client-side extract entry, and anything on real Windows or macOS hardware.

## 0.0.96

The packaged files carry the release's own number.

- 0.0.95's files are named 0.0.94: its deb, rpm, AppImage, flatpak and Windows installer all carry the previous release's number, because the version those names come from was written by hand in the build file and I did not update it. The program inside them is 0.0.95; only the names are wrong. That release stays exactly as it was published, and this one is the same code with the right names, so use 0.0.96.
- I looked for the same mistake everywhere else it could hide: the Windows installer script had a fallback that called a hand-built installer 0.0.1 (it now refuses to build without a version), and the lock file still named the previous version (the build now refuses a stale lock). The About screen, the deb and rpm metadata and the flatpak manifest all take the version from the build, and the site reads releases from GitHub, so nothing else carries a number of its own.
- The version now comes from `Cargo.toml` in every job that names a file, so it cannot disagree with the binary or with the tag again.
- The release job checks every packaged file for the release's number and fails before publishing if one does not carry it, so a wrong name is caught by the build rather than by you.

macOS is the one platform missing from this release: the runner cancelled its job before it started, so no macOS file was built. Everything else in this release was built and published from the same run.

Nothing else changed: this is the same code as 0.0.95. The 0.0.95 release stays as it was, files and all, since a published release is not rewritten.

## 0.0.95

Packs from two more launchers, an import bar that names the file, and a sheet that says what it can take.

- The mods tab shows an import as a bar, not a line of text: the count, the file the download is on, and a fill. The same row now sits in the pack sheet with the count and the file on their own lines and the bar across the full width, checked at 760 pixels with `mods/DefaultOptions_1.12.2-9.2.8.jar`, because a long name used to squeeze the bar to a stub and run into the sheet's edge.
- Every import prints the file it is on, not only a count. The command line reads `files 12/34 · mods/sodium.jar`.
- Technic packs install with `kokomc import technic:hexxit` (or `technic:PACK:BUILD`), read from Technic's public Solder. Every file is checked against its md5 and a mismatch is retried once, then refused with both hashes. Technic's Solder names no Forge version on any pack it serves, so a build that ships the loader as a file uses that exact version, and one that does not falls back to the newest Forge for the pack's game version and says so in the instance's notes. Seen live: Hexxit, 55 files, 1.5.2, Forge 7.8.1.738.
- ATLauncher packs install with `kokomc import atl:SkyFactory4` (or `atl:PACK:VERSION`), read from its public API and CDN: no pack file, just a `Configs.json` with the loader, the files and an optional configs zip. Seen live: SkyFactory4 4.2.4, 202 mods, the configs zip unpacked over the game folder, Forge 14.23.5.2860 from the manifest. Files a pack marks server-only or library are left out and named; a zip the pack wants unpacked is unpacked where the manifest says, not left in `mods/` for the game to try to load; and the manifest's own `deletes` run after the install.
- The pack code box in the sheet takes the same refs (`technic:hexxit`, `atl:SkyFactory4`, with an optional version), installs through the same streamed bar, and installs the version typed rather than always the newest.
- "import zip" on the mods tab no longer dead-ends on a machine without zenity or kdialog: it opens a path box, refuses a path that is not there, and refuses a file that is not a `.jar`, `.zip` or `.mrpack` by name.
- "install selected" and "download selected" are disabled until something is ticked; before, they looked ready and did nothing.
- Downloads can be checked against md5 (Technic and ATLauncher both publish md5 and nothing else). The md5 is implemented in the tree and pinned to RFC 1321's published vectors.

Checked on Linux with the v0.0.95 build: the import bar photographed mid-import on a 340-file pack and again at the window's narrowest width, a real Technic pack imported with all 55 files matching their md5, a real ATLauncher pack imported with 202 mods and its configs unpacked, and both refs typed into the sheet's code box. Unit tests cover the Solder and Configs.json parsers on saved responses, the ref parsing, the progress line split, and the md5 vectors.

What I could not run: a Technic pack whose Solder ships its own Forge jar (none of Technic's own packs do), an ATLauncher extract entry that is not server-only, and anything on Windows or macOS, which still need a real machine.

## 0.0.94

The settings page reads as one page, pack installs show progress, and failures say why.

- The switches read as two states now: off is an outlined, empty box with a dim marker at the left, on is a filled box with the marker at the right. Before, the marker filled 14 of the box's 18 pixels, so both states looked like a half-filled square.
- The settings page is one grid: every row is 36 pixels in both columns, the pairs line up from the first row down and the two columns end on the same line. The hint lines ("from discord.com/developers", "key from console.curseforge.com", "see docs/microsoft-login.md") moved into the input placeholders so no row is taller than a switch, the rows that belong to neither column (check now, the keys hint, backups, the credit) sit full width underneath, and the credit has its own gap so it reads as the page's footnote.
- The backups note reads in full; it used to be cut at the right edge mid-sentence.
- The get-mods sheet shows a progress bar during a pack install, from the same progress lines the activity page uses. A long download no longer looks stuck between messages.
- A failed mod download says why. The command's stderr was piped and never read, so a failure read "failed:" with nothing after it; the reason lives on stderr. An unread pipe can also fill up and block the child, so this was a hang waiting to happen. The stderr is read on its own thread now.
- The progress fraction is read wherever the count sits in the line: "files 948/1421" from a pack install as well as "downloaded 12/340 files". Matching only the second form would have left the new bar empty for every pack install, which is the only case it exists for.
- Sizes in the command line's clean, worlds and backups output use the same megabytes as the window.
- A failed command's reason comes from the last line it marked as an error, not whichever line came first or last.
- Ctrl+1..8 opens a page and puts the cursor in it. The shortcut switched the page but left the cursor in the left rail, so the next Tab walked the rail again before reaching the page it had just opened. The window has one focus signal now, the accent ring, on inputs, buttons, switches and tabs; the switches and the settings tabs drew a white border before, which read as a selected control rather than as focus.
- `scripts/preflight.sh` checks free space before a build or a screenshot run, and says "disk full" in one line. A full disk had made the compiler fail with an unrelated error and made screenshots come out as zero-byte files that looked like a crash.

Checked on Linux with the v0.0.94 build: the whole screenshot tour of every page and sheet, the settings page before and after in the same frame, the install bar photographed mid-install on an FTB pack ("files 948/1421", bar two thirds across), and a keyboard walk of the settings page with one picture per Tab stop. 269 core tests, 51 headless GUI tests and 7 edge tests pass, clippy is clean and the file audit is clean. Windows and macOS await a real machine, as before.

## 0.0.93

A pass over what the window writes: numbers read as words, and errors read as sentences.

- A fresh instance said "played 0 min". It says "never played" on the card and "never" in the overview row now, because a new instance has not been played.
- The mod browser printed raw download counts next to each result ("Fabulously Optimized 20086185"). They read "20.1M downloads" now, and the small cases are spelled out ("no downloads", "1 download").
- The activity page said "crashed at 21:44" for a launch from three days earlier, because only a clock time was stored. The record keeps the moment now, and the page says "just now", "12 min ago", "at 21:44", "yesterday at 21:44" or "3 days ago". Records written before this change still read as they did.
- Sizes were truncated by integer division: a 12.5 MB backup showed as "12 MB", a 999 999 byte file as "999 KB". One formatter covers B, KB, MB and GB with a decimal place.
- Seven messages wrote a count with "(s)" in the middle ("2 private item(s) removed", "3 change(s)", "installing 2 pack(s)") and two said "1 mods". Every count now carries its noun: "1 mod", "3 mods", "1 change".
- Errors read as sentences. The window printed the core error enum as stored, so a toast could say "io: Permission denied (os error 13)". One function turns each error into words a person can act on ("kokomc is not allowed to change that file"), and both the command line's error line and the window use it. The log keeps the raw form.
- The compiler is pinned in `rust-toolchain.toml` (1.99.0 with rustfmt and clippy), so the build machine and CI format the same way. Two rustfmt versions had disagreed on where one line wraps, which turned a green local check into a red CI run.
- Removed a callback the interface declared and nothing called.

Checked on Linux with the v0.0.93 build: the screenshot tour of every page and sheet ran clean, and the card text ("never played") and the download counts ("20.1M downloads") are seen in those pictures. The rest is covered by tests rather than by eye: the age words, the size formatter, the count helper and the error sentences each have unit tests at their boundaries. 268 core tests, 50 headless GUI tests and 7 edge tests pass, clippy is clean and the file audit is clean. Windows and macOS await a real machine, as before.

## 0.0.92

The new instance sheet says when a name is already taken.

- Typing a name an instance already had used to make a second instance with the same name on its card, so two cards read the same and you could not tell which was which. The sheet now says "an instance called ptest already exists; pick another name" and holds the create button until the name changes.
- Nothing else about creating an instance changes; the name is checked as you type.
- Checked in the window on Linux with the v0.0.92 build; Windows and macOS await real-machine confirmation.

## 0.0.91

A proxy set in the settings file is used now, and a dead one says so.

- kokomc has carried a proxy setting and never used it: downloads went straight out, so on a machine that can only reach the internet through a proxy, installing anything failed with no way to fix it from the app.
- Every download goes through the proxy when one is set: game files, the Java runtime and mods alike.
- When a launch fails and a proxy is set, the message names it, so a wrong or dead proxy is not mistaken for having no internet. A dead proxy now reads "error sending request (a proxy is set: http://127.0.0.1:1; check it or clear it)".
- Checked on Linux with the v0.0.91 build: with a dead proxy set, the launch fails and says why; with the proxy cleared, the version list downloads normally, and a full install and a real game launch completed on the build before this one with the same downloader. Windows and macOS await real-machine confirmation.

## 0.0.90

A launch that fails at once now says why, in the window.

- Pressing play when something the launcher needs is missing (no account, for example) ended in a desktop notice that said the game stopped with code 1 and sent you to the logs tab, while no log had been written, and the window itself said nothing.
- The launcher now waits for the launch's own last words before it decides what happened, so the reason it gave appears in a dialog in the window with the fix it names. A launch that never started is titled "the game did not start" and does not offer a logs button when there is no log to open.
- The activity row reads "did not start after 0 s" instead of pointing at a log that does not exist.
- Checked in the window on Linux with the v0.0.90 build by pressing play on a fresh instance with no account; Windows and macOS await real-machine confirmation.

## 0.0.89

The settings page fits a narrow window again.

- 0.0.88 stopped the window at 980px wide so the two columns could not be cut off, which meant the window could not be made narrow at all. The two columns now stack into one when the window is under 900px wide, and the minimum width goes back to 760px, so a small window or a side-by-side window works and every setting stays reachable.
- The columns are the same rows in the same order either way; only the arrangement changes.
- The local server page gets the same treatment: the notes column moves under the setup form on a narrow window instead of running off the right edge, where its text was being cut off before.
- Checked at 800x600 and at the default 980x640 in the window on Linux with the v0.0.89 build; Windows and macOS await real-machine confirmation.

## 0.0.88

The settings page can no longer be cut off by a narrow window.

- Below about 980px the two columns ran past the window edge: the "save" buttons, the third tab on a row and the backups note all lost their right side, with no way to scroll to them. The window now stops at 980px wide, which is the width that page is laid out for, so nothing gets clipped.
- Checked with a window manager that honours the minimum: asking for 800x520 gives 980x520 and the settings page shows every control. Checked in the window on Linux with the v0.0.88 build; Windows and macOS await real-machine confirmation.

## 0.0.87

Instance cards stop cutting the playtime in half on a smaller window.

- The second line of a card was one string: version, loader and playtime together. A narrow window sliced its tail, so the playtime read "played..." and the number was gone. The line is laid out in pieces now. The version always shows, the loader steps aside once a card gets narrow, and the playtime is never cut.
- Checked at 800x520 and at the default 980x640 in the window on Linux with the v0.0.87 build; Windows and macOS await real-machine confirmation.

## 0.0.86

The activity page has something to show when nothing is running.

- Under the buttons it lists the instances you have played, most recent first, with the loader, the version, the playtime and a play button on each row. The list only shows when nothing is running, so it never pushes live launch or download rows down the page.
- The rows come from the playtime and last-launched stamps kokomc already keeps for every instance, so there is nothing new to set up.
- Checked in the window on Linux with the v0.0.86 build; Windows and macOS await real-machine confirmation.

## 0.0.85

The bedrock and local server pages stop being one narrow column with a blank page under it.

- Bedrock is two columns now: game builds on the left with the import row under the list, the mcpelauncher backend on the right with its own note and buttons. The page uses the width instead of trailing off at the left edge.
- The local server page got the same shape: the setup form and its buttons on the left, a notes column on the right holding the EULA line, the cached-version hint and the status line that used to sit under everything.
- Checked in the window on Linux with the v0.0.85 build; Windows and macOS await real-machine confirmation.

## 0.0.84

The new instance sheet now fits its own buttons.

- The sheet had a fixed height (258px plus a row per version suggestion), and at 980x640 the cancel and create buttons landed outside the panel, floating on the dimmed page behind it. The sheet sizes to its content now, the way the update and crash dialogs already did, so the suggestion list grows the panel instead of overflowing it.
- Checked in the window on Linux with the v0.0.84 build; Windows and macOS await real-machine confirmation.

## 0.0.83

The settings page stops slicing its hints, and the about page stops having a hole in it.

### Settings

- The hint inside the curseforge key box, the microsoft id box and the discord app id box was a whole sentence in a narrow field, so it got cut in half ("only for Curs", "needed for Microsoft s", "your own, discord"). Each field says "optional" now and the pointer sits under it on its own line: "key from console.curseforge.com", "see docs/microsoft-login.md", "from discord.com/developers".
- The left column used to stop at "include pre-releases" while the right one ran on to backups, leaving a third of the page blank. "check now" moved under the toggles, so the columns end within a row of each other.

### About

- 0.0.82 put a full-height panel beside the text and pinned the Slint card to its bottom, which left a hole in the middle of the box.
- The panel hugs its rows now and the card sits right under it. The left column carries a keys list, so both columns end at about the same height with content instead of air.
- Checked in the window on Linux with the v0.0.83 build at 980x640: no cut hint on the settings page, both columns end together, and the about page has no box with a hole in it.
- Windows and macOS await real-machine confirmation.

## 0.0.82

The about page says where things live.

### About

- More than half of the about page was empty below the Slint card, and the card sat in the middle of the sheet with nothing beside it.
- The page is two columns now. The name, version and attribution stay on the left. On the right a panel lists what a support question usually needs: the version, the license, and the folder where the instances and the settings file live. The Slint card sits at the bottom of that panel.
- Checked in the window on Linux with the v0.0.82 build at 980x640: the panel runs the height of the page, the paths match the data folder the launcher was started with, and nothing overflows.
- Windows and macOS await real-machine confirmation.

## 0.0.81

Two rows on the settings page no longer run past the right edge.

### Settings

- The jvm preset row (vanilla / performance / modded) finished hard against the window edge at the default size, with the last tab's text touching the border, and the launch row underneath was nearly as tight. The tabs are slightly narrower now and those two rows sit closer together, so both end inside the page margin with room to spare.
- Checked in the window on Linux with the v0.0.81 build at 980x640: the preset row now stops about ten pixels inside the margin and the launch row further in, nothing clipped.
- Windows and macOS await real-machine confirmation.

## 0.0.80

The instances list no longer cuts a card in half.

### The last card

- 0.0.78 moved the list when Tab reached a card below the fold, but it only made sure the play button was on screen. The card itself could still be sliced by the bottom edge, with the name and the played line half visible, and the last row was the worst case.
- Focus now lands on the card instead of the button inside it, so the list brings the whole card into view. A little air sits under the last row, so the last card never rests against the bottom edge, whether focus got there with Tab or you wheeled to the end.
- One change worth knowing: Enter on a focused card now plays the instance, which is what the play button does. `o`, or Ctrl+Enter, opens the instance page instead. The play button still works with the mouse and is out of the Tab order, since the card around it already carries the focus.
- Checked in the window on Linux with the v0.0.80 build and twenty instances: Tab through the list lands each card whole, the last card is fully on screen with space under it, and the wheel to the end leaves the last row whole.
- Windows and macOS await real-machine confirmation.

## 0.0.79

The launcher opens the size you left it.

### Window size

- Every start used to open a 980x640 window in the top left corner, however you had sized it the last time. Resizing it every morning was part of the routine.
- The launcher now notes the window size, and whether it was maximized, as the window closes. The title bar close button and a window manager close both count. The next start opens the same way, and un-maximizing goes back to the size you had before rather than to the default.
- The size lives in the settings file next to the rest, so it survives a crash too.
- Checked in the window on Linux with the v0.0.79 build: resized to 1200x780, closed, reopened at 1200x780; maximized, closed, reopened maximized.
- Windows and macOS await real-machine confirmation.

## 0.0.78

The instances page keeps up when you have a lot of instances.

### A long list

- Past roughly fourteen instances the cards ran off the bottom of the window. There was no scroll, so the rest could not be reached, and Tab could still focus a card that was out of sight.
- The grid now scrolls. The mouse wheel moves it, and when Tab or the arrow keys put focus on a card that is out of view, the list moves just enough to bring it back.
- Checked in the window on Linux with the v0.0.78 build and twenty instances: the wheel scrolls to the last row, and Tab walks from the first card to the last with the focus ring always in view.
- Windows and macOS await real-machine confirmation.

## 0.0.77

An instance's overview page fits the window too.

### Overview

- The same problem as the settings page, one page over. On a 1.21.4 instance the overview was taller than the window, so the "copy options from another instance" row sat below the bottom edge while Tab could still reach it, and the focus ring went off screen.
- The details now sit in two columns, four rows each, the java path and notes boxes share a row, and the page spacing is a step tighter, so the whole overview is on screen at the default size.
- Checked in the window on Linux with the v0.0.77 build: every control is visible without scrolling and Tab reaches the last row with the focus ring in view.
- Windows and macOS await real-machine confirmation.

## 0.0.76

The settings page fits the window, so nothing hides below the fold.

### Two columns

- At the default window size the settings page was taller than the space it had. The microsoft id box, "check now", backups and the author line sat below the bottom edge, and Tab could reach them while the page stayed put, so the focus ring walked off the screen and the keyboard looked broken.
- The toggles now sit in a left column and the rest in a right column, so the whole page is on screen at once. A few labels and boxes were tightened to match ("on game launch", "microsoft id"), and nothing runs past the right edge.
- Checked in the window on Linux with the v0.0.76 build at the default size: every control is visible without scrolling, and Tab walks the page with the focus ring always in view. The mouse wheel over the page leaves it as it is.
- Windows and macOS await real-machine confirmation.

## 0.0.75

The activity page remembers the last launch after a restart.

### Last launch

- A game you started used to be forgotten the moment the window closed. After a crash and a restart the activity page said "nothing running", with no sign of what had happened, and "retry last launch" was greyed out even though you had started something a minute earlier.
- The launcher now notes the launch as it starts one and again when it ends, and reads that note back when it starts. The activity page shows a line above the list, `last launch: probe, stopped at 22:03`, and retry works from the first second after a restart.
- The line says how it ended: finished cleanly, stopped, crashed, or, when kokomc closed while the game was still up, that it was running when kokomc closed. It does not claim to know how a game ended when it was never told.
- The note is its own small file under `cache`, not a setting, so writing it cannot race a settings save. A missing or damaged file reads as no note and the page falls back to what it did before.

### Labels

- Checked in the window on Linux with the v0.0.75 build (footer reads v0.0.75), against a data directory holding one 1.21.4 instance: starting it showed `last launch: probe, running since 22:03` with the row live underneath; stopping it turned the line into `last launch: probe, stopped at 22:03`; closing the launcher and starting it again brought the page back with the same line and retry enabled; clicking retry started the instance again and the line went back to running.
- The file on disk after the stop read `{"instance": "probe", "outcome": "stopped", "at": "22:03"}`.
- The crashed wording shares the exit branch the crash report already used. No crash was produced in this window, so that one line is code-level only.
- Windows and macOS await real-machine confirmation.

## 0.0.74

The Minecraft version boxes suggest versions as you type.

### Versions as you type

- The three places that take a Minecraft version - the new instance sheet, an instance's own version box on its overview, and the local server page - used to be blank boxes you had to know a version name for. Typing in any of them now lists matching versions from the version list the launcher already cached, newest first, with the kind beside each one so a snapshot is not mistaken for a release.
- Releases come first, then snapshots and old builds, so a number like `1` lists the newest releases first while `25` or `25w` still reaches a snapshot. Versions that start with what you typed come before ones that only contain it, and an empty box shows no list at all.
- Clicking a suggestion fills the box and clears the list. The new instance sheet grows to fit the list and shrinks back when it clears, so nothing spills past the sheet.
- The arrow keys walk the list and Enter takes the highlighted row, so Enter picks a version instead of submitting the form while the list is open. Escape closes it, and the first row starts highlighted.
- With nothing cached yet, the launcher starts the version list download when it starts, unless you have turned off the version manifest fetch or are offline. Type before it lands and the list fills in for whatever is in the box by then, so one keystroke is enough.

### Labels

- Checked in the window on Linux with the v0.0.74 build (footer reads v0.0.74). Against a cached list: typing `1.2` in the new instance sheet listed 1.21.11, 1.21.10, 1.21.9, 1.21.8; clicking one filled the box; the instance overview and the server page listed the same way for `1.2` and `1.20`.
- Against an empty data directory with no cached list: one keystroke (`1`) brought the list up once the download landed, with no second keystroke; two presses of the down arrow moved the highlight to 1.21.9, and Enter put 1.21.9 in the box and closed the list without creating an instance. Typing `25w` listed 25w46a, 25w45a, 25w44a and 25w43a marked snapshot.
- Windows and macOS await real-machine confirmation.

### Build notes

- The test job is pinned to ubuntu-22.04. The ubuntu-latest image moved to 26.04, which no longer carries the X11 and font development packages the GUI tests link against, so the install step failed before any test ran.

## 0.0.73

The command line stops sending a first-time user down dead ends.

### First run

- `kokomc launch` with no account said "run `kokomc login` first", which reads as if a Microsoft account were required. It now also names the offline profile: `kokomc account add-offline NAME`. The skin command's no-account message says the same.
- `kokomc import` on a path that does not exist said "io: No such file or directory" without naming the path. It now names it and lists what import takes: a .mrpack, a CurseForge zip, a Prism or MultiMC folder, or an FTB id.
- `kokomc import --help` did not mention FTB packs at all. It now says `ftb:96` works and that `kokomc mods ftb-search NAME` finds the ids.

### Labels

- Ran on Linux against the live FTB API: `mods ftb-search`, then `import ftb:19` installed Skyfactory 2.5 (547 files, 1.7.10 Forge), `instance show` named the pack and version, and `launch` ran the game until it stopped for want of a display in this headless shell. Windows and macOS await real-machine confirmation.

## 0.0.72

An instance says which modpack it came from.

### Modpacks

- A pack install already recorded the pack name and version on the instance, and nothing showed it: three pack instances looked alike, and the only way to tell them apart was to open the pack record file. An instance card now names the pack where a plain instance names its loader, and the instance page has a pack row with the name and version, or "not from a pack" for an instance you built yourself.
- The card's second line stopped short of the play button and elides when it is too long, instead of running underneath the button as it did once that line had a pack name in it.
- `kokomc instance show` and `kokomc instance list --json` carry the pack name and version, so a script can tell pack instances apart without reading the record file.

### Labels

- Checked in the window on Linux against a pack record written by hand; the pack record itself comes from the FTB and Modrinth install paths, which the pack tests cover in CI. Windows and macOS await real-machine confirmation.

## 0.0.71

The flatpak bundle builds again, and the java page says which version goes with what.

### Packaging

- 0.0.70's tag build failed on the flatpak job, and the next run failed on the test job: the image GitHub hands out for ubuntu-latest stopped carrying the packages both jobs install, so the install step found nothing and the release was skipped. The flatpak job now runs on a pinned ubuntu-24.04 image, and the jobs that install the X11 and font development packages enable universe first. Checked in CI only; the flatpak bundle itself awaits a real-machine install.
- 0.0.70's code is unchanged in this release and ships here.

### Java

- The java page says which major version goes with which Minecraft version: 1.20.5 and newer need 21, 1.18 to 1.20.4 need 17, older versions 8. The page already said the right runtime is fetched on first launch, but the install box only offered "major version, like 21".

## 0.0.70

## 0.0.70

The modpacks tab installs a pack from a code, and says what a pack does.

### Modpacks

- A pack is not a mod: it installs as its own instance, with the loader and Minecraft version it asks for. The sheet now says that above the list, and its button reads install selected instead of download selected, so it is clear the pack does not land in the instance you were looking at.
- Packs also install from a typed code now, next to the search box: an FTB pack id (96 or ftb:96) or a Modrinth slug (better-mc). Before, a pack you already knew the id of had to be found by searching for it.
- The install runs through the same path as the selected rows and opens the new instance when it lands.

## 0.0.69

## 0.0.69

Signing in to Microsoft now shows the code where you can read it.

### Accounts

- The sign-in is a device code: Microsoft shows a page, you type a short code on it. That code used to arrive inside one long sentence in the status line, next to the address of the page, so the thing you actually have to type was buried in a paragraph. The code now sits on its own in large type, with a copy code button beside it and an open the page button that takes you straight to the Microsoft page.
- With no accounts yet the page says what the two options get you: an offline profile plays singleplayer and LAN and any server that does not check accounts, and an online-mode server asks for a Microsoft account. Before, an empty accounts page was just a heading and the buttons.
- The code clears itself when the sign-in finishes, is cancelled, or fails, so a dead code is never left sitting on the page.

## 0.0.68

## 0.0.68

The local server page starts from a version that exists.

### Servers

- The version box on the local server page came prefilled with a fixed 1.21.1, which was a real version once and now just quietly sets up an old server. It fills itself with the newest release from the version list kokomc already keeps for instances, there is a newest button to put that version back after you have typed something else, and the page says which version that is.
- With no version list cached yet the box stays empty and the page says what to do: type a version such as 1.21.8, or launch any instance once so kokomc fetches the list.
- Checked on Linux in the window on this build: with a cached version list the page filled the version box with 1.21.8 and named it in the line below, the newest button put 1.21.8 back after 1.20.1 was typed over it, and with no cached list the box stayed empty with the sentence saying what to type. Windows and macOS await real-machine confirmation.

## 0.0.67

The bedrock page names the backend step, and play says so before it fails.

### Bedrock

- Bedrock needs two downloads: the mcpelauncher backend and your own APK. The page only mentioned the second one, and its backend buttons read "check for update" and "update now", which do not sound like the thing you need on a fresh install. With no backend yet the page now says that step plainly and the button reads "download backend"; once it is installed the buttons go back to check for update and update now, and the backend line refreshes without a restart.
- Pressing play on a Bedrock instance with game files but no backend started a launch that could only fail. It now says the backend is missing and opens the bedrock page, the same way the missing-APK case does.
- Checked on Linux in the window on this build: with a fake imported build and no backend, play on the Bedrock instance opened the bedrock page and the toast read "the bedrock backend is not set up yet: download it on the bedrock page", with the download backend button and the step line on the page. The real download itself awaits real-machine confirmation. Windows and macOS await real-machine confirmation.

## 0.0.66

The bedrock page can find your APK instead of asking you to type a path.

### Bedrock

- Importing the game files meant typing the full path to your APK into a box, which is a hard stop for anyone who does not know where their download went. There is a browse button now: it opens at your Downloads folder (or the folder of the path already in the box), lists folders first and then the .apk files, and clicking one fills the path in.
- The empty state on that page used to read "no game build imported". It now says what to do: browse to the .apk from your own Google Play purchase, then press import.
- A wrong path gets a plain sentence before anything runs: a file that is not there says so and points at browse, and a file that is not an .apk says that instead of failing inside the extractor.
- Checked on Linux in the window on this build: the browse sheet listed a folder tree and an .apk, clicking the file filled the path box, and a .txt typed into the same box was refused with the plain message. Windows and macOS await real-machine confirmation.

## 0.0.65

Bedrock says what to do before it can play, and toasts fit their message.

### Bedrock

- Pressing play on a Bedrock instance with no imported game started a launch that could only fail; the crash dialog explained it afterwards. The play button now opens the bedrock page and says the game files are missing, which is the page where you import your own APK.
- Toasts were a fixed 360px box, so a longer message was cut off mid-word and the one thing it had to say was the part that went missing. A toast sizes to its message now, up to 620px.
- Checked on Linux in the window on this build: with no APK imported, play on the Bedrock instance opened the bedrock page and the toast read "no game files yet: import your Bedrock APK first" in full. Windows and macOS await real-machine confirmation.

## 0.0.64

The instance page uses the whole width.

### Instances

- On a page whose details are short, like a Bedrock instance, the overview stopped at the width of its table: the import line wrapped into a narrow column and the buttons at the bottom were squeezed until their labels were cut ("duplicat", "back up i"). The overview fills the page now, so the rows, the fields and the button row get the full width.
- Checked on Linux in the window on this build: a Bedrock instance's overview showed the import line across the page and a full duplicate / back up instance / delete instance row, and a Fabric instance's overview looked as it did before. Windows and macOS await real-machine confirmation.

## 0.0.63

A new Bedrock instance says it has no game files.

### Bedrock

- The overview of a Bedrock instance now shows the game build it will use, and says none yet while nothing is imported. Before this a fresh Bedrock instance looked ready to play, and the only sign that it was not came when the launch failed.
- When nothing is imported, a line under the table says where the files come from: import your own Minecraft Bedrock APK on the bedrock page, then pick the build below. kokomc still never downloads the game.
- Checked on Linux in the window on this build: a new Bedrock instance with no APK showed game files: none yet and the import line, and the same page for an instance whose build is imported shows the build label (the four label cases are covered by unit tests, checked in CI). Windows and macOS await real-machine confirmation.

## 0.0.62

Installing a modpack opens the instance it made.

### Modpacks

- Installing a pack from the browse sheet left you in the sheet, with the new instance somewhere behind it: you had to close the sheet, go back to the grid and find the pack's instance yourself. The install now opens it. When the pack finishes, the sheet closes and the instance page it created is on screen.
- The jump only happens when the install added exactly one instance, so installing several packs at once leaves you in the sheet with the status lines instead of picking one at random.
- Checked on Linux in the window on this build: the browse sheet searched "fabulously", the modpacks tab listed Fabulously Optimized, selecting it and pressing download selected installed it, the sheet closed on its own and the Fabulously Optimized page was on screen (26.2 Fabric, 49 mods). Windows and macOS await real-machine confirmation.

## 0.0.61

Keyboard shortcuts keep working after Enter opens an instance.

### Instances

- Pressing Enter in the filter to open an instance left the keyboard on the filter field, and the instances page that holds it had just been hidden. Ctrl+N, Ctrl+K and the page keys then went nowhere until you clicked something. Opening an instance that way hands the keyboard back to the window now, so the shortcuts work straight away.
- Checked on Linux in the window on this build: with the grid filtered to one instance, Enter opened its page and Ctrl+N opened the new instance sheet right after it. Windows and macOS await real-machine confirmation.

## 0.0.60

Two small keyboard fixes around the instances page.

### Instances

- Enter in the filter opens the instance it leaves behind when the search narrows the grid to one, so a name and Enter gets you to its page.
- Dismissing the new instance sheet keeps what you typed. The cancel button and a click beside the sheet already did, but Esc wiped the name, the version and the loader tab, so the same sheet behaved two ways. Every way out keeps the draft now, and only a finished create clears it.
- Checked on Linux in the window on this build: with the grid filtered to one instance, Enter in the filter opened that instance's page; typing a name in the new instance sheet and pressing Esc closed it, and Ctrl+N again showed the same name still in the field. Windows and macOS await real-machine confirmation.

## 0.0.59

Find your instances from the keyboard, and clear the filter with Esc.

### Instances

- Ctrl+F jumps to the instances page and puts the cursor in the filter field, so you can start typing a name without reaching for the mouse.
- Esc in the filter now clears it. Before this, the filter kept its text and the only way back to the full list was to delete the search by hand.
- Checked on Linux in the window on this build: typing zzz in the filter showed the nothing matches line, Esc put the full list back, and Ctrl+F put the cursor in the filter so typing min narrowed the grid. Windows and macOS await real-machine confirmation.

## 0.0.58

The first screen a new install shows takes Enter.

### First run

- On the first instance step, Enter in the name or version field did nothing, so the only way on was the mouse. Enter in either field now creates the instance, the same path the create button runs.
- While a field is empty the create button stays greyed and a line under the fields says a name and a version are needed before the instance can be created. The wizard box sizes to what it holds now, so that line does not push the buttons past the edge.
- The Bedrock import row takes Enter in its label field too: with a path filled in, Enter starts the import the button starts.
- Checked on Linux in the window on this build: the second step of the first run showed the name and version filled and the create button live; emptying the name put the line under the fields and greyed the button; typing a name and pressing Enter in that field created the instance and closed the wizard. Windows and macOS await real-machine confirmation.

## 0.0.57

The new instance sheet says what it waits for.

### New instance

- With the name field empty the create button was greyed out and Enter did nothing, and nothing on the sheet said why. A line under the name field now says a name is needed, and it disappears as soon as one is typed.
- Checked on Linux in the window on this build: opening the sheet with Ctrl+N showed the line and a greyed create button, typing a name removed the line and brought the button back. Windows and macOS await real-machine confirmation.

## 0.0.56

Arrow keys move between instances.

### Instances

- A focused instance card now takes the arrow keys: left and right move to the card beside it, up and down move a row, and the focus border follows. Before this, the only way along the grid was Tab, which also stops on every card's play button, so crossing a row of ten instances meant twenty presses.
- The arrows stop at the edges of the grid instead of wrapping to a card in another row.
- Checked on Linux in the window on this build: with three instances, Tab reached the first card, the right arrow moved the border to the second, the down arrow to the card below the first column, and Enter opened whichever card held the border. Windows and macOS await real-machine confirmation.

## 0.0.55

The window resizes from the top too.

### Window

- The window has no frame, so every edge it can be dragged by is drawn in the app. The top edge and the two top corners were missing: the only way to make the window taller was to drag the bottom edge, and the very top of the window moved it instead. Dragging the top edge now changes the height from above, and the top corners resize both sides, like the bottom ones already did.
- Checked on Linux in the window on this build: dragging the top edge down shortened the window and the title bar followed, and dragging the top-left corner moved both the left side and the top. Windows and macOS await real-machine confirmation.

## 0.0.54

Instances open from the keyboard.

### Instances

- The instance cards could be clicked but not reached from the keyboard. Tab stopped on each card's play button and skipped the card itself, so there was no keyboard way to open an instance. A card now takes focus, draws the accent border while it holds it, and Enter or Space opens it the way a click does. Tab reaches the card first, then its play button.
- The card forwards keys it does not use, so Esc, Ctrl+K and Ctrl+N still work from it.
- Checked on Linux in the window on this build: Tab from the sidebar landed on the first card with the border lit, Enter opened that instance's overview, and Esc came back. Windows and macOS await real-machine confirmation.

## 0.0.53

The save row says why it will not save.

### Instance overview

- The memory field takes an empty value or a number of MB, 512 or more. Anything else, "200" or a word, could still be typed and the save button still looked ready, and pressing it only produced the error message. The button is disabled while the value cannot be saved, Enter does nothing, and a line under the row says what the field wants.
- Checked on Linux in the window on this build: with 200 in the field the line appears and save is greyed, and Enter left max_mem_mb at 4096. Typing 4096 again brings save back.

Windows and macOS await real-machine confirmation.

## 0.0.52

The apply version button waits for a version.

### Instance overview

- With the version field empty, the apply version button could still be pressed and Enter could still arm it. Confirming either way only ended in the "enter a Minecraft version" message, so the button offered a change that could not be made. It is disabled while the field is empty now, and Enter does nothing until a version is typed. That is the rule the save button next to the name field already followed.
- Checked on Linux in the window on this build: with the field cleared, the button greyed out and Enter left instance.cfg untouched.

Windows and macOS await real-machine confirmation.

## 0.0.51

The version field asks before it changes anything.

### Instance overview

- In 0.0.49 Enter in the version field applied the version and loader straight away, while the button needed two clicks and showed the "sure? mods" warning. The same change had two paths and only one of them asked. Enter now goes through the button's path: the first press arms it, the button turns red and reads "sure? mods", the second press saves. 0.0.49's Enter skipped that warning; this release fixes it.
- The armed state clears when the version text changes, when another loader tab is picked, or when another instance is opened, so a warning armed for one change can never confirm a different one.
- Checked on Linux in the window on this build: with the field showing 1.20.4 and 1.21 typed in, one Enter left instance.cfg at 1.20.4 and armed the button; a second Enter wrote 1.21. Editing the field after arming, and picking the fabric tab after arming, both put the button back to "apply version" and left instance.cfg alone.

Windows and macOS await real-machine confirmation.

## 0.0.50

Pages whose lists can grow scroll now.

### Accounts, local server, activity

- The accounts page, the local server page and the activity page drew their content straight into the window. With enough accounts, set-up servers or finished launches the rows ran past the bottom edge and the controls underneath could not be reached at all. All three scroll now.
- Checked on Linux in the window: ten offline profiles filled the accounts page and the wheel brought the "offline name", "add offline" and "sign in with microsoft" row back into view. The server and activity pages use the same wrapper and are checked in CI only, because no machine here has enough servers or launch rows to overflow them.
- The instance overview got the same treatment in 0.0.49.

Windows and macOS await real-machine confirmation.

## 0.0.49

An instance's Minecraft version and loader can be changed from the window.

### Instances

- The overview tab said "versions and loaders: kokomc instance --help" and left it at that, so moving an instance to another Minecraft version or loader meant the command line. The overview now has a version field and tabs for vanilla, fabric, quilt, forge and neoforge, with one button to apply them.
- Applying takes two clicks: the first turns the button red and reads "sure? mods", because the mods in an instance are built for one version and one loader. Your worlds stay where they are, and the line above the field says so. Enter in the version field applies straight away, the way Enter works in the other detail fields.
- Picking a different loader clears the stored loader version, so the next launch resolves the newest build for the loader you picked instead of reusing one that belonged to the old loader.
- The overview page scrolls now. The new section pushed its last rows past the bottom of the window, and a page that ends below the window with no way to reach the rest is worse than the space it replaced.
- Checked on Linux in the window: probe2 went from 1.21.1 Vanilla to 1.20.1 Fabric with the two-step button, then to 1.20.4 with Enter in the version field; instance.cfg carried mc_version and the loader kind each time and the header followed. A headless test covers the save and the reload.

Windows and macOS await real-machine confirmation.

## 0.0.48

Enter now works in the server form and in the version field of the new-instance sheet.

### Servers

- The server form wanted a name and a Minecraft version, and then a click on set up. Enter in either field now starts the same set up, with the checks the button already runs: a name that is not a plain folder name stops with its message, an empty version stops with "enter a Minecraft version", and Enter does nothing while a server is running.
- Checked on Linux in the window: with the name probe and version 1.21.1, Enter in the version field set the server up and the paper jar landed in servers/probe. With the fields empty, Enter showed the same two messages the button gives.

### New instances

- The sheet created the instance when you pressed Enter in the name field, but Enter in the version field did nothing, so the last thing you typed needed a click on create. Both fields create now, with the same reset afterwards.
- Checked on Linux in the window: name entertest, version 1.21.1, Enter in the version field, and the sheet closed with the instance in the list.

Windows and macOS await real-machine confirmation.

## 0.0.47

The theme you pick is remembered.

### Settings

- The dark theme switch only changed the window in front of you. It never wrote the choice down, so the next start was dark again however many times you turned it off. The choice is saved now, and the window opens with it.
- Settings has carried a theme value since the first release, but nothing read it when the window started either. Both ends are wired now, so "dark theme" off means light on every launch.
- Checked on Linux in the window: turning the switch off wrote theme = "light" to settings.toml, the window went light straight away, and the next launch started light with a light title bar too. The headless window test covers the write and the startup read. Windows and macOS await real-machine confirmation.

## 0.0.46

The microsoft client id field saves now, and Enter saves the field you are typing in.

### Settings and accounts

- The microsoft client id field did not save. It arrived in 0.0.44, but the settings handler had no case for it and quietly dropped the value, so settings.toml stayed empty and sign-in kept saying it needed a client id no matter how many times you pasted one. Paste the id, press save or Enter, and it is written.
- Most settings fields only saved through their save button: the discord app id, the two new-instance memory limits, downloads at once, the curseforge key and the microsoft client id. Enter now saves any of them, the way Enter already worked in the new-instance sheet and the instance detail fields.
- The offline name field on the accounts page does the same: type a name, press Enter, and the profile is added and the field cleared.
- Checked on Linux in the window: typing a client id and pressing Enter wrote ms_client_id to settings.toml, and a headless window test covers the handler. Windows and macOS await real-machine confirmation.

## 0.0.45

A sign-in that never finishes can be stopped.

### Accounts

- The sign-in button had no way out. If the Microsoft page never came back, or the network dropped halfway, the button sat on "waiting for Microsoft..." and the only fix was to restart the app. While a sign-in runs there is now a "cancel" button beside it: it stops the sign-in process, says "sign-in cancelled", and gives the sign-in button back.
- A stopped sign-in says nothing more. Its late result is dropped instead of overwriting the status line, and it does not rebuild the account list behind the page.
- A sign-in that finished without printing a last line now says "signed in. That account is ready to use." instead of a sentence that started with a full stop.
- Checked in CI and in the headless window test: cancel clears the busy state and the page says "sign-in cancelled". The cancel button only appears while a sign-in runs, and a sign-in cannot be made to hang on demand here without a working client id, so the running state was not photographed. Windows and macOS await real-machine confirmation.

## 0.0.44

Microsoft sign-in from the window, and removing an account asks first.

### Accounts

- Signing in needed the command line. The accounts page only offered offline profiles, so the one thing that needs a Microsoft account, an online server, could not be set up in the app at all. There is now a "sign in with microsoft" button. It shows the address and code Microsoft gives you, keeps the window open, and fills the account list when you finish.
- The client id that sign-in needs had no field in the window either. Settings now has "microsoft client id" next to the CurseForge key, and pressing sign in without one says where to put it.
- "remove" on an account now asks first: the label turns red and reads "sure? sign-in goes". A Microsoft account loses its saved sign-in when it is removed, so one click should not do it. It uses the same short delay as the instance delete, so a double-click only arms it.
- docs/microsoft-login.md exists now. Three error messages pointed at it and the file was never written; it has the app registration steps, where to paste the id, and what each sign-in error means.
- Checked on Linux in the window: the button ran the flow and reported the missing client id, and the armed remove asked and then removed the account. A finished Microsoft sign-in was not run, because there is no account to sign in with here; Windows and macOS await real-machine confirmation.

## 0.0.43

You can delete an instance from the window now.

### Instances

- The window had no way to delete an instance: the command line could, the app could not. The overview tab now ends with "delete instance". The first click arms it (the label turns red and reads "sure? worlds too"), and a click at least 0.7s later deletes the folder and puts you back on the instances list.
- A double-click cannot blow through that confirm. The arming is remembered by the launcher rather than the button, so a fast second click only keeps it armed, and opening a different instance starts over. Deleting is refused while that instance is running.
- The instances filter said "No instances yet" whenever it matched nothing, which read like the list had been wiped. It now says "Nothing matches <text>. Clear the filter to see every instance again."
- Checked on Linux in the window: a double-click only armed the button, a later click deleted the instance and left the other one alone, and the filter message appeared for a search with no hits. Windows and macOS await real-machine confirmation.

## 0.0.42

The server page shows what you already set up.

### Local server

- The server page had no list, so a server set up last week was invisible: you had to remember its name and version and type them again. The page now lists every set-up server with its Minecraft version and kind, and "open" fills the form from that row.
- "start" and "geyser" are greyed until the name in the form is a server that exists, and geyser only lights up for a Paper server. The EULA button follows the server you open, so a name with nothing behind it never looks like an accepted EULA, which would have written eula.txt for you.
- Starting a server whose EULA is not accepted now says that in plain words and points at the EULA button, instead of quoting a command line. Failure text from the command line loses its "error: " prefix on the way to the page.
- Checked on Linux: two set-up servers listed, "open" loaded version and kind, buttons greyed out for a name with nothing behind it, and start on an unaccepted server showed the new message. Windows and macOS await real-machine confirmation.

### Command line

- `local-server list` prints the version and kind next to each name.
- `local-server setup` records the kind next to the version in the server folder, so the launcher can describe a server it did not set up in this session.

## 0.0.41

The pack details panel fits its content.

### Modpacks

- The details panel in the modpack browser was always as tall as the whole sheet, so a short description (every FTB pack) left it mostly empty. It now sits at the top of the sheet, sizes to its content and grows up to the sheet height for long Modrinth descriptions, which scroll.
- Checked on Linux: an FTB pack's details panel is a short box, and a long Modrinth description (SporeBlock) fills the height and scrolls. Windows and macOS await real-machine confirmation.

## 0.0.40

Details on FTB packs.

### Modpacks

- Pressing "details" on an FTB row in the modpack browser showed a long title running off the panel and "could not load details", because details only knew Modrinth. It now shows the pack's short description and a line saying how it installs. Long titles in the details panel wrap instead of running off.
- Checked on Linux: the details panel for "FTB Presents Stoneblock 2" shows the description with the title wrapped. Windows and macOS await real-machine confirmation.

## 0.0.39

The CurseForge key is hidden by default.

### Settings

- The "curseforge key" field in Settings shows dots instead of the key, with a "show" button next to it to reveal it (and "hide" to cover it again). Before, the key sat in the page in plain text for anyone looking at your screen.
- Checked on Linux: the field shows dots by default and the key after pressing show. Windows and macOS await real-machine confirmation.

## 0.0.38

The settings file is now private to your user.

### Security

- settings.toml can hold your CurseForge key. On Linux and macOS it is now saved readable by your user only (mode 600) instead of the default, which let other users on the same machine read it. The mode is applied the next time settings are saved, so change any setting once to fix an existing file.
- Windows has no change here: the file stays in your user profile folder, which is already private to your account by default. That is untested on a real machine.
- Checked on Linux: a unit test confirms the mode. With this build, `backup-settings` on a file holding a fake key gave a zip with no key, and `restore-settings` kept the key and left the file at mode 600. macOS and Windows await real-machine confirmation.

## 0.0.37

Settings backups no longer carry the CurseForge key, and FTB installs show progress.

### Security fix

- Settings backups made on 0.0.35 and 0.0.36 contain your CurseForge API key in plain text, because the backup copied settings.toml as it was. From this version a settings backup leaves the key out, and restoring a backup keeps the key already on your machine. If you made a settings zip on 0.0.35 or 0.0.36 and set a CurseForge key, keep that zip private and do not share it. Consider replacing the key on CurseForge's side if the zip went anywhere.
- Checked: a test with a fake key confirms the backup has no key and a restore keeps the local one.

### Modpacks

- Installing an FTB pack from the modpack browser showed "installing 1 pack(s)..." until it finished, which for a big pack is minutes of nothing. It now shows "files N/M" like the Modrinth packs do. `kokomc import ftb:ID` prints the same lines.
- Checked on Linux: the GUI download of Stoneblock 2 showed "ftb:4: files 1/1421" while installing, and a CLI import printed 1421 progress lines and created the instance. Windows and macOS await real-machine confirmation.

## 0.0.36

FTB packs in the modpack browser.

### Modpacks

- Searching in the modpack browser (new instance > modpack) now also lists FTB packs, marked "(FTB)", next to the Modrinth ones. Ticking one and pressing download selected makes it a new instance, the same way `kokomc import ftb:ID` does.
- Checked: the search lists FTB packs in the GUI on Linux, and `kokomc import ftb:4` created a 1.12.2 Forge instance from the CLI. Not checked: pressing download on an FTB row in the GUI end to end, launching an installed pack, Windows and macOS on real machines.

## 0.0.35

A place for the CurseForge key.

### Modpacks

- Settings has a "curseforge key" field. CurseForge pack zips (import zip) need your own API key, and the error told you to add it in settings, where there was no field. It is saved to the settings file and the import reads it. The error also named the wrong environment variable (KOKO_CURSEFORGE_KEY); it is KOKOMC_CURSEFORGE_KEY.
- Checked: a hand-made CurseForge zip with no mods, only config overrides, imported as a Fabric 1.20.1 instance with the key from the new field. Not checked: a real CurseForge pack that downloads mods with a real key.

## 0.0.34

New instance can start from a modpack.

### Modpacks

- The new-instance sheet has a "modpack" tab. It opens the modpack browser (Modrinth search, no API key) and installs the picked pack as a new instance. The browser tab already existed but was only reachable from inside an instance page. "import zip" in the same browser takes a .mrpack or a CurseForge pack zip file.
- Installing shows progress: "files 12/51" while the pack downloads, and "pack 2/3" when several are picked.
- The new-instance sheet is wider so the extra tab fits.
- Checked: a real Modrinth search and install of one pack on Linux. Not checked: CurseForge zips (some mods in them need an API key), starting the game from an installed pack, Windows and macOS on real hardware.

## 0.0.33

Escape closes the update and crash dialogs.

### Keyboard

- Escape already closed the new-instance sheet, the palette, the content browser and instance details. It did nothing on the update dialog and the crash sheet. It now closes both (the update dialog stays open while an install is running). Checked on the update dialog by pressing Escape in the GUI; the crash sheet uses the same flag but I did not press Escape on it.

### Checked, no change

- The update dialog was rendered against a local fake release feed and is sized to its content.

## 0.0.32

The java page has something on it now.

### Java

- The java page used to be a title and one line, then empty space. It now has an install row: pick temurin or zulu, type a major version like 21, press install. It runs the same download as `kokomc java-runtime install` (archive checked against the vendor SHA-256) and the list updates when it finishes. The old hint pointed at a command that does not exist. Not tested against a live download from the GUI by me.

## 0.0.31

The Visual C++ runtime dependency was removed from the Windows exe (checked in CI), and the K is centred. Windows startup awaits real-machine confirmation.

### Windows

- kokomc.exe now carries the C runtime inside itself (static CRT). A user's real Windows machine showed "VCRUNTIME140.dll was not found" because the exe needed the Visual C++ Redistributable. CI now scans the built exe and fails the build if it names vcruntime, msvcp, msvc, concrt, vcomp, ucrtbase or an api-ms-win-crt DLL. Untested on real hardware by me: the guard output is in CI, the user's machine is the real check.

### Icon

- The K in the app icon sat 19px too far right at 256px. It is now centred: equal left and right margins (57px at 256, within 1px in the 16, 32, 48 and 64 frames of icon.ico), top and bottom already equal. CI checks this for every frame.

### Interface (was 0.0.30, folded in; 0.0.30 was never tagged)

- The get mods / shaders / resource packs / modpacks sheet grows with its results. A search with one hit used to leave a 480px sheet that was mostly empty; now it is about 300px and grows to the old size by 6 results.
- The update dialog is sized to its text and buttons instead of a fixed 150px box. (Not captured on camera: it only opens when a newer release exists.)

## 0.0.29

Less dead space in the crash sheet.

### Interface

- The "the game stopped" sheet is sized to its message. It used to be a fixed 230px box with a gap under the title and a bigger gap under the text; a one-line error now gives a compact sheet, and a long message still fits (the sheet caps at 460px).
- Looked over the new-instance sheet and the mods page in the screenshot tour: no similar gap there.

## 0.0.28

Launch errors say what went wrong.

### Errors

- When the game cannot even start, the crash sheet now shows the real reason - for example "no Bedrock game files yet" with the import command - instead of sending you to an empty logs tab. The launcher's own error message used to be thrown away on the way to the window.
- A crash notification now reads "The Logs tab in kokomc has the details" instead of "Open kokomc, Logs, for details".

### Robustness

- Play is guarded while a game is running: a double click, or pressing play on a second card, no longer spawns a second copy. You get a "a game is already running; stop it first" toast instead.

### Honest notes

- All three were exercised in the window on this build: the crash sheet shows the Bedrock import hint after play on an instance with no game, one notification appears with the new wording, and a double click on play produced a single launch.
- The game itself still cannot be run on the test machine (no APK), so an actual game session stays untested.

## 0.0.27

Bedrock polish, and the screenshot tour catches up with the window.

### Bedrock

- The new instance sheet greys out the Minecraft version field when Bedrock is picked, instead of leaving an editable field that is silently ignored.

### Screenshot tour

- scripts/ci-shots.sh now seeds a Bedrock instance (two worlds, a resource pack, one game option) and walks every Bedrock tab: overview, worlds, packs, options, pads.
- The tour runs under a window manager (xfwm4) when one is available, so it can shoot the window chrome for real: an edge resize and a title-bar drag end the tour.
- Fixed stale coordinates: the min/max/close hover shots pointed where the buttons used to be.

### Honest notes

- The tour was run start to finish on this build and every new shot was eyeballed: Bedrock tabs show the seeded rows, the resize shot shows a narrower window, the drag shot shows the window moved.
- The greyed-out version field was clicked in the sheet: it stays put and takes no text.

## 0.0.26

Resize the window from its edges.

### Window

- The frameless window now resizes: grab the left, right or bottom edge, or either bottom corner, and drag. The OS runs the resize, so it is smooth and snaps like a native window.
- Fixed a cap that kept the window 760 pixels wide: on X11 it opened smaller than intended and could not grow past that width even by other means. It now opens at 980x640 and grows freely.

### Honest notes

- Edge and corner resizing were dragged in the window on Linux: the right edge stretched 980 to 1123 wide, and the bottom-right corner grew 980x640 to 1066x706.
- The top edge is the title bar, so it moves the window instead of resizing it.

## 0.0.25

A pads tab for Bedrock instances.

### Bedrock instance page

- New pads tab lists the controllers plugged in right now and says plainly whether the game can use each one: "works in game", "not readable by you", or "the game cannot see this pad", with the fix on the second line (joydev module, input group, Steam Input, xpadneo, swapped Nintendo buttons).
- A refresh button re-scans without leaving the page, for when you plug a pad in while the window is open.

### Honest notes

- The tab, the empty state and the refresh button were clicked in the window. This test machine has no controller, so a row with a real pad was not pixel-tested; the detection itself is unit-tested and shared with `kokomc bedrock-controllers`.
- The Bedrock game runtime is still untested on a real machine.

## 0.0.24

Keyboard pass over the window chrome.

### Keyboard

- The nav rail on the left now takes focus: Tab reaches it, the focused item gets an accent border, and Space or Enter switches to it.
- Detail tabs forward keys they don't use, so Ctrl+1..9 and the other window shortcuts keep working after you click into a tab. Before this they went dead once a tab had focus.

### Honest notes

- Focus border after two Tabs and Ctrl+1 switching back to the instances page from a focused worlds tab were both verified in the window.
- Every other shortcut rides the same key-forwarding path; not each one was re-pressed by hand.
- The Bedrock game runtime is still untested on a real machine.

## 0.0.23

Bedrock options move into the window.

### Bedrock instance page

- New options tab edits the options.txt keys kokomc writes before each start. Set a key and value (on/off work for yes-no options), or unset a key so the game uses its own value.
- Values are checked against the options kokomc knows; a bad key or value says why instead of saving nonsense. The full list with ranges is `kokomc bedrock-options --known`.

### Honest notes

- Set, unset and the bad-key error were clicked in the window; the instance config on disk was checked each time.
- The Bedrock game runtime itself is still untested on a real machine.
