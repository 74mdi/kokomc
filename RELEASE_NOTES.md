## 0.0.23

Bedrock options move into the window.

### Bedrock instance page

- New options tab edits the options.txt keys kokomc writes before each start. Set a key and value (on/off work for yes-no options), or unset a key so the game uses its own value.
- Values are checked against the options kokomc knows; a bad key or value says why instead of saving nonsense. The full list with ranges is `kokomc bedrock-options --known`.

### Honest notes

- Set, unset and the bad-key error were clicked in the window; the instance config on disk was checked each time.
- The Bedrock game runtime itself is still untested on a real machine.
