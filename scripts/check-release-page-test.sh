#!/usr/bin/env bash
# The release-page audit, proved against a stub gh instead of a real release.
#
# Each case is a page: an asset list, a body, and a checksum file. The audit must pass the three
# honest shapes and fail each way a page can lie about itself - the sentence disagreeing with the
# asset list in either direction, a checksum line for a file that is not there, a payload the
# checksum file forgot, and a stated count that is not the count.
set -uo pipefail

here=$(cd "$(dirname "$0")" && pwd)
tmp=$(mktemp -d); trap 'rm -rf "$tmp"' EXIT
mkdir -p "$tmp/bin"
fail=0

cat > "$tmp/bin/gh" <<'STUB'
#!/usr/bin/env bash
case "$1 $2" in
  "release view")
    if printf '%s' "$*" | grep -q -- '--json'; then cat "$FIXTURES/release.json"; fi ;;
  "release download")
    dir=""; prev=""
    for a in "$@"; do [ "$prev" = "--dir" ] && dir=$a; prev=$a; done
    if printf '%s' "$*" | grep -q -- '--pattern SHA256SUMS.txt' && [ -f "$FIXTURES/SHA256SUMS.txt" ]; then
      cp "$FIXTURES/SHA256SUMS.txt" "$dir/SHA256SUMS.txt"
    else exit 1; fi ;;
  *) echo "unexpected gh call: $*" >&2; exit 1 ;;
esac
STUB
chmod +x "$tmp/bin/gh"

PENDING='The macOS arm64 build is pending: no runner has been handed out for it yet, and there is no date on it. Its tarball and its checksum attach to this tag by themselves when a runner is handed out, so this page will gain two files and this sentence will say when they joined.'
JOINED='The macOS arm64 build joined this release at 2026-12-31 12:05 UTC, when GitHub handed out a runner.'

# case <name> <expect: pass|fail> <assets-newline-list> <body> <sums>
case_run() {
  local name=$1 expect=$2 assets=$3 body=$4 sums=$5
  rm -rf "$tmp/fx"; mkdir -p "$tmp/fx"
  export FIXTURES="$tmp/fx"
  python3 - "$tmp/fx/release.json" "$assets" "$body" <<'PY'
import json, sys
path, assets, body = sys.argv[1], sys.argv[2], sys.argv[3]
names = [n for n in assets.split("\n") if n]
json.dump({"assets": [{"name": n} for n in names], "body": body}, open(path, "w"))
PY
  if [ -n "$sums" ]; then printf '%s\n' "$sums" > "$tmp/fx/SHA256SUMS.txt"; fi
  if PATH="$tmp/bin:$PATH" GITHUB_REPOSITORY=74mdi/kokomc "$here/check-release-page.sh" 0.1.999 >"$tmp/out" 2>&1; then got=pass; else got=fail; fi
  if [ "$got" = "$expect" ]; then
    echo "ok   $name ($got)"
  else
    echo "FAIL $name: expected $expect, got $got"; sed -n '1,6p' "$tmp/out"; fail=1
  fi
}

BASE_ASSETS='kokomc-linux-x86_64
kokomc-windows-x86_64.zip
kokomc_0.1.999_amd64.deb
SHA256SUMS-linux-x86_64.txt
SHA256SUMS.txt'
BASE_SUMS='aaa  kokomc-linux-x86_64
bbb  kokomc-windows-x86_64.zip
ccc  kokomc_0.1.999_amd64.deb'

case_run "pending with no macOS asset" pass "$BASE_ASSETS" "notes

$PENDING" "$BASE_SUMS"

case_run "joined with the macOS asset" pass "$BASE_ASSETS
kokomc-0.1.999-macos-arm64.tar.gz
SHA256SUMS-macos-arm64.txt" "notes

$JOINED" "$BASE_SUMS
ddd  kokomc-0.1.999-macos-arm64.tar.gz"

case_run "says joined, has no macOS asset" fail "$BASE_ASSETS" "notes

$JOINED" "$BASE_SUMS"

case_run "says pending, has the macOS asset" fail "$BASE_ASSETS
kokomc-0.1.999-macos-arm64.tar.gz" "notes

$PENDING" "$BASE_SUMS
ddd  kokomc-0.1.999-macos-arm64.tar.gz"

case_run "a macOS asset built for another version" fail "$BASE_ASSETS
kokomc-0.1.998-macos-arm64.tar.gz" "notes

$JOINED" "$BASE_SUMS
ddd  kokomc-0.1.998-macos-arm64.tar.gz"

case_run "says nothing about macOS" fail "$BASE_ASSETS" "notes only" "$BASE_SUMS"

case_run "sums list a file that is not there" fail "$BASE_ASSETS" "notes

$PENDING" "$BASE_SUMS
eee  kokomc-0.1.999-macos-arm64.tar.gz"

case_run "a payload the sums forgot" fail "$BASE_ASSETS" "notes

$PENDING" "aaa  kokomc-linux-x86_64
bbb  kokomc-windows-x86_64.zip"

case_run "no sums file on the page" fail "$BASE_ASSETS" "notes

$PENDING" ""

case_run "a stated count that is wrong" fail "$BASE_ASSETS" "notes

this release carries 15 files

$PENDING" "$BASE_SUMS"

# The page's words: the app calls a profile with no Microsoft account local, and "offline" is the
# network mode. A note describing the old wording quotes it, and quoting it is allowed.
case_run "a note that quotes the old wording" pass "$BASE_ASSETS" "notes

The window used to say \"offline profile added\", and it says local now.

$PENDING" "$BASE_SUMS"

case_run "a note that calls a profile offline in its own voice" fail "$BASE_ASSETS" "notes

Add an offline profile from the accounts page.

$PENDING" "$BASE_SUMS"

case_run "a quotation that wraps a line" pass "$BASE_ASSETS" "notes

The account command still read \"Offline profiles and Microsoft
accounts: list, add\", and it says local now.

$PENDING" "$BASE_SUMS"

case_run "the network mode keeps its word" pass "$BASE_ASSETS" "notes

Offline mode is on, so the version list is not fetched. Turn offline mode off in settings.

$PENDING" "$BASE_SUMS"

if [ "$fail" -ne 0 ]; then
  echo "check-release-page-test: at least one case came out wrong" >&2
  exit 1
fi
echo "check-release-page-test: all cases ok"
