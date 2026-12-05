#!/bin/bash
# qa/cli-audit.sh - run every CLI command against a scratch data dir and flag
# crashes (exit 101 panic, 134 abort, 139 segfault). Ordinary errors (bad args,
# missing instance, offline) are expected and pass. Downloads and game launches
# are never triggered: commands that would fetch or start something are run
# against a nonexistent target so only their validation path is exercised.
#
# Usage: qa/cli-audit.sh [path-to-kokomc-binary]
set -u
B=${1:-./target/debug/kokomc}
D=$(mktemp -d /tmp/kokomc-audit.XXXXXX)
trap 'rm -rf "$D"' EXIT
export KOKOMC_DATA_DIR="$D"

pass=0; fail=0; FAILED=()
run() { # run <label> <args...>
  local label=$1; shift
  local out rc
  out=$("$B" "$@" 2>&1); rc=$?
  if [ $rc -ge 101 ] && [ $rc -ne 0 ] || echo "$out" | grep -qi "panicked"; then
    fail=$((fail+1)); FAILED+=("$label (rc=$rc)")
    echo "FAIL  $label rc=$rc :: $(echo "$out" | head -1)"
  else
    pass=$((pass+1)); echo "ok    $label rc=$rc"
  fi
}

# seed: one offline account, one vanilla instance (config only, no download)
"$B" account add-offline Auditor >/dev/null 2>&1
"$B" create "Audit Box" --mc 1.21.1 >/dev/null 2>&1
INST=$("$B" list --plain 2>/dev/null | head -1 | awk '{print $1}')
[ -z "$INST" ] && INST=audit-box

run "credits" credits
run "doctor" doctor
run "list" list
run "list --plain" list --plain
run "versions" versions
run "versions --mc 1.21.1" versions --mc 1.21.1
run "create (dup id)" create "Audit Box" --mc 1.21.1
run "create (bad mc)" create "Nope" --mc 9.9.9
run "login --help only" login --help
run "bedrock-import (no apk)" bedrock-import /nonexistent.apk
run "bedrock-games" bedrock-games
run "bedrock-use (no inst)" bedrock-use nope build
run "bedrock-remove (none)" bedrock-remove nope
run "bedrock-update --help" bedrock-update --help
run "skin (offline acct)" skin
run "optimize (no inst)" optimize nope
run "optimize-list" optimize-list
run "bedrock-options list" bedrock-options list nope
run "jvm-preset list" jvm-preset list
run "jvm-preset apply (no inst)" jvm-preset apply nope performance
run "java-runtime list" java-runtime list
run "bedrock-world list" bedrock-world list nope
run "bedrock-controllers" bedrock-controllers
run "bedrock-pack list" bedrock-pack list nope
run "instance list" instance list
run "instance show" instance show "$INST"
run "instance show (missing)" instance show nope
run "instance duplicate" instance duplicate "$INST" "Audit Copy"
run "instance rename" instance rename "Audit Copy" "Audit Copy 2"
run "instance set" instance set "$INST" --max-mem 1024
run "instance delete" instance delete "Audit Copy 2"
run "instance shortcut" instance shortcut "$INST"
run "account list" account list
run "account add-offline (dup)" account add-offline Auditor
run "account switch" account switch Auditor
run "account rename" account rename Auditor Auditor2
run "account switch back" account switch Auditor2
run "account remove (active)" account remove Auditor2
run "launch (missing inst)" launch nope
run "java" java
run "launch-options show" launch-options show "$INST"
run "update (check only)" update
run "completions bash" completions bash
run "completions zsh" completions zsh
run "completions fish" completions fish
run "completions elvish" completions elvish
run "completions powershell" completions powershell
run "local-server list" local-server list
run "logs-share (no file)" logs-share nope
run "notify-test" notify-test
run "bedrock-official" bedrock-official
run "lock pin" lock pin "$INST"
run "lock check" lock check "$INST"
run "sync-options (missing)" sync-options nope nope2
run "ping (bad host)" ping nonexistent.invalid
run "worlds" worlds "$INST"
run "worlds (missing)" worlds nope
run "server-list list" server-list "$INST" list
run "server-list add" server-list "$INST" add test.local "Test"
run "server-list list 2" server-list "$INST" list
run "server-list remove" server-list "$INST" remove Test
run "backup-list" backup-list "$INST"
run "backup (no worlds)" backup "$INST" "NoWorld"
run "restore (missing)" restore "$INST" nope.zip
run "backup-auto" backup-auto "$INST" --every-hours 24
run "backup-prune" backup-prune "$INST" "NoWorld" --keep 3
run "screenshots" screenshots "$INST"
run "mods list" mods list "$INST"
run "mods loadouts list" mods loadouts "$INST" list
run "mods loadouts save" mods loadouts "$INST" save empty
run "mods loadouts apply" mods loadouts "$INST" apply empty
run "mods loadouts delete" mods loadouts "$INST" delete empty
run "clean" clean
run "activity" activity
run "uri (bogus)" uri "koko://bogus"
run "import (missing)" import /nonexistent
run "pack-update (no inst)" pack-update nope
run "pack-rollback --list" pack-rollback --list "$INST"
run "setup" setup
run "export (vanilla)" export "$INST" /tmp/audit-export.mrpack
run "crash-report" crash-report "$INST" /tmp/audit-crash.zip
run "components" components "$INST"
run "logs list" logs "$INST" --list
run "analyze" analyze "$INST"
rm -f /tmp/audit-export.mrpack /tmp/audit-crash.zip

echo
echo "PASS=$pass FAIL=$fail"
if [ $fail -gt 0 ]; then printf 'failed: %s\n' "${FAILED[@]}"; exit 1; fi
