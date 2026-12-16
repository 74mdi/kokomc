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
  # A debug build left by a manual cargo test is space this check already owns, so reclaim it
  # before calling the disk short. The verdict stays for a machine where nothing is reclaimable,
  # which is the case that was being reported as failing tests.
  if [ -n "${free_kb:-}" ] && [ "$free_kb" -lt "$need_kb" ] && [ -d target/debug ]; then
    rm -rf target/debug
    echo "== reclaimed a leftover target/debug before starting ($((free_kb / 1024)) MB free)"
    free_kb=$(df -Pk "$where" 2>/dev/null | awk 'NR==2 {print $4}')
  fi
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
# A debug test build is about 3 GB and this check refuses to start below 3 GB free, so leaving it
# behind after a red run is what made the next run unable to start at all: a failing test cost two
# runs instead of one. The verdict is already recorded by the time this runs, so the artifacts go
# on the way out whatever the outcome. The next run rebuilds them in about two minutes.
cleanup() {
  if [ -d target/debug ]; then
    rm -rf target/debug
    echo "== reclaimed target/debug on exit ($(( $(df -Pk . | awk 'NR==2 {print $4}') / 1024 )) MB free now)"
  fi
}
trap cleanup EXIT
echo "== all gates green on this tree"
