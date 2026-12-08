## 0.0.21

Bedrock instances get a real home in the window: worlds, packs and the game build are managed where the instance lives.

### Bedrock instance page

- Worlds tab lists the instance's Bedrock worlds with size, and can back up, duplicate or delete each one. Delete asks twice.
- New packs tab lists installed packs (name, version, kind), installs a .mcpack, .mcaddon or .zip from disk, and a check button reports duplicates, missing dependencies and worlds using packs that are not installed.
- The overview shows edition, packs, worlds and play time, and a game build row picks which imported build the instance runs ("newest" or a named build). Saved to the instance at once.
- Java-only controls (memory, java path, mod pins, options sync, mods and screenshots tabs) are hidden for Bedrock instances.
- The info line under the instance name reads "Bedrock Edition" instead of a Minecraft Java version.

### Honest notes

- World duplicate and the game build pick were clicked and verified in the window (files on disk checked). Backup and delete buttons use the same tested core calls as the CLI; the buttons themselves were not clicked in the window.
- Pack install from the window was not clicked; the list, and the core install and check calls, are unit-tested.
- The Bedrock runtime itself (launching the game) is still untested on a real machine.
