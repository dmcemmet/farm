#!/usr/bin/env bash
# Lists the files in the current folder for the updater and install.sh, after what is new: manifest.sh VERSION
set -euo pipefail
echo "version $1"
"$(dirname "${BASH_SOURCE[0]}")/notes.sh" "$1" | sed -n 's/^- /note /p'
for f in *; do [ "$f" = manifest.txt ] || echo "$(sha256sum <"$f" | cut -d' ' -f1) $(wc -c <"$f" | tr -d ' ') $f"; done
