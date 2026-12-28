#!/usr/bin/env bash
# The macOS verdict, proved without a macOS runner.
#
# The decision is a function of four words, and waiting for GitHub to hand us one of them is a
# lottery: 0.1.102's tag run got a runner so the branch the fix exists for was never exercised, and
# 0.1.103's run-summary could not even find this script because its job never checked the code out.
# Each case below is a fixture and takes a second. What a fixture suite cannot prove is that the job
# calling this file can see it - that is what scripts/check-workflow-refs.sh is for.
set -uo pipefail

here=$(cd "$(dirname "$0")" && pwd)
script="$here/macos-verdict.sh"
fail=0

# case_needs <name> <want-exit> <want-text> <needs-json>
case_needs() {
  local name=$1 want_code=$2 want=$3 json=$4 out code
  out=$(printf '%s' "$json" | bash "$script" --needs 2>&1)
  code=$?
  check "$name" "$want_code" "$want" "$code" "$out"
}

# case_jobs <name> <want-exit> <want-text> <job-list>
case_jobs() {
  local name=$1 want_code=$2 want=$3 list=$4 out code
  out=$(bash "$script" --jobs "$list" 2>&1)
  code=$?
  check "$name" "$want_code" "$want" "$code" "$out"
}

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

if [ ! -f "$script" ]; then echo "FAIL the verdict script is missing next to its test" >&2; exit 1; fi

# --- the run summary, from a needs object
case_needs "green run, no retry job at all" 0 "a macOS build succeeded" \
  '{"build-linux":{"result":"success"},"build-macos":{"result":"success"}}'
case_needs "success plus a later sample that ran and failed: still green" 0 "a macOS build succeeded" \
  '{"build-macos":{"result":"success"},"macos-retry":{"result":"failure"}}'
case_needs "first attempt failed, a retry sample built the pair: green" 0 "a macOS build succeeded" \
  '{"build-macos":{"result":"failure"},"macos-retry":{"result":"success"}}'
case_needs "macOS build ran and failed, no retry: red" 1 "a defect on macOS, not a missing runner" \
  '{"build-macos":{"result":"failure"}}'
case_needs "first attempt cancelled, no retry job: green, asset named absent" 0 "the macOS asset is absent, nothing failed to build" \
  '{"build-macos":{"result":"cancelled"}}'
case_needs "first attempt cancelled, a retry sample built the pair: green" 0 "a macOS build succeeded" \
  '{"build-macos":{"result":"cancelled"},"macos-retry":{"result":"success"}}'
# The real state of run 52359062384 on 2026-12-28: the capacity-cancelled job said "abandoned",
# and the first retry sample got a runner and built the pair.
case_needs "abandoned plus a green retry sample (run 52359062384): green" 0 "a macOS build succeeded" \
  '{"build-macos":{"result":"abandoned"},"macos-retry":{"result":"success"}}'
case_needs "abandoned and every retry sample abandoned too: green, asset named absent" 0 "the macOS asset is absent, nothing failed to build" \
  '{"build-macos":{"result":"abandoned"},"macos-retry":{"result":"abandoned"}}'
case_needs "first attempt cancelled, a retry sample ran and failed: red" 1 "a defect on macOS, not a missing runner" \
  '{"build-macos":{"result":"cancelled"},"macos-retry":{"result":"failure"}}'
case_needs "build-macos skipped: green, nothing owed" 0 "no macOS asset was asked for" \
  '{"build-macos":{"result":"skipped"}}'
case_needs "a word nobody has taught it: red, not silently green" 1 "is a word this script does not know" \
  '{"build-macos":{"result":"startup_failure"}}'

# --- the retry job, from the job conclusions of the last macos run
case_jobs "retry: a capacity miss is the case the retries exist for" 0 "no attempt got a runner" "cancelled"
case_jobs "retry: abandoned counts as a capacity miss too" 0 "no attempt got a runner" "abandoned"
case_jobs "retry: an attempt ran and failed stops the retries" 1 "the retries are not spent on it" "failure"
case_jobs "retry: success plus a later failure keeps asking, the pair exists" 0 "nothing to ask for" "success,failure"
case_jobs "retry: nothing on record yet is capacity, not a defect" 0 "no attempt got a runner" ""
case_jobs "retry: skipped jobs are not attempts" 0 "no attempt got a runner" "skipped,skipped"

if [ "$fail" -ne 0 ]; then echo "macos-verdict: FAILED" >&2; exit 1; fi
echo "macos-verdict: all cases ok"
