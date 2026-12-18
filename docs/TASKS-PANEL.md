# The tasks panel: what it is, and why this shape

A decision record. The owner's brief asks for "a tasks panel that pauses, cancels and retries each task on
its own". This says what that becomes in this launcher, why, and what it is not.

## The problem it solves

The launcher does one thing at a time and says so: a second play press answers "a game is already running;
stop it first", and a download runs inside the launch that started it. The owner asked for a panel where
each task can be paused, cancelled and retried on its own, which only means something if there is more
than one task to look at. So the panel and the queue are the same piece of work: without a queue there is
one row and nothing to choose between.

## The decision

**Tasks queue, and the activity page is the panel.** Every task the launcher starts - a launch, the asset
and runtime download a launch needs, a pack import, a Java runtime install - becomes a row with an id and a
state, and the rows are the panel. A request that cannot start yet joins the queue instead of being refused.

Three states, and nothing else:

- `running` - one at a time, because a game and a download compete for the same disk and the same network
  and a person watching two progress bars cannot tell which one is slow.
- `queued` - waiting for the slot. A queued row can be cancelled; it cannot be paused, because nothing has
  started.
- `done`, `failed` or `cancelled` - finished. A failed row carries the reason it gave (0.1.20) and offers
  retry; a cancelled row can be started again from where it is.

The slot is held by the game, not by the queue: a download may run while a game is open, because that is
the case a person actually hits - a pack import while playing - and it costs nothing to allow. What stays
one-at-a-time is the game itself.

## Why this shape and not another

The owner's taste, applied:

- **Rows, not cards.** One line per task: what it is, which instance, its state, its progress, its
  controls. A card grid would show three tasks in the space of ten and add a border for each.
- **No empty space.** A row appears when a task exists and the panel is empty otherwise, saying so in one
  line rather than reserving a box.
- **Sharp buttons, same as everywhere.** The controls are the same `KButton`s the other pages use; a task
  row gets no control that exists nowhere else.
- **Animation where it earns its place.** The bar under a running row already moves; nothing else moves.
  A queued row that starts does not slide or fade - it changes state, and the bar appears.
- **Fewer clicks, more per row.** Cancel is one click on the row, not a menu. Retry is one click. Pause is
  one click. Nothing needs a dialog.
- **Calm.** No badges, no counts in the title, no colour except the accent already used for progress and
  the danger colour already used for a destructive press.

## What it is not

- Not a scheduler. There is no priority, no ordering by hand, no dependencies between tasks. The queue is
  first in, first out.
- Not a second window. The panel is the activity page, which already exists and already lists what runs.
- Not a promise that everything is parallel. One task runs at a time; the panel makes waiting visible and
  controllable, and says plainly how many are waiting.

## What ships when

- **Queue and panel, downloads first.** Launch requests and downloads go through a queue, rows carry
  cancel, pause and retry, and the activity page is the panel. This is the batch that answers the brief.
- **Later, if it earns it:** a pack import that keeps going while a game runs, and a per-row time left
  computed from the bytes already moved. Neither is needed for the panel to be honest.

## How it will be shown

Frames from the released binary at 980 and 760: a running row with its pause and stop, a queued row with
its cancel, and a failed row with its reason and retry. A frame of the empty panel saying it is empty.
