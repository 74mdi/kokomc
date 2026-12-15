#!/usr/bin/env bash
# The gates CI runs, run by hand on the tree that is about to be pushed.
#
# Twice in one day a gate passed on a copy of the tree and failed on the tree that was
# pushed: cargo fmt was run on a build machine, the commit was made from a copy that was
# never formatted, and CI caught it. Two tags, 0.0.96 and 0.0.99, have no release behind
# them for that reason. So the rule is mechanical: run this on the exact tree, then push
# that same tree. Nothing is formatted afterwards, anywhere.
#
# Usage: scripts/pre-push-check.sh [tree]        (default: the current directory)
set -eu
cd "${1:-.}"
echo "== tree: $(pwd) at $(git rev-parse --short HEAD 2>/dev/null || echo 'not a git tree')"
# A full disk fails the tests in ways that look like code failures: on 2026-12-15 five unrelated
# tests failed with "No space left on device" and the same tree passed once space was freed. Say
# so as its own verdict, with its own exit code, so a red gate can never be the machine again.
need_kb=$((3 * 1024 * 1024))
for where in . "${TMPDIR:-/tmp}"; do
  free_kb=$(df -Pk "$where" 2>/dev/null | awk 'NR==2 {print $4}')
  if [ -n "${free_kb:-}" ] && [ "$free_kb" -lt "$need_kb" ]; then
    echo "insufficient disk: $where has $((free_kb / 1024)) MB free, the build needs about $((need_kb / 1024)) MB"
    exit 2
  fi
done
echo "== cargo metadata --locked (a stale lock fails here, not in the release)"
cargo metadata --locked --format-version 1 > /dev/null
echo "== cargo fmt --check"
cargo fmt --all -- --check
echo "== cargo clippy -D warnings"
cargo clippy --workspace --all-targets -- -D warnings
echo "== cargo test"
cargo test --workspace
# A debug test build is about 4 GB. On this build machine /data is 20 GB and the tree already
# takes 6, so leaving it parked means the next run starts with "insufficient disk". Reclaim it
# when the room is short; the next run rebuilds in about two minutes.
free_kb=$(df -Pk . | awk 'NR==2 {print $4}')
if [ -n "${free_kb:-}" ] && [ "$free_kb" -lt $((6 * 1024 * 1024)) ] && [ -d target/debug ]; then
  rm -rf target/debug
  echo "== reclaimed target/debug (free space was $((free_kb / 1024)) MB)"
fi
echo "== all gates green on this tree"
