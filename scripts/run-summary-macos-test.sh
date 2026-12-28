#!/usr/bin/env bash
# The macOS verdict of run-summary, proved without a macOS runner.
#
# The decision is a function of four words, and waiting for GitHub to hand us one of them is a
# lottery: on 0.1.102 the tag run got a runner, so the branch the fix exists for was never
# exercised. Each case below is a fixture and takes a second.
set -uo pipefail

here=$(cd "$(dirname "$0")" && pwd)
fail=0

# run_case <name> <want-exit> <want-text> <needs-json>
run_case() {
  local name=$1 want_code=$2 want=$3 json=$4 out code
  out=$(printf '%s' "$json" | bash "$here/run-summary-macos.sh" 2>&1)
  code=$?
  if [ "$code" -ne "$want_code" ]; then
    echo "FAIL $name: exit $code, wanted $want_code:" >&2; printf '%s\n' "$out" >&2; fail=1; return
  fi
  if ! printf '%s' "$out" | grep -qF "$want"; then
    echo "FAIL $name: wanted '$want' in:" >&2; printf '%s\n' "$out" >&2; fail=1; return
  fi
  echo "ok   $name"
}

run_case "green run, no retry job at all" 0 "build-macos built the pair" \
  '{"build-linux":{"result":"success"},"build-macos":{"result":"success"}}'

run_case "macOS build ran and failed: red" 1 "a defect on macOS, not a missing runner" \
  '{"build-macos":{"result":"failure"},"macos-retry":{"result":"success"}}'

run_case "first attempt cancelled, no retry job: green, asset named absent" 0 "the macOS asset is absent, nothing failed to build" \
  '{"build-macos":{"result":"cancelled"}}'

run_case "first attempt cancelled, a retry sample built the pair: green" 0 "a retry sample built the pair" \
  '{"build-macos":{"result":"cancelled"},"macos-retry":{"result":"success"}}'

# The real state of run 52359062384 on 2026-12-28: the capacity-cancelled job said "abandoned",
# and the first retry sample got a runner and built the pair.
run_case "abandoned plus a green retry sample (run 52359062384): green" 0 "a retry sample built the pair" \
  '{"build-macos":{"result":"abandoned"},"macos-retry":{"result":"success"}}'

run_case "abandoned and every retry sample abandoned too: green, asset named absent" 0 "the macOS asset is absent, nothing failed to build" \
  '{"build-macos":{"result":"abandoned"},"macos-retry":{"result":"abandoned"}}'

run_case "first attempt cancelled, a retry sample ran and failed: red" 1 "a macOS retry sample ran and failed" \
  '{"build-macos":{"result":"cancelled"},"macos-retry":{"result":"failure"}}'

run_case "build-macos skipped: green, nothing owed" 0 "no macOS asset was asked for" \
  '{"build-macos":{"result":"skipped"}}'

run_case "a word nobody has taught it: red, not silently green" 1 "is a word this script does not know" \
  '{"build-macos":{"result":"startup_failure"}}'

if [ "$fail" -ne 0 ]; then echo "run-summary-macos: FAILED" >&2; exit 1; fi
echo "run-summary-macos: all cases ok"
