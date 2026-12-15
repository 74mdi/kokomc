#!/usr/bin/env bash
# Write a SHA256SUMS file over the packaged files in a folder, leaving out the checksum files.
#
# The old line was `cd dist && sha256sum * > SHA256SUMS-<platform>.txt`, which lists the file it
# is writing as well: the shell creates that file before sha256sum runs, so each platform's sums
# carried a line giving the empty-file hash for its own name, and 0.0.97's merged SHA256SUMS.txt
# failed to verify on three such lines.
#
# Usage: scripts/write-checksums.sh <name> [dist-dir]   ->   dist/SHA256SUMS-<name>.txt
set -u
name="$1"
dist="${2:-dist}"
cd "$dist" || exit 1
out="SHA256SUMS-$name.txt"
: > "$out"
for f in *; do
  case "$f" in
    SHA256SUMS*) continue ;;
  esac
  [ -f "$f" ] || continue
  # sha256sum on Linux, shasum on macOS; the format is the same and `sha256sum -c` reads both.
  if command -v sha256sum >/dev/null 2>&1; then
    sha256sum "$f" >> "$out"
  else
    shasum -a 256 "$f" >> "$out"
  fi
done
