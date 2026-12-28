#!/usr/bin/env bash
# The decision the delayed macOS attempt makes, without GitHub: a stub gh answers the two calls the
# script makes, and every case below is one line of fixtures.
set -uo pipefail

here=$(cd "$(dirname "$0")" && pwd)
tmp=$(mktemp -d)
trap 'rm -rf "$tmp"' EXIT
mkdir -p "$tmp/bin"

cat > "$tmp/bin/gh" <<'STUB'
#!/usr/bin/env bash
case "$1 $2" in
  "release list") cut -f1,2 "$FIXTURES/releases.tsv" ;;
  "release view")
    grep -E "^$3	" "$FIXTURES/releases.tsv" | cut -f3 ;;
  "workflow run") echo "dispatched $*" >> "$FIXTURES/dispatched.log" ;;
  "run list")
    tag=$(printf '%s' "$*" | grep -oE '[0-9]+\.[0-9]+\.[0-9]+' | head -1)
    grep -E "^${tag}	" "$FIXTURES/runs.tsv" 2>/dev/null | cut -f2- | tr ' ' '\n' | grep -v '^$' || true
    ;;
  "workflow run") echo "dispatched $*" >> "$FIXTURES/dispatched.log" ;;
  *) echo "unexpected gh call: $*" >&2; exit 1 ;;
esac
STUB
chmod +x "$tmp/bin/gh"

fail=0
check() {
  local name=$1 want=$2 got=$3
  if printf '%s' "$got" | grep -qF "$want"; then echo "ok   $name"; else
    echo "FAIL $name: wanted '$want' in:" >&2; printf '%s\n' "$got" >&2; fail=1; fi
}
refute() {
  local name=$1 unwanted=$2 got=$3
  if printf '%s' "$got" | grep -qF "$unwanted"; then
    echo "FAIL $name: did not want '$unwanted' in:" >&2; printf '%s\n' "$got" >&2; fail=1; else
    echo "ok   $name"; fi
}

NOW=$(date -u -d "2026-12-28T03:00:00Z" +%s)
export NOW FIXTURES="$tmp" GH="$tmp/bin/gh" REPO=74mdi/kokomc GITHUB_REPOSITORY=74mdi/kokomc

printf '0.1.90\t2026-12-28T01:30:00Z\t0\n' > "$tmp/releases.tsv"
printf '0.1.90\tcompleted\n' > "$tmp/runs.tsv"
out=$(DRY_RUN=1 bash "$here/macos-later.sh")
check "one attempt, an hour old, no asset: asks" "asking once more" "$out"
check "one attempt, an hour old, no asset: names the tag" "would dispatch macos.yml for 0.1.90" "$out"
check "one attempt, an hour old, no asset: counts it" "delayed attempts asked for: 1" "$out"

printf '0.1.90\t2026-12-28T01:30:00Z\t1\n' > "$tmp/releases.tsv"
out=$(DRY_RUN=1 bash "$here/macos-later.sh")
check "asset present: leaves it" "delayed attempts asked for: 0" "$out"
refute "asset present: no dispatch" "would dispatch" "$out"

printf '0.1.90\t2026-12-28T01:30:00Z\t0\n' > "$tmp/releases.tsv"
printf '0.1.90\tcompleted\n0.1.90\tcompleted\n' > "$tmp/runs.tsv"
out=$(DRY_RUN=1 bash "$here/macos-later.sh")
check "two attempts: leaves it" "2 attempts already" "$out"
refute "two attempts: no dispatch" "would dispatch" "$out"

printf '0.1.90\t2026-12-28T01:30:00Z\t0\n' > "$tmp/releases.tsv"
printf '0.1.90\tqueued\n' > "$tmp/runs.tsv"
out=$(DRY_RUN=1 bash "$here/macos-later.sh")
check "attempt still queued: leaves it" "still waiting for a runner" "$out"
refute "attempt still queued: no dispatch" "would dispatch" "$out"

printf '0.1.90\t2026-12-28T02:40:00Z\t0\n' > "$tmp/releases.tsv"
printf '0.1.90\tcancelled\n' > "$tmp/runs.tsv"
out=$(DRY_RUN=1 bash "$here/macos-later.sh")
check "twenty minutes old: too soon" "too soon to ask again" "$out"

printf '0.1.90\t2026-12-27T18:00:00Z\t0\n' > "$tmp/releases.tsv"
out=$(DRY_RUN=1 bash "$here/macos-later.sh")
check "nine hours old: not touched" "older than this job touches" "$out"

printf '0.1.90\t2026-12-28T01:30:00Z\t0\n0.1.89\t2026-12-28T01:00:00Z\t0\n' > "$tmp/releases.tsv"
printf '0.1.90\tcancelled\n0.1.89\tcancelled\n' > "$tmp/runs.tsv"
rm -f "$tmp/dispatched.log"
out=$(bash "$here/macos-later.sh")
check "two tags, both eligible: asks twice" "delayed attempts asked for: 2" "$out"
check "dispatch 0.1.90" "ref 0.1.90" "$(cat "$tmp/dispatched.log" 2>/dev/null)"
check "dispatch 0.1.89" "ref 0.1.89" "$(cat "$tmp/dispatched.log" 2>/dev/null)"

out=$(REPO= GITHUB_REPOSITORY= bash "$here/macos-later.sh" 2>&1) && rc=0 || rc=$?
if [ "${rc:-0}" -ne 0 ] && printf '%s' "$out" | grep -q "no repository"; then
  echo "ok   no repository: refuses"
else
  echo "FAIL no repository: should refuse, got rc=$rc and: $out" >&2; fail=1
fi

[ "$fail" = "0" ] && echo "all macos-later cases pass" || echo "macos-later cases failed"
exit "$fail"
