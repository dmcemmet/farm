#!/usr/bin/env bash
# Lists the files in the current folder for the updater and install.sh: manifest.sh VERSION
set -euo pipefail
echo "version $1"
for f in *; do [ "$f" = manifest.txt ] || echo "$(sha256sum <"$f" | cut -d' ' -f1) $(wc -c <"$f" | tr -d ' ') $f"; done
