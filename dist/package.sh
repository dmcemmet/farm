#!/usr/bin/env bash
# Builds this system's release files into dist/out. The bare programs are what the updater fetches.
set -euo pipefail
cd "$(dirname "$0")/.."
version=$(sed -n 's/^version = "\(.*\)"/\1/p' Cargo.toml | head -n 1)
out=$PWD/dist/out; rm -rf "$out"; mkdir -p "$out"
tmp=$(mktemp -d); trap 'rm -rf "$tmp"' EXIT
case $(uname -s) in
    Linux)
        cargo build --release --locked -p wickmere
        cp target/release/wickmere "$out/wickmere-linux-x86_64"
        cp docs/img/icon.png "$out/wickmere.png"
        mkdir "$tmp/wickmere"; cp target/release/wickmere README.md docs/CONTROLS.md docs/img/icon.png "$tmp/wickmere/"
        tar -C "$tmp" -czf "$out/wickmere-linux-x86_64.tar.gz" wickmere ;;
    Darwin)
        export MACOSX_DEPLOYMENT_TARGET=11.0
        for t in aarch64-apple-darwin x86_64-apple-darwin; do rustup target add $t; cargo build --release --locked -p wickmere --target $t; done
        exe=$out/wickmere-macos-universal
        lipo -create -output "$exe" target/{aarch64,x86_64}-apple-darwin/release/wickmere
        codesign --force --sign - "$exe"   # no developer certificate; Apple silicon won't run it with none at all
        app="$tmp/Lanterns of Wickmere.app"; mkdir -p "$app/Contents/MacOS" "$app/Contents/Resources" "$tmp/i.iconset"
        cp "$exe" "$app/Contents/MacOS/wickmere"
        for s in 16 32 128 256; do sips -z $s $s docs/img/icon.png --out "$tmp/i.iconset/icon_${s}x$s.png" >/dev/null; done
        iconutil -c icns "$tmp/i.iconset" -o "$app/Contents/Resources/wickmere.icns"
        cat >"$app/Contents/Info.plist" <<EOF
<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0"><dict>
<key>CFBundleExecutable</key><string>wickmere</string>
<key>CFBundleIdentifier</key><string>io.github.dmcemmet.wickmere</string>
<key>CFBundleName</key><string>Lanterns of Wickmere</string>
<key>CFBundleIconFile</key><string>wickmere</string>
<key>CFBundlePackageType</key><string>APPL</string>
<key>CFBundleShortVersionString</key><string>$version</string>
<key>CFBundleVersion</key><string>$version</string>
<key>LSMinimumSystemVersion</key><string>11.0</string>
<key>LSApplicationCategoryType</key><string>public.app-category.games</string>
<key>NSHighResolutionCapable</key><true/>
</dict></plist>
EOF
        ditto -c -k --keepParent "$app" "$out/wickmere-macos.zip" ;;
    MINGW* | MSYS* | CYGWIN*)
        cargo build --release --locked -p wickmere
        cp target/release/wickmere.exe "$out/wickmere-windows-x86_64.exe"
        mkdir "$tmp/wickmere"; cp target/release/wickmere.exe README.md docs/CONTROLS.md "$tmp/wickmere/"
        (cd "$tmp" && 7z a -tzip wickmere.zip wickmere >/dev/null); mv "$tmp/wickmere.zip" "$out/wickmere-windows-x86_64.zip" ;;
    *) echo "No recipe for $(uname -s)" >&2; exit 1 ;;
esac
# the file the updater will fetch has to start and know its own version
for p in "$out"/wickmere-{linux-x86_64,macos-universal,windows-x86_64.exe}; do
    [ ! -f "$p" ] || [ "$("$p" --version | tr -d '\r')" = "wickmere $version" ] || { echo "$p doesn't report $version" >&2; exit 1; }
done
ls -l "$out"
