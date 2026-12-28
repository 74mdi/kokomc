#!/usr/bin/env bash
# What a set of macOS job conclusions means, decided in one place.
#
# Two callers ask this question from different inputs: the run summary holds a run's needs object,
# the retry job holds the job conclusions of the last macos run. They must not answer it twice - two
# places computing the same verdict from the same words drift, and the day they disagree is a red run
# nobody can explain - so both come here.
#
# The words matter. A job cancelled while it was running reports "cancelled"; a job cancelled before
# it ever got a runner reports "abandoned" - on 2026-12-28 run 52359062384 the capacity-cancelled
# macOS job reported "abandoned", and 0.1.102's samples 2 and 3 were never acquired by a runner at
# all while their runs still concluded "failure". So the run's conclusion is never read here, only
# the jobs'.
#
# The order matters more. Success is asked first: a build that succeeded proves this commit builds on
# macOS, and a later sample failing on the same commit is a flaky run or a different runner image -
# neither is a reason to colour a release whose macOS asset exists. Only when nothing succeeded does
# a failure mean a defect.
#
#   --needs        read a run's needs object (toJSON(needs)) on stdin: build-macos and macos-retry
#   --jobs LIST    read a comma-separated list of job conclusions, as the retry job gets from gh
#
# Exit 0: green - either the pair was built, or nothing was ever handed a runner.
# Exit 1: red - a macOS build ran and failed.
set -uo pipefail

usage() { echo "usage: $0 --needs < needs.json | --jobs success,cancelled" >&2; exit 2; }
[ $# -ge 1 ] || usage

# The decision, over the set of conclusions that represent a build attempt.
# Prints one of: built, defect, capacity.
decide() {
  local c
  for c in "$@"; do [ "$c" = "success" ] && { echo built; return; }; done
  for c in "$@"; do [ "$c" = "failure" ] && { echo defect; return; }; done
  echo capacity
}

case "$1" in
  --needs)
    needs=$(cat)
    macos=$(printf '%s' "$needs" | jq -r '.["build-macos"].result // "absent"')
    retry=$(printf '%s' "$needs" | jq -r '.["macos-retry"].result // "absent"')
    echo "run summary: build-macos=$macos, macos-retry=$retry"
    case "$macos" in
      skipped) echo "run summary: build-macos was skipped, no macOS asset was asked for"; exit 0 ;;
      absent)  echo "run summary: this run has no build-macos job"; exit 0 ;;
      success|failure|cancelled|abandoned) ;;
      *) echo "run summary: build-macos=$macos is a word this script does not know - teach it before trusting this run"; exit 1 ;;
    esac
    case "$retry" in
      success|failure|cancelled|abandoned|skipped|absent) ;;
      *) echo "run summary: macos-retry=$retry is a word this script does not know - teach it before trusting this run"; exit 1 ;;
    esac
    case "$(decide "$macos" "$retry")" in
      built)    echo "run summary: a macOS build succeeded, the pair is on the page"; exit 0 ;;
      defect)   echo "run summary: a macOS build ran and failed - a defect on macOS, not a missing runner"; exit 1 ;;
      capacity) echo "run summary: no macOS runner on the first attempt ($macos) and no retry sample built the pair (macos-retry=$retry) - the macOS asset is absent, nothing failed to build"; exit 0 ;;
    esac
    ;;
  --jobs)
    [ $# -ge 2 ] || usage
    list=$2
    # An empty list means no attempt is on record yet, which is capacity, not a defect.
    IFS=',' read -r -a jobs <<< "$list"
    kept=()
    for j in "${jobs[@]}"; do
      case "$j" in ""|skipped) continue ;; esac
      kept+=("$j")
    done
    echo "macos verdict: jobs=${list:-none}"
    case "$(decide "${kept[@]:-none}")" in
      built)    echo "macos verdict: an attempt succeeded, so the pair exists - nothing to ask for"; exit 0 ;;
      defect)   echo "macos verdict: an attempt ran and failed - a defect on macOS, not a missing runner, so the retries are not spent on it"; exit 1 ;;
      capacity) echo "macos verdict: no attempt got a runner - this is the case the retries exist for"; exit 0 ;;
    esac
    ;;
  *) usage ;;
esac
