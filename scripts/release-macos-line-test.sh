#!/usr/bin/env bash
# The release page's macOS sentence, proved against a stub gh instead of a real release.
#
# The rule is one sentence generated from one list: asset present -> "joined", absent -> "pending
# with no date". Each case below is a body and an asset list.
set -uo pipefail

here=$(cd "$(dirname "$0")" && pwd)
tmp=$(mktemp -d); trap 'rm -rf "$tmp"' EXIT
mkdir -p "$tmp/bin"
fail=0

cat > "$tmp/bin/gh" <<'STUB'
#!/usr/bin/env bash
case "$1 $2" in
  "release view")
    if printf '%s' "$*" | grep -q -- '--json assets'; then cat "$FIXTURES/assets.txt"; else cat "$FIXTURES/body.md"; fi ;;
  "release edit")
    while [ $# -gt 0 ]; do case "$1" in --notes-file) cp "$2" "$FIXTURES/body.md"; shift 2 ;; *) shift ;; esac; done
    echo edit >> "$FIXTURES/edits.log" ;;
  *) echo "unexpected gh call: $*" >&2; exit 1 ;;
esac
STUB
chmod +x "$tmp/bin/gh"

run() {  # run <name> <assets-json> <body-text>
  local name=$1 assets=$2 body=$3
  printf '%s' "$assets" > "$tmp/assets.txt"
  printf '%s' "$body" > "$tmp/body.md"
  : > "$tmp/edits.log"
  out=$(PATH="$tmp/bin:$PATH" FIXTURES="$tmp" GITHUB_REPOSITORY=74mdi/kokomc bash "$here/release-macos-line.sh" 0.1.104 2>&1)
  echo "$out"
}

check() { local name=$1 want=$2 got=$3
  if printf '%s' "$got" | grep -qF "$want"; then echo "ok   $name"; else
    echo "FAIL $name: wanted '$want' in:" >&2; printf '%s\n' "$got" >&2; fail=1; fi; }
refute() { local name=$1 unwanted=$2 got=$3
  if printf '%s' "$got" | grep -qF "$unwanted"; then
    echo "FAIL $name: did not want '$unwanted'" >&2; fail=1; else echo "ok   $name"; fi; }

no_asset='["kokomc-linux-x86_64","SHA256SUMS.txt"]'
asset='["kokomc-linux-x86_64","kokomc-0.1.104-macos-arm64.tar.gz"]'

out=$(run silent-absent "$no_asset" 'notes')
check "silent page with no asset gets the pending line" "has no macOS asset" "$out"
grep -qF "is pending" "$tmp/body.md" && echo "ok   pending sentence written" || { echo "FAIL pending sentence missing" >&2; fail=1; }

out=$(run joined-but-absent "$no_asset" 'notes

The macOS arm64 build joined this release at 2026-12-28 21:00 UTC, when GitHub handed out a runner.')
check "a joined line on a page with no asset is replaced" "has no macOS asset" "$out"
grep -qF "joined this release" "$tmp/body.md" && { echo "FAIL joined line survived" >&2; fail=1; } || echo "ok   joined line removed"

out=$(run pending-but-present "$asset" 'notes

The macOS arm64 build is pending: no runner has been handed out for it yet, and there is no date on it.')
check "a pending line on a page with the asset is replaced" "carries a macOS asset" "$out"
grep -qF "joined this release" "$tmp/body.md" && echo "ok   joined sentence written" || { echo "FAIL joined sentence missing" >&2; fail=1; }
grep -qF "is pending" "$tmp/body.md" && { echo "FAIL pending line survived" >&2; fail=1; } || echo "ok   pending line removed"

out=$(run already-correct "$asset" 'notes

The macOS arm64 build joined this release at 2026-12-28 21:00 UTC, when GitHub handed out a runner.')
check "a page that already says it is left alone" "nothing to edit" "$out"
refute "no edit when nothing changed" "page updated" "$out"

if [ "$fail" -ne 0 ]; then echo "release-macos-line: FAILED" >&2; exit 1; fi
echo "release-macos-line: all cases ok"
