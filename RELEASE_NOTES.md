## 0.0.20

Bedrock polish, plus a fix for a bug the new-instance sheet has had since 0.0.15.

### Bedrock page

- Every game build row now has a remove button. The first press only asks ("press remove again to delete"), the second press deletes that build.
- New "check for update" and "update now" buttons run the mcpelauncher backend update and show the result on the page.
- When the backend is not set up yet, both the page and `kokomc bedrock-update --check` now say it is downloaded the first time you launch a Bedrock instance. Before, the CLI wrongly claimed "installed, up to date".

### New instance

- A new "bedrock" tab in the new-instance sheet creates a Bedrock instance offline. The version field says "not used for Bedrock".
- Fix: since 0.0.15, the "liteloader" tab silently created a vanilla instance. It now creates a LiteLoader instance, as the tab says.
- A Bedrock instance row now reads "Bedrock" instead of "Vanilla" on the instances page.

### Fixes

- Backup rows under 1 KB showed "0 KB". They now show bytes ("940 B").
- The backups list in Settings never showed what kind each row was, so an instance zip read like a wrong entry. Rows now say "instance" or "settings".

### Honest notes

- Instance row, remove button, update buttons and the bedrock tab were seen working on Linux; screenshots are with the release.
- The Bedrock runtime itself (launching the game) and the backend update against real mcpelauncher builds are untested on a real machine.
