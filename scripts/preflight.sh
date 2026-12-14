#!/bin/bash
# Free space, before anything else.
#
# A full disk makes a green build look red (the compiler fails with a strange error) and turns
# a screenshot into a zero-byte file, which reads like the app crashed. Both happened on the
# build machine, and both cost time hunting a bug that was not there. This says "disk full" in
# one line instead.
#
# Usage: scripts/preflight.sh   (exit 2 when there is not enough room)
set -u
fail=0

check() {
    path="$1"
    need_mb="$2"
    label="$3"
    avail_mb=$(df -Pm "$path" 2>/dev/null | awk 'NR==2 {print $4}')
    if [ -z "${avail_mb:-}" ]; then
        echo "preflight: cannot read free space for $label ($path)"
        return
    fi
    if [ "$avail_mb" -lt "$need_mb" ]; then
        echo "preflight: disk full: $label has ${avail_mb} MB free and needs ${need_mb} MB"
        fail=1
    fi
}

check "${TMPDIR:-/tmp}" 500 "the temp filesystem"
check "$(cd "$(dirname "$0")/.." && pwd)" 2000 "the repository filesystem"

if [ "$fail" -eq 0 ]; then
    echo "preflight: enough room for a build and a screenshot run"
fi
exit "$fail"
