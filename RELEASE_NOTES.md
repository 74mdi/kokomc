## 0.0.22

Bedrock worlds and packs finish their GUI pass.

### Bedrock instance page

- Worlds tab: export a world as a .mcworld (saved to the exports folder next to your instances) and import a .mcworld from disk, next to the backup, duplicate and delete buttons from 0.0.21.
- Packs tab: pick a world at the top and turn a pack on or off for that world. The row shows the state; skin packs stay global, as the game does it.
- World rows keep the size in its own column so long names no longer swallow it.

### Honest notes

- Export, import and pack on/off were clicked in the window and the files on disk checked (world_resource_packs.json, the exported .mcworld, the imported world folder).
- Backup and delete buttons ride the same tested core calls as the CLI; the buttons themselves were not clicked in the window.
- The Bedrock game runtime is still untested on a real machine.
