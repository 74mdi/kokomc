#!/bin/bash
# A tag with no release is a version that looks shipped in git and does not exist on the releases
# page, and nothing noticed until it was read by hand. On 2027-01-01 that was 0.1.175: its audit job
# failed on an unreferenced file, every build job behind it was skipped, and the tag stood with no
# asset. This check lists the tags and fails, naming them, when a tag older than the grace period
# has no release behind it.
#
# Needs a token with public read access: GH_TOKEN or GITHUB_TOKEN. A missing token is its own
# verdict (exit 2), never a pass.
set -u
repo=${GITHUB_REPOSITORY:-74mdi/kokomc}
tok=${GH_TOKEN:-${GITHUB_TOKEN:-}}
if [ -z "$tok" ]; then
  echo "check-tags-have-releases: no token in GH_TOKEN or GITHUB_TOKEN"
  exit 2
fi
grace=${TAG_RELEASE_GRACE_SECONDS:-3600}
# Tags that have no release and never will, each with its reason. Without this the check is red
# forever and a permanently red check is one nobody reads.
known_missing="0.0.96 0.0.99 0.1.13 0.1.175"
#   0.0.96, 0.0.99, 0.1.13: tagged before the release workflow existed.
#   0.1.175: its audit job failed on an unreferenced file, every build job behind it was skipped,
#            and the tag is not moved once pushed. The change shipped in 0.1.176.
now=$(date -u +%s)
bad=0
checked=0
# creatordate falls back to the commit date for a lightweight tag, which is what this repo uses.
while read -r tag when; do
  [ -n "${tag:-}" ] || continue
  [ -n "${when:-}" ] || continue
  age=$(( now - when ))
  if [ "$age" -lt "$grace" ]; then
    continue
  fi
  skip=0
  for k in $known_missing; do
    if [ "$k" = "$tag" ]; then
      skip=1
    fi
  done
  if [ "$skip" -eq 1 ]; then
    continue
  fi
  checked=$(( checked + 1 ))
  code=$(curl -s -o /dev/null -w "%{http_code}" \
    -H "Authorization: token $tok" \
    -H "Accept: application/vnd.github+json" \
    "https://api.github.com/repos/$repo/releases/tags/$tag")
  case "$code" in
    200) ;;
    404)
      echo "NO RELEASE: $tag was tagged $(( age / 60 )) minutes ago and has no release"
      bad=1
      ;;
    *)
      echo "check-tags-have-releases: the API answered $code for $tag, so this check cannot say"
      exit 2
      ;;
  esac
done < <(git for-each-ref --sort=creatordate --format='%(refname:short) %(creatordate:unix)' refs/tags)
if [ "$bad" -eq 0 ]; then
  echo "check-tags-have-releases: every tag older than $(( grace / 60 )) minutes has a release ($checked checked)"
fi
exit $bad
