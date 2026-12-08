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
