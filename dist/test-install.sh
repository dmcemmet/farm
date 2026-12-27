#!/usr/bin/env bash
# Runs install.sh against a make-believe release in a throwaway home folder.
set -euo pipefail
cd "$(dirname "$0")/.."
T=$(mktemp -d); trap 'rm -rf "$T"' EXIT
mkdir -p "$T/home" "$T/tools" "$T/r/latest/download"
f=wickmere-linux-x86_64
release() { # version, what the program says
    mkdir -p "$T/r/download/v$1"
    printf '#!/bin/sh\necho "%s"\n' "$2" >"$T/r/download/v$1/$f"
    cp docs/img/icon.png "$T/r/download/v$1/wickmere.png"
    (cd "$T/r/download/v$1" && bash "$OLDPWD/dist/manifest.sh" "$1") >"$T/r/latest/download/manifest.txt"
}
# shellcheck disable=SC2016
printf '#!/bin/sh\necho "$1" >>"%s/steam"\n' "$T" >"$T/tools/steamos-add-to-steam"; chmod +x "$T/tools/steamos-add-to-steam"
printf '#!/bin/sh\necho 1000\n' >"$T/tools/id"; chmod +x "$T/tools/id"   # the script won't run as root, but some test machines do
run() { env -u XDG_DATA_HOME HOME="$T/home" PATH="$T/tools:$PATH" WICKMERE_URL="file://$T/r" bash -s -- "$@" <install.sh >"$T/log" 2>&1; }
says() { [ "$("$T/home/.local/bin/wickmere" --version)" = "wickmere $1" ] || { echo "FAIL: wanted $1"; cat "$T/log"; exit 1; }; }
refuses() { if run "$@"; then echo "FAIL: accepted"; cat "$T/log"; exit 1; fi; }
save=$T/home/.local/share/wickmere/save0.ron; mkdir -p "${save%/*}"; echo farm >"$save"

release 1.0.0 "wickmere 1.0.0"; run --steam; says 1.0.0
run --steam; [ "$(wc -l <"$T/steam")" = 1 ]                  # added to Steam once only
grep -q "^Exec=\"$T/home/.local/opt/wickmere/wickmere\"" "$T/home/.local/share/applications/wickmere.desktop"
release 1.1.0 "wickmere 1.1.0"; run --no-steam; says 1.1.0
run --rollback; says 1.0.0; run --rollback; says 1.1.0
release 1.2.0 "wickmere 1.2.0"; echo "# tampered" >>"$T/r/download/v1.2.0/$f"; refuses --no-steam; says 1.1.0
release 1.3.0 "cannot open shared object"; refuses --no-steam; says 1.1.0
echo "<html>" >"$T/r/latest/download/manifest.txt"; refuses --no-steam; says 1.1.0
[ ! -e "$T/home/.local/opt/wickmere/wickmere-new" ]
run --uninstall; [ ! -e "$T/home/.local/bin/wickmere" ]; [ ! -e "$T/home/.local/opt/wickmere" ]; [ "$(cat "$save")" = farm ]
echo "install.sh ok"
