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
