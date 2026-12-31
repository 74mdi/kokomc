#!/usr/bin/env bash
# The words the help tree prints.
#
# A test that reads one string checks the sentence somebody thought of. This runs the binary and
# scans everything it can print as help: the manual page, which is generated from the whole command
# tree, and the top-level help. 0.1.159 shipped with "Offline profiles and Microsoft accounts" as the
# account command's own description because the sweep and the test both looked for the lowercase
# words; this looks at the output a person reads, in either case, and it does not need a list of
# subcommands to stay correct when one is added.
#
#   scripts/help-words.sh [binary]      (default: target/debug/kokomc)
set -uo pipefail
bin=${1:-target/debug/kokomc}
if [ ! -x "$bin" ]; then
  echo "help-words: no binary at $bin" >&2
  exit 2
fi

work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT

# The manual page is every subcommand's description and every argument's help in one place. The
# top-level help is read too, in case a command is left out of the manual page.
"$bin" man > "$work/man.txt" 2>/dev/null || { echo "help-words: $bin man failed" >&2; exit 2; }
"$bin" --help > "$work/help.txt" 2>/dev/null || { echo "help-words: $bin --help failed" >&2; exit 2; }
cat "$work/man.txt" "$work/help.txt" | tr 'A-Z' 'a-z' > "$work/all.txt"

fail=0
for word in "offline profile" "offline account" "offline name"; do
  if grep -n "$word" "$work/all.txt" > "$work/hit.txt"; then
    echo "help-words: FAIL: the help calls a profile \"$word\":" >&2
    head -3 "$work/hit.txt" | cut -c1-140 >&2
    fail=1
  fi
done

# "offline mode" is the network mode's word and it stays, so it is not in the list above. This line
# says the help still mentions it, which is how a person can tell the scan read something.
if grep -q "offline mode" "$work/all.txt"; then
  echo "help-words: offline mode still named in the help, as it should be"
fi

[ "$fail" -ne 0 ] && exit 1
echo "help-words: the help calls a profile local and offline only the network mode"
