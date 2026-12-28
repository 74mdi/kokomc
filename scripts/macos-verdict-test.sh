#!/usr/bin/env bash
# The macOS verdict, proved without a macOS runner.
#
# The decision is a function of a few words plus the release's own asset list, and waiting for GitHub
# to hand us one of them is a lottery: 0.1.102's tag run got a runner so the branch the fix exists for
# was never exercised, 0.1.103's run-summary could not find its script because the job never checked
# the code out, and 0.1.104's retry job succeeded by DISPATCHING samples without one building
# anything - so a verdict read from job words alone would have claimed a pair that was not there.
# Each case below is a fixture and takes a second. What a fixture suite cannot prove is that the job
# calling this file can see it - that is what scripts/check-workflow-refs.py is for.
set -uo pipefail

here=$(cd "$(dirname "$0")" && pwd)
script="$here/macos-verdict.sh"
fail=0

check() {
  local name=$1 want_code=$2 want=$3 code=$4 out=$5
  if [ "$code" -ne "$want_code" ]; then
    echo "FAIL $name: exit $code, wanted $want_code:" >&2; printf '%s\n' "$out" >&2; fail=1; return
  fi
  if ! printf '%s' "$out" | grep -qF "$want"; then
    echo "FAIL $name: wanted '$want' in:" >&2; printf '%s\n' "$out" >&2; fail=1; return
  fi
  echo "ok   $name"
}

# case_needs <name> <want-exit> <want-text> <assets> <needs-json>
case_needs() {
  local name=$1 want_code=$2 want=$3 assets=$4 json=$5 out code
  out=$(printf '%s' "$json" | bash "$script" --needs --assets "$assets" 2>&1); code=$?
  check "$name" "$want_code" "$want" "$code" "$out"
}
# case_jobs <name> <want-exit> <want-text> <job-list>
case_jobs() {
  local name=$1 want_code=$2 want=$3 list=$4 out code
  out=$(bash "$script" --jobs "$list" 2>&1); code=$?
  check "$name" "$want_code" "$want" "$code" "$out"
}

if [ ! -f "$script" ]; then echo "FAIL the verdict script is missing next to its test" >&2; exit 1; fi

PAIR="kokomc-linux-x86_64,kokomc-0.1.104-macos-arm64.tar.gz"
NOPAIR="kokomc-linux-x86_64,SHA256SUMS.txt"

# --- the run summary, from a needs object and the release's asset list
case_needs "pair on the page, first attempt built it" 0 "the macOS pair is on the release page" "$PAIR" \
  '{"build-macos":{"result":"success"}}'
case_needs "pair on the page, a later sample failed: still green" 0 "the macOS pair is on the release page" "$PAIR" \
  '{"build-macos":{"result":"success"},"macos-retry":{"result":"failure"}}'
case_needs "first attempt failed, a retry sample built the pair: green" 0 "the macOS pair is on the release page" "$PAIR" \
  '{"build-macos":{"result":"failure"},"macos-retry":{"result":"success"}}'
case_needs "macOS build ran and failed, no pair: red" 1 "a defect on macOS, not a missing runner" "$NOPAIR" \
  '{"build-macos":{"result":"failure"}}'
case_needs "cancelled, no retry job, no pair: green, absent named" 0 "the macOS asset is absent, nothing failed to build" "$NOPAIR" \
  '{"build-macos":{"result":"cancelled"}}'
# 0.1.104's real shape: the retry job succeeded because it dispatched samples, and not one of them
# built anything. Job words alone would have called this a pair on the page.
case_needs "retry dispatched but built nothing (0.1.104's run): absent, not built" 0 "the macOS asset is absent, nothing failed to build" "$NOPAIR" \
  '{"build-macos":{"result":"cancelled"},"macos-retry":{"result":"success"}}'
# The real state of run 52359062384 on 2026-12-28: the capacity-cancelled job said "abandoned", and
# the first retry sample did get a runner and built the pair.
case_needs "abandoned plus a pair on the page (run 52359062384): green" 0 "the macOS pair is on the release page" "$PAIR" \
  '{"build-macos":{"result":"abandoned"},"macos-retry":{"result":"success"}}'
case_needs "abandoned and every sample missed: green, absent named" 0 "the macOS asset is absent, nothing failed to build" "$NOPAIR" \
  '{"build-macos":{"result":"abandoned"},"macos-retry":{"result":"abandoned"}}'
case_needs "first attempt cancelled, a sample ran and failed: red" 1 "a defect on macOS, not a missing runner" "$NOPAIR" \
  '{"build-macos":{"result":"cancelled"},"macos-retry":{"result":"failure"}}'
case_needs "build-macos skipped, no pair: green, absent named" 0 "the macOS asset is absent, nothing failed to build" "$NOPAIR" \
  '{"build-macos":{"result":"skipped"}}'
case_needs "a word nobody has taught it: red, not silently green" 1 "is a word this script does not know" "$NOPAIR" \
  '{"build-macos":{"result":"startup_failure"}}'

# A caller that forgets the asset list gets a red with a sentence that says why, not a guess.
out=$(printf '%s' '{"build-macos":{"result":"cancelled"}}' | bash "$script" --needs 2>&1); code=$?
check "no asset list passed: red, and says so" 1 "the release asset list was not passed" "$code" "$out"

# --- the retry job, from the job conclusions of the last macos run
case_jobs "retry: a capacity miss is the case the retries exist for" 0 "no attempt got a runner" "cancelled"
case_jobs "retry: abandoned counts as a capacity miss too" 0 "no attempt got a runner" "abandoned"
case_jobs "retry: an attempt ran and failed stops the retries" 1 "the retries are not spent on it" "failure"
case_jobs "retry: success plus a later failure keeps asking, the pair exists" 0 "nothing to ask for" "success,failure"
case_jobs "retry: nothing on record yet is capacity, not a defect" 0 "no attempt got a runner" ""
case_jobs "retry: skipped jobs are not attempts" 0 "no attempt got a runner" "skipped,skipped"

if [ "$fail" -ne 0 ]; then echo "macos-verdict: FAILED" >&2; exit 1; fi
echo "macos-verdict: all cases ok"
