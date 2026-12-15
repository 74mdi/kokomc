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
echo "== cargo metadata --locked (a stale lock fails here, not in the release)"
cargo metadata --locked --format-version 1 > /dev/null
echo "== cargo fmt --check"
cargo fmt --all -- --check
echo "== cargo clippy -D warnings"
cargo clippy --workspace --all-targets -- -D warnings
echo "== cargo test"
cargo test --workspace
echo "== all gates green on this tree"
