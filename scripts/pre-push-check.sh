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
# A tag whose Cargo.toml still carries the last release's version builds files named after the last
# release, and the release job refuses them: 0.1.13 was tagged that way and has no release behind it.
# Say it here, in one line, before any compiling.
if [ -z "${GITHUB_ACTIONS:-}" ] && [ -f Cargo.toml ]; then
  ver=$(sed -n 's/^version = "\(.*\)"/\1/p' Cargo.toml | head -1)
  newest=$(git tag --list '[0-9]*' --sort=-v:refname 2>/dev/null | head -1)
  if [ -n "${ver:-}" ] && [ -n "${newest:-}" ] && [ "$ver" = "${newest#v}" ]; then
    # A note, not a refusal: most gate runs are on a tree that is not about to be tagged, and this
    # stopped one of those the first time it was tried. The tag is cut only after the bump, which is
    # the moment this line is here to make impossible to forget.
    echo "== note: the version in Cargo.toml is still $ver, the newest tag: bump it before you cut a tag"
  fi
fi
# A full disk fails the tests in ways that look like code failures: on 2026-12-15 five unrelated
# tests failed with "No space left on device" and the same tree passed once space was freed. Say
# so as its own verdict, with its own exit code, so a red gate can never be the machine again.
# What "enough" has meant on the shared build host: a debug build of this tree needs about 3.6 GB
# free to finish, not just to start. On 2026-12-31 this check refused six times at 3019, 2963, 2999,
# 2747, 2526 and 2228 MB free, and the recovery always cost more than the preflight would have:
# `cargo clean -p kokomc -p kokomc-core` frees 0.8 to 3.8 GB depending on what is cached, a full
# `cargo clean` frees about 2.6 GB, and the rebuild after it takes about two minutes. Clear before
# the build rather than after the refusal.
need_kb=$(( ${KOKOMC_DISK_NEED_MB:-3072} * 1024 ))
# A build grows the target directory by several gigabytes as it runs, so the check looks for room
# to finish, not room to start. Under this much, the things this check owns are cleared first.
want_kb=$(( ${KOKOMC_DISK_WANT_MB:-4096} * 1024 ))
# Throwaway data dirs from window work: an instance's assets are about 800 MB each and they fill
# this machine as fast as a build does. The list is named rather than guessed, and
# KOKOMC_SCRATCH_DIRS replaces it on a machine laid out differently. An empty value clears none.
scratch=${KOKOMC_SCRATCH_DIRS-/data/tmp/w*}
# A data dir that took ten minutes to prepare is not throwaway, and this check cannot tell one from
# the other by its name. KOKOMC_KEEP_DIRS names the paths or globs it must never clear, and the
# clearing stops as soon as there is room, so a kept dir is not the only thing that survives.
keep=${KOKOMC_KEEP_DIRS-}
kept() {
  for pat in $keep; do
    # shellcheck disable=SC2254
    case "$1" in $pat) return 0 ;; esac
  done
  return 1
}
reclaim() {
  for d in $scratch; do
    [ -d "$d" ] || continue
    if kept "$d"; then
      echo "== kept the data dir $d (KOKOMC_KEEP_DIRS)"
      continue
    fi
    rm -rf "$d" 2>/dev/null || true
    echo "== cleared the throwaway data dir $d"
    free_now=$(df -Pk "${TMPDIR:-/tmp}" 2>/dev/null | awk 'NR==2 {print $4}')
    if [ -n "${free_now:-}" ] && [ "$free_now" -ge "$want_kb" ]; then
      echo "== enough room now, the other throwaway data dirs stay"
      return
    fi
  done
}
# Test binaries from earlier gate runs are the fastest growing thing in the build dir: one per run,
# 125 to 215 MB each, and dead weight the moment a newer one is linked. The newest two stay, because a
# comparison run wants the one before it, and nothing a process is running or mapping is touched.
busy_file() {
  _busy=$1
  for _p in /proc/[0-9]*/exe; do
    if [ "$(readlink -f "$_p" 2>/dev/null)" = "$_busy" ]; then return 0; fi
  done
  for _p in /proc/[0-9]*/maps; do
    if grep -qF -- "$_busy" "$_p" 2>/dev/null; then return 0; fi
  done
  return 1
}

reclaim_test_binaries() {
  _deps="$build_dir/debug/deps"
  if [ ! -d "$_deps" ]; then return 0; fi
  _rank=0
  for _bin in $(ls -1t "$_deps"/kokomc-* 2>/dev/null | grep -v '\.'); do
    _rank=$((_rank + 1))
    _mb=$(du -h "$_bin" 2>/dev/null | cut -f1)
    if [ "$_rank" -le 2 ]; then
      echo "== kept the test binary $_bin ($_mb, one of the newest two)"
      continue
    fi
    if busy_file "$_bin"; then
      echo "== kept the test binary $_bin ($_mb, a process is using it)"
      continue
    fi
    rm -f "$_bin" && echo "== cleared the superseded test binary $_bin ($_mb)"
  done
}

# Where the build actually writes. The reserve used to be measured against the source tree, which
# was right while target/ sat inside it: since the output moved to CARGO_TARGET_DIR the tree grows
# by a few megabytes and the volume the build fills is somewhere else. A reserve that measures the
# wrong directory can only fail one way - it refuses a build that would have been fine.
# Starting a build on a volume that is nearly full is worse than not starting: on 2027-01-01 another
# project on this host began a build with very little free space, died writing an archive at 139 MB
# free, and left a half-written file behind; its gate then reported a test failure because no suites
# ran. So the room is measured before the build as well as before the link: clear what this check
# owns, look once more, and stop with a sentence rather than start something that will die.
build_dir=${CARGO_TARGET_DIR:-.}
# Clear the dead weight before measuring it: this check refused at 3071 MB against a 3072 MB need
# while five superseded test binaries sat in the build dir, and clearing them by hand is not a fix
# for the next run.
reclaim_test_binaries
# What this check still has to spend depends on whether the binary is already built. A cold run
# builds it; a run that sits behind a build (the release loop's wrapper builds first) only has to
# check it and link the tests. Measured on 2027-01-01 on the shared host, sampling free space every
# 2 s: a cold `cargo build -p kokomc` peaked at 2968 MB, `cargo clippy --workspace --all-targets`
# on the warm target spent 344 MB, `cargo test --workspace` spent 564 MB. So the floor is the
# phase's own measurement, not the whole gate's: 3072 MB (KOKOMC_DISK_NEED_MB) when the binary is
# still to be built, 1024 MB (KOKOMC_DISK_CHECKS_MB) when it is already there. The old rule asked
# for the whole gate's 3072 MB after the build had already spent its 2968, so it refused runs that
# had 2363 MB free for a phase that needed 908.
if [ -x "$build_dir/debug/kokomc" ]; then
  phase="the checks and the test link, the binary is already built"
  phase_kb=$(( ${KOKOMC_DISK_CHECKS_MB:-1024} * 1024 ))
else
  phase="the build"
  phase_kb=$need_kb
fi
for where in "$build_dir" "${TMPDIR:-/tmp}"; do
  free_kb=$(df -Pk "$where" 2>/dev/null | awk 'NR==2 {print $4}')
  [ -n "${free_kb:-}" ] || continue
  if [ "$free_kb" -lt "$want_kb" ]; then
    echo "== disk: $where has $((free_kb / 1024)) MB free, below the $((want_kb / 1024)) MB this check clears room below; reclaiming what it owns"
    # A debug build left by a manual cargo test is space this check already owns, and the frame
    # data dirs are space the same work left behind. Both go before the disk is called short.
    if [ -d target/debug ]; then
      rm -rf target/debug
      echo "== reclaimed a leftover target/debug"
    fi
    reclaim
    free_kb=$(df -Pk "$where" 2>/dev/null | awk 'NR==2 {print $4}')
    [ -n "${free_kb:-}" ] || continue
  fi
  if [ "$free_kb" -lt "$phase_kb" ]; then
    echo "insufficient disk: $where has $((free_kb / 1024)) MB free; $phase needs about $((phase_kb / 1024)) MB"
    exit 2
  fi
done
echo "== cargo metadata --locked (a stale lock fails here, not in the release)"
cargo metadata --locked --format-version 1 > /dev/null
echo "== cargo fmt --check"
cargo fmt --all -- --check
echo "== cargo clippy -D warnings"
cargo clippy --workspace --all-targets -- -D warnings
# Linking the test binaries is where a build that grew past the disk fails, and it fails as a
# linker crash rather than as a sentence. Check the room again right before it, against what the
# link costs rather than against the whole gate: measured on 2027-01-01, `cargo test --workspace`
# spent 564 MB on a warm target, so the floor here is 1024 MB (KOKOMC_DISK_TEST_MB). The old 2048
# was chosen, never measured, and it refused a run with 1456 MB free for a 564 MB phase.
test_kb=$(( ${KOKOMC_DISK_TEST_MB:-1024} * 1024 ))
for where in "$build_dir" "${TMPDIR:-/tmp}"; do
  free_kb=$(df -Pk "$where" 2>/dev/null | awk 'NR==2 {print $4}')
  [ -n "${free_kb:-}" ] || continue
  if [ "$free_kb" -lt "$test_kb" ]; then
    echo "insufficient disk: $where has $((free_kb / 1024)) MB free; the test link needs about $((test_kb / 1024)) MB"
    exit 2
  fi
done
echo "== macOS verdict (fixtures, no runner)"
scripts/macos-verdict-test.sh
echo "== every file a workflow names is in the tree, and its job checks the tree out"
python3 scripts/check-workflow-refs.py
# CI runs these two and this check did not, which is how 0.1.175's release died: the tree carried a
# new decisions.md that no other tracked file named, the audit job failed on it, and the release
# never built. A gate that runs fewer checks than CI is a gate that moves the failure to the tag.
echo "== every tracked file is referenced (the audit that stopped 0.1.175's release)"
scripts/audit-files.sh
echo "== the release-page audit catches each way a page can lie about itself"
scripts/check-release-page-test.sh
echo "== the release page macOS sentence follows the asset list"
scripts/release-macos-line-test.sh
echo "== cargo test"
cargo test --workspace
# The help a person reads, from the binary the tree just built: every subcommand's description and
# every argument's help in one output, scanned in either case for a profile called offline. The unit
# test reads the command tree; this reads what the binary prints, which is what a person sees.
echo "== the words the help tree prints"
cargo build -p kokomc --quiet
scripts/help-words.sh "${CARGO_TARGET_DIR:-target}/debug/kokomc"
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
