#!/usr/bin/env bash
# A published release page has to be true about itself.
#
# The release job publishes without waiting for macOS on purpose (one arm64 runner outage must not
# hold back the installable builds), and the page says which of the two macOS states it is in. That
# only works if the sentence and the asset list cannot drift apart, and if the checksum file
# describes exactly what the page carries. This script is the audit for that: it reads a published
# release and fails when the page says something the asset list contradicts.
#
# It runs after publishing and again after a late asset is attached, and it is an audit rather than
# a gate: a red run here is a fix-forward, never a reason the release did not go out.
#
#   scripts/check-release-page.sh TAG
#
# Needs GITHUB_REPOSITORY and a token with read access (GH_TOKEN or the workflow's own).
set -uo pipefail

tag=${1:?usage: check-release-page.sh TAG}
repo=${GITHUB_REPOSITORY:?GITHUB_REPOSITORY is not set}

PENDING='The macOS arm64 build is pending: no runner has been handed out for it yet, and there is no date on it. Its tarball and its checksum attach to this tag by themselves when a runner is handed out, so this page will gain two files and this sentence will say when they joined.'
JOINED='The macOS arm64 build joined this release at '

work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT

gh release view "$tag" --repo "$repo" --json assets,body > "$work/release.json" || {
  echo "check-release-page: could not read release $tag" >&2
  exit 1
}

jq -r '.assets[].name' "$work/release.json" > "$work/assets.txt"
jq -r '.body // ""' "$work/release.json" > "$work/body.md"

# Payloads are the files a person downloads; the checksum files describe them.
grep -v '^SHA256SUMS' "$work/assets.txt" > "$work/payloads.txt" || true
payloads=$(wc -l < "$work/payloads.txt" | tr -d ' ')

fail=0
say() { echo "check-release-page: $*"; }
bad() { echo "check-release-page: FAIL: $*" >&2; fail=1; }

# 1. The macOS sentence is the one the asset list calls for. A page that says "joined" with no
#    tarball, or "pending" with one, is the failure this exists for.
if grep -q 'macos-arm64' "$work/assets.txt"; then
  grep -qF "$JOINED" "$work/body.md" || bad "the page carries a macOS asset but does not say it joined"
  grep -qF "$PENDING" "$work/body.md" && bad "the page carries a macOS asset and still says it is pending"
  # The late attach is the path where a pair from another tree could land on this page: the job that
  # builds it checks out its own tag, and this is the cheap version of the same rule - the file name
  # has to carry this release's version, or a page can be internally consistent and still wrong.
  version=${tag#v}
  macos_name=$(grep 'macos-arm64' "$work/assets.txt" | head -1)
  case "$macos_name" in
    *"$version"*) ;;
    *) bad "the macOS asset \"$macos_name\" does not carry this release's version ($version)" ;;
  esac
else
  grep -qF "$PENDING" "$work/body.md" || bad "the page has no macOS asset and does not say it is pending"
  grep -qF "$JOINED" "$work/body.md" && bad "the page has no macOS asset but says it joined"
fi

# 2. The checksum file describes exactly the page: no line for a file that is not there, and no
#    payload that the file forgot.
if gh release download "$tag" --pattern SHA256SUMS.txt --dir "$work" --clobber --repo "$repo" 2>/dev/null; then
  awk '{ $1=""; sub(/^ +/, ""); print }' "$work/SHA256SUMS.txt" | sed 's/^[* ]*//' | grep -v '^$' | sort > "$work/sums_names.txt"
  sort "$work/payloads.txt" > "$work/payloads_sorted.txt"
  missing=$(comm -23 "$work/sums_names.txt" "$work/payloads_sorted.txt")
  absent=$(comm -13 "$work/sums_names.txt" "$work/payloads_sorted.txt")
  [ -n "$missing" ] && bad "SHA256SUMS.txt lists files the page does not carry: $(echo "$missing" | tr '\n' ' ')"
  [ -n "$absent" ] && bad "the page carries files SHA256SUMS.txt does not list: $(echo "$absent" | tr '\n' ' ')"
else
  bad "the page has no SHA256SUMS.txt to check against"
fi

# 3. If the body states how many files there are, that number has to be the one on the page.
stated=$(grep -oE '[0-9]+ (files|assets)' "$work/body.md" | head -1 | awk '{print $1}')
if [ -n "${stated:-}" ]; then
  total=$(wc -l < "$work/assets.txt" | tr -d ' ')
  if [ "$stated" -ne "$total" ]; then
    bad "the body says $stated files and the page carries $total"
  fi
fi

# 4. The page speaks the app's words. The window and the command line call a profile with no
#    Microsoft account a local profile; "offline" belongs to the network mode and nothing else, after
#    0.1.158 and 0.1.159 moved every sentence over. A note that describes the old wording is expected
#    to quote it - the quotes are how a note says "this is what it used to say" - so the check reads
#    the prose with the quoted parts taken out, which leaves the app's own voice. A page written
#    before this rule can fail it; the audit is a fix-forward, and its own re-run only happens when a
#    late asset lands on that page.
# The quotation is stripped across the whole file, not line by line: 0.1.160's notes wrap a quoted
# sentence over two lines, and a line-by-line strip left the first half of it in the prose and failed
# the page for quoting itself correctly. Backticked spans go the same way, and for the same reason:
# on 2027-01-01 the 0.1.174 body told a reader to run `kokomc account add-offline NAME`, and the rule
# below matched "offline NAME" inside the command name and failed the page for naming its own
# command. A command spelled in backticks is the binary's own spelling, not the app describing a
# profile in its own voice; prose that says "offline profiles" still matches, and that is the case
# the rule is for.
perl -0777 -pe 's/"[^"]*"//gs; s/`[^`]*`//gs' "$work/body.md" > "$work/prose.md"
if grep -inE 'offline (profile|account|name)' "$work/prose.md" > "$work/offline.txt"; then
  bad "the page calls a profile offline in its own voice: $(head -1 "$work/offline.txt" | cut -c1-120)"
fi

if [ "$fail" -ne 0 ]; then
  say "release $tag is not true about itself"
  exit 1
fi
say "release $tag: $payloads payloads, macOS $(grep -q macos-arm64 "$work/assets.txt" && echo present || echo pending), sums and body agree"
