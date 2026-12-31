#!/usr/bin/env bash
# Keep the release page's macOS sentence in step with the release's own asset list.
#
# A page that says nothing about a missing macOS build claims nothing is missing, and a page that
# still says "pending" while the asset is on it is just as wrong. Both sentences are generated here
# from one list - present means the "joined" line, absent means the pending line with no date - so
# the page cannot be silent by accident and cannot disagree with its own assets.
#
# Every job that can change the answer calls this instead of appending its own sentence: the tag
# run's summary, the macos-asset job on a first-attempt success, and macos.yml when a later sample
# lands. One writer, so a rerun cannot leave two sentences behind.
#
# Usage: scripts/release-macos-line.sh [--dry-run] TAG    (needs GH_TOKEN and GITHUB_REPOSITORY)
#
# Proving a change here without touching a published page: create a draft release whose body carries
# the state you want to start from, attach a small file named like the asset this looks for, run this
# script against that tag for real (not --dry-run), read the body back, then delete the draft and
# check no tag ref was created. The full procedure is in PROGRESS.md.
set -uo pipefail

tag=${1:-}
dry=0
if [ "$tag" = "--dry-run" ]; then dry=1; tag=${2:-}; fi
[ -n "$tag" ] || { echo "usage: $0 [--dry-run] TAG" >&2; exit 2; }
repo=${GITHUB_REPOSITORY:?GITHUB_REPOSITORY is not set}

PENDING='The macOS arm64 build is pending: no runner has been handed out for it yet, and there is no date on it. Its tarball and its checksum attach to this tag by themselves when a runner is handed out, so this page will gain two files and this sentence will say when they joined.'
JOINED='The macOS arm64 build joined this release at '

assets=$(gh release view "$tag" --repo "$repo" --json assets --jq '[.assets[].name] | join(",")') || exit 1
case "$assets" in
  *macos-arm64*) have=1 ;;
  *) have=0 ;;
esac

work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
gh release view "$tag" --repo "$repo" --json body -q .body > "$work/body.md"

# Sentences this script used to write. They are stripped as well, so a page written before the
# wording changed is cleaned up by the next run instead of carrying two pending sentences - the
# page and the body have one writer and must not disagree about the state of the macOS pair.
LEGACY_PENDING='The macOS arm64 build is pending: no runner has been handed out for it yet, and there is no date on it.'

# Keep an existing "joined" line so its date survives a rerun; drop every marker from the body and
# put back exactly the one the asset list calls for.
joined=$(grep -F "$JOINED" "$work/body.md" | head -1 || true)
grep -vF "$PENDING" "$work/body.md" | grep -vF "$LEGACY_PENDING" | grep -vF "$JOINED" > "$work/clean.md" || true

if [ "$have" = 1 ]; then
  if [ -n "$joined" ]; then line=$joined
  else line="${JOINED}$(date -u +'%Y-%m-%d %H:%M UTC'), when GitHub handed out a runner."
  fi
  echo "release $tag carries a macOS asset"
else
  line=$PENDING
  echo "release $tag has no macOS asset"
fi

trim() { awk '{ l[n++] = $0 } END { while (n > 0 && l[n-1] == "") n--; for (i = 0; i < n; i++) print l[i] }' "$1"; }
# One blank line between the notes and the sentence, whichever way the body arrived.
{ trim "$work/clean.md"; printf '\n%s\n' "$line"; } > "$work/new.md"

# Compare the meaningful text, not the trailing blank lines: a page that already says the right
# sentence must not be edited again, or a rerun leaves the history full of identical edits.
trim "$work/body.md" > "$work/a.md"
trim "$work/new.md" > "$work/b.md"
if cmp -s "$work/a.md" "$work/b.md"; then
  echo "the page already says it, nothing to edit"
  exit 0
fi
if [ "$dry" = 1 ]; then
  echo "would edit the page for $tag; the sentence it would carry is:"
  printf '%s\n' "$line"
  exit 0
fi
gh release edit "$tag" --repo "$repo" --notes-file "$work/new.md"
echo "page updated"
