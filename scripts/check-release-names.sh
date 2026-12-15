#!/usr/bin/env bash
# Fail before publishing when a packaged file does not carry this release's number.
#
# 0.0.95 shipped a deb, rpm, AppImage, flatpak and Windows installer named 0.0.94 because the
# version was written by hand in the build file. This walks the files that will be attached and
# refuses the release if one of them cannot say which release it is.
#
# Two kinds of file legitimately carry no version: the two plain binaries (they are named for the
# platform, and their checksums sit beside them) and the checksum files themselves.
#
# Usage: scripts/check-release-names.sh <version> [dist-dir]
set -u
v="${1#v}"
dist="${2:-dist}"
bad=0
while IFS= read -r f; do
  b=$(basename "$f")
  case "$b" in
    kokomc-linux-x86_64|kokomc-windows-x86_64.zip|SHA256SUMS*) continue ;;
  esac
  case "$b" in
    *"$v"*) echo "ok   $b" ;;
    *) echo "::error file=$b::does not carry the release number $v"; bad=1 ;;
  esac
done < <(find "$dist" -type f | sort)
exit "$bad"
