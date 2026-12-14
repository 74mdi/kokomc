#!/bin/bash
# Delete-rule audit: a tracked file stays only if the build, a test, the app, a release or a user needs it.
# Source and manifest paths are needed by definition. Every other file must be named by some other
# tracked text file (README, docs, CI, scripts), otherwise it is unreferenced and this script fails.
cd "$(dirname "$0")/.." || exit 2
bad=0
while IFS= read -r f; do
  case "$f" in
    Cargo.toml|Cargo.lock|LICENSE|.gitignore|*/Cargo.toml|*/build.rs|*/src/*|kokomc*/ui/*|.github/workflows/*|README.md|CHANGELOG.md) continue ;;
    # Screenshot baselines are read by name by scripts/compare-shots.py, so nothing in the
    # tree needs to mention them: they are needed by CI by definition.
    qa/shots-baseline/*) continue ;;
  esac
  b=$(basename "$f")
  if ! git grep -qI -F -- "$b" -- . ":(exclude)$f" ":(exclude)qa/results/*"; then
    echo "UNREFERENCED: $f"; bad=1
  fi
done < <(git ls-files)
[ $bad -eq 0 ] && echo "audit-files: every tracked file is referenced"
exit $bad
