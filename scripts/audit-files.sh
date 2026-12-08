#!/bin/bash
# Delete-rule audit: a tracked file stays only if the build, a test, the app, a release or a user needs it.
# Source and manifest paths are needed by definition. Every other file must be named by some other
# tracked text file (README, docs, CI, scripts), otherwise it is unreferenced and this script fails.
cd "$(dirname "$0")/.." || exit 2
bad=0
while IFS= read -r f; do
  case "$f" in
    Cargo.toml|Cargo.lock|LICENSE|.gitignore|*/Cargo.toml|*/build.rs|*/src/*|kokomc*/ui/*|.github/workflows/*|README.md|CHANGELOG.md) continue ;;
    # vendored third-party skills (MIT), unmodified, not part of the build: see .agents/skills/superpowers/README-VENDORED.md
    .agents/skills/superpowers/*) continue ;;
  esac
  b=$(basename "$f")
  if ! git grep -qI -F -- "$b" -- . ":(exclude)$f" ":(exclude)qa/results/*"; then
    echo "UNREFERENCED: $f"; bad=1
  fi
done < <(git ls-files)
[ $bad -eq 0 ] && echo "audit-files: every tracked file is referenced"
exit $bad
