#!/usr/bin/env bash
# Every test the test binaries will run, per module, as the binaries themselves report it.
#
# Grepping the source for #[test] or #[tokio::test] reports what the pattern can see: it missed
# every #[tokio::test] in the tree once and turned two well-tested modules into "no tests at all".
# `cargo test -- --list` asks the binaries, so no spelling of the attribute can hide a test.
#
# Usage: scripts/test-census.sh [tree]     (default: the current directory)
set -eu
cd "${1:-.}"
out=$(mktemp)
# A test line is "<path>::<name>: test"; bench lines end in ": bench".
# --workspace with --list aborts on a target that needs a display, so ask each target that has
# tests directly. A line reads "<module>::tests::<name>: test".
{
  cargo test -p kokomc-core --lib --release -- --list 2>/dev/null || true
  cargo test -p kokomc --bins --release -- --list 2>/dev/null || true
  cargo test -p kokomc-core --tests --release -- --list 2>/dev/null || true
  cargo test -p kokomc --tests --release -- --list 2>/dev/null || true
} | grep -E ': test$' > "$out"
echo "tests: $(wc -l < "$out")"
echo
echo "per module (a module is the last path segment before the test name):"
# "kokomc_core::mods::tests::a_test" and "launch::process::tests::x" both end in "::tests::name",
# so drop the trailing "::tests::<name>" first, then keep the last segment.
sed -E 's/: test$//' "$out" | sed -E 's/::tests::[^:]+$//' | awk -F'::' '{print $NF}' | sort | uniq -c | sort -rn
rm -f "$out"
