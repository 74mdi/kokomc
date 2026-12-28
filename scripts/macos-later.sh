#!/usr/bin/env bash
# One delayed second attempt at the macOS pair for a tag whose tag run could not get a runner.
#
# The tag run asks for one attempt itself (the macos-retry job in ci.yml). When that attempt is
# refused as well nothing else happens, and the release keeps the gap. This is the single second
# attempt, an hour or so after the release published, and it asks only once per tag: the number of
# macos attempts that already exist for the tag is the whole state, so a tag is never asked for a
# third time and no release published before this existed is retro-fitted.
#
# Everything it needs comes from the API, so it keeps no file and no variable of its own.
set -euo pipefail

GH=${GH:-gh}
REPO=${REPO:-${GITHUB_REPOSITORY:-}}
# An hour after the release, and not longer than six hours: the tag run's own attempt has had its
# fifteen minutes in the queue by then, and an older release is one of the gaps that stays a gap.
MIN_AGE_MINUTES=${MIN_AGE_MINUTES:-60}
MAX_AGE_HOURS=${MAX_AGE_HOURS:-6}
NOW=${NOW:-$(date -u +%s)}
DRY_RUN=${DRY_RUN:-0}

die() { echo "$*" >&2; exit 1; }
[ -n "$REPO" ] || die "no repository: set GITHUB_REPOSITORY or REPO"

releases=$("$GH" release list --repo "$REPO" --limit 20 \
  --json tagName,publishedAt,assets \
  --jq '.[] | [.tagName, .publishedAt, ([.assets[].name | select(contains("macos"))] | length)] | @tsv')

asked=0
while IFS=$'\t' read -r tag published macos_assets; do
  [ -n "${tag:-}" ] || continue
  [ "${macos_assets:-0}" = "0" ] || continue
  age=$(( (NOW - $(date -u -d "$published" +%s)) / 60 ))
  if [ "$age" -lt "$MIN_AGE_MINUTES" ]; then
    echo "$tag: published $age minutes ago, too soon to ask again"
    continue
  fi
  if [ "$age" -gt $(( MAX_AGE_HOURS * 60 )) ]; then
    echo "$tag: published $age minutes ago, older than this job touches"
    continue
  fi
  statuses=$("$GH" run list --repo "$REPO" --workflow macos.yml --limit 50 \
    --json headBranch,status --jq ".[] | select(.headBranch == \"$tag\") | .status")
  total=$(printf '%s' "$statuses" | grep -c . || true)
  live=$(printf '%s' "$statuses" | grep -cE '^(queued|in_progress|requested|waiting|pending)$' || true)
  if [ "$live" != "0" ]; then
    echo "$tag: $total attempt(s), one still waiting for a runner, leaving it"
    continue
  fi
  if [ "$total" != "1" ]; then
    echo "$tag: $total attempts already, leaving it"
    continue
  fi
  echo "$tag: published $age minutes ago, no macOS asset, one attempt so far: asking once more"
  if [ "$DRY_RUN" = "1" ]; then
    echo "would dispatch macos.yml for $tag"
  else
    "$GH" workflow run macos.yml --repo "$REPO" --ref "$tag" -f tag="$tag"
  fi
  asked=$((asked + 1))
done <<< "$releases"

echo "delayed attempts asked for: $asked"
