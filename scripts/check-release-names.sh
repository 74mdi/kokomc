#!/usr/bin/env bash
# Fail before publishing when a packaged file does not carry this release's number.
#
# 0.0.95 shipped a deb, rpm, AppImage, flatpak and Windows installer named 0.0.94 because the
# version was written by hand in the build file. This walks the files that will be attached and
# refuses the release if one of them cannot say which release it is.
#
# The files that may carry no version are listed, with a reason each, in
# scripts/release-names-allowlist.txt beside this script. Adding an artifact means adding a line
# there, not reading a failure and guessing.
#
# Usage: scripts/check-release-names.sh <version> [dist-dir]
set -u
v="${1#v}"
dist="${2:-dist}"
allow="$(dirname "$0")/release-names-allowlist.txt"
bad=0
while IFS= read -r f; do
  b=$(basename "$f")
  skip=0
  if [ -f "$allow" ]; then
    while IFS=$'\t' read -r pat _why; do
      case "$pat" in
        ''|'#'*) continue ;;
      esac
      # shellcheck disable=SC2254
      case "$b" in $pat) skip=1; break ;; esac
    done < "$allow"
  fi
  [ "$skip" = 1 ] && continue
  case "$b" in
    *"$v"*) echo "ok   $b" ;;
    *) echo "::error file=$b::does not carry the release number $v"; bad=1 ;;
  esac
done < <(find "$dist" -type f | sort)
exit "$bad"
