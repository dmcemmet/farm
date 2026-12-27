# Releasing

1. Raise `version` under `[workspace.package]` in `Cargo.toml`, run any `cargo` command so `Cargo.lock` follows, and merge to `main`.
2. On GitHub: **Actions → release → Run workflow**. (Pushing a tag `v` + the version does the same.)

The workflow tests and builds on Linux, Windows and macOS, checks that each program starts and reports the right version, and publishes everything at once. If one system fails, nothing is published. A version can be released once.

| File | For |
|---|---|
| `wickmere-linux-x86_64.tar.gz`, `wickmere-windows-x86_64.zip`, `wickmere-macos.zip` | people |
| `wickmere-linux-x86_64`, `wickmere-windows-x86_64.exe`, `wickmere-macos-universal`, `wickmere.png` | the updater and `install.sh` |
| `manifest.txt` | the version, then a checksum, size and name for each file |

`dist/package.sh` makes one system's files in `dist/out`.

## How the game updates itself

`crates/app/src/update.rs`. The release workflow sets `WICKMERE_UPDATES` when it compiles, which gives the game an address to ask. Builds from source have none and never look.

Once a day at most, the game reads `manifest.txt` from the latest release. If the player accepts, the new program is fetched beside the old one with the system's `curl`, over HTTPS only. It replaces the old one if its checksum matches and it starts and reports the promised version. The old program stays beside it as `wickmere-old`.

The checksum guards against damaged downloads. It comes from the same place as the file, so what vouches for a release is the GitHub account that published it. Keep two-factor sign-in on.

## install.sh

Puts the program in `~/.local/opt/wickmere`, a link in `~/.local/bin`, and a menu entry and icon in `~/.local/share`. Saves live apart, in `~/.local/share/wickmere`, and are never touched. `dist/test-install.sh` runs it against a make-believe release.
