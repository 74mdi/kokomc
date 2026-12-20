# Imports and the activity page

How a pack install or a mod import is tracked, shown and cancelled. Written before the code
that does it, because the defect this replaces was two imports sharing one activity row, and
that is a data-model problem: the page could not show two because the app only remembered one.

## What went wrong before 0.1.42

One install was remembered at a time, in one slot. Starting a second import overwrote nothing
and was not refused: it created its own instance folder, printed its own lines, and then
found the slot held by the first. The activity page drew the single slot, so two live imports
showed as one row, and the import that was not in the slot could not be cancelled from
anywhere. The person saw one row and two folders.

## The shape

**Every import is an entry.** An import is recorded the moment it is asked for, with its own
id from a counter, and keeps that entry until it finishes, is cancelled, or fails. The page
draws one row per entry, in the order the imports were started. There is no "current" import.

An entry carries:

- `id`: what the row's cancel names, so a press acts on that import and no other.
- `name`: the pack or file the person started, as they saw it in the sheet.
- `state`: `queued`, `installing`, or `cancelling`.
- `detail`: the last line the importer printed, or the waiting sentence while queued.
- `pid`: set when its process starts, absent before.
- `owned`: the instance id the importer printed for **this** import. Cleanup uses this and
  only this, as it did before.
- `started`: when its process started, which the stopped note quotes.

**One importer at a time; the rest queue.** Two importers writing the same data directory is
not something this app can promise is safe, and the one time it happened the second folder was
created and no bytes ever landed in it. So the app runs one importer process at a time and
keeps the rest in a queue. This is a decision about the filesystem, not about the page: the
queue exists because concurrent writers are unsafe, and the page shows the queue because it
exists.

**A queued row says what it is waiting for.** State `queued`, detail "waiting for <the pack
ahead of it> to finish". It has one control, cancel, and cancelling it removes the entry
without ever starting a process, so it owns nothing and removes nothing.

**Cancel is per row.** Pressing cancel on a row takes that row's id. A running import goes to
`cancelling` first, so a second press on the same row cannot send a second stop; when its child
is gone the entry leaves and the note names what happened, as it does today ("stopped 17 s, at
0/1; the half-built instance was removed"). Ownership is unchanged: only the instance that
import's own importer named may be removed, never one that existed before it started, and the
`.part` goes with it. A cancel is not a failure and does not say "failed".

**The queue advances by itself.** When a running import ends for any reason, the next queued
entry starts. If the queue is emptied by cancels, nothing starts.

**The page with several running.** The install rows sit under the launch rows in start order,
one line each, in the shape the single row already had: name, state word, detail, cancel. The
"nothing running" line appears only when there is nothing at all, which now means no launch
row, no import row and no queued launch.

## What this deliberately does not do

- No progress bars per import. The detail line carries the bytes ("0.3 of 2.1 MB ·
  mods/slow.jar"), which is what 0.1.41 shipped and what a person reads.
- No pausing a queued import or reordering the queue. Cancel and start again is the whole
  vocabulary; anything else is a scheduler UI the page has no room for.
- No per-import history after it ends. The note is said once, in the same place as today.

**A failed import keeps its row.** The row used to be removed on every exit, so a failure took
its own sentence with it and left an empty instance folder in the list. A failed import now
stays on the page with the reason the importer gave ("failed: <why>"), and it is dismissed by
pressing its own button or by starting another import into that instance. Cleanup on failure
follows the cancel rule exactly: only the folder the importer itself named (`owned`) may be
removed, and only when the import created it. An instance that existed before it started, or
the destination of an import into an existing instance, is never removed. Where ownership
cannot be proved the folder stays and the sentence says to check the instance list. A failed
mod download behaves the same way and says the `.part` is kept, because a retry resumes it.
