#!/usr/bin/env bash
# What a run's macOS jobs mean, as a decision rather than a sentence in a log.
#
# Reads the object GitHub puts in $NEEDS (toJSON(needs)) on stdin. Exit 0 keeps the run green;
# exit 1 colours it red because a macOS build that actually ran failed.
#
# The words matter. A job cancelled while it was running reports "cancelled"; a job cancelled
# before it ever got a runner reports "abandoned" - on 2026-12-28 run 52359062384 the
# capacity-cancelled macOS job reported "abandoned", so a check that knew only "cancelled" would
# have called the exact case it exists for a defect on macOS. "skipped" means nothing was owed.
#
# Usage: echo "$NEEDS" | scripts/run-summary-macos.sh
set -uo pipefail

needs=$(cat)
macos=$(printf '%s' "$needs" | jq -r '.["build-macos"].result // "absent"')
retry=$(printf '%s' "$needs" | jq -r '.["macos-retry"].result // "absent"')
echo "run summary: build-macos=$macos, macos-retry=$retry"

# A macOS build that ran and failed is a defect, and the retries exist for capacity, not for
# defects: either job failing is red.
if [ "$macos" = "failure" ]; then
  echo "run summary: build-macos ran and failed - a defect on macOS, not a missing runner"
  exit 1
fi
if [ "$retry" = "failure" ]; then
  echo "run summary: a macOS retry sample ran and failed - a defect on macOS, not a missing runner"
  exit 1
fi

# Everything below never ran a macOS build, so its absent artifact costs an artifact and a line,
# not the run - as long as the log says which of the two happened.
case "$macos" in
  success)
    echo "run summary: build-macos built the pair" ;;
  cancelled|abandoned)
    if [ "$retry" = "success" ]; then
      echo "run summary: no macOS runner on the first attempt ($macos); a retry sample built the pair"
    else
      echo "run summary: no macOS runner on the first attempt ($macos) and no retry sample finished (macos-retry=$retry) - the macOS asset is absent, nothing failed to build"
    fi ;;
  skipped)
    echo "run summary: build-macos was skipped, no macOS asset was asked for" ;;
  absent)
    echo "run summary: this run has no build-macos job" ;;
  *)
    echo "run summary: build-macos=$macos is a word this script does not know - teach it before trusting this run"
    exit 1 ;;
esac
exit 0
