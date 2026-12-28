#!/usr/bin/env bash
# Installs, updates or removes Lanterns of Wickmere on a Steam Deck or any 64-bit Linux PC.
#
#   curl -fsSL https://raw.githubusercontent.com/dmcemmet/farm/main/install.sh | bash
#
# Options (after `bash -s --` when piping):
#   --steam       add it to Steam without asking      --no-steam   don't ask
#   --rollback    go back to the version before       --uninstall  remove the game, keep the saves
#
# Everything goes in your home folder. It never needs a password, and SteamOS updates leave it alone.
set -euo pipefail

main() {
    local base=${WICKMERE_URL:-https://github.com/dmcemmet/farm/releases}
    local file=wickmere-linux-x86_64
    local data=${XDG_DATA_HOME:-$HOME/.local/share}
    local dir=$HOME/.local/opt/wickmere
    local bin=$HOME/.local/bin/wickmere
    local entry=$data/applications/wickmere.desktop
    local icon=$data/icons/hicolor/256x256/apps/wickmere.png
    local steam=ask action=install

    for a in "$@"; do
        case $a in
            --steam) steam=yes ;;
            --no-steam) steam=no ;;
            --uninstall) action=uninstall ;;
            --rollback) action=rollback ;;
            *) die "Unknown option: $a" ;;
        esac
    done
    [ "$(id -u)" != 0 ] || die "Run this as yourself, not as root."

    case $action in
        uninstall)
            rm -f "$dir/wickmere" "$dir/wickmere-old" "$dir/wickmere-new" "$dir/in-steam" "$entry" "$icon"
            if [ -L "$bin" ]; then rm -f "$bin"; fi
            rmdir "$dir" 2>/dev/null || true
            say "Removed. Your farms are still in $data/wickmere."
            say "If you added the game to Steam, remove it there too."
            return ;;
        rollback)
            [ -f "$dir/wickmere-old" ] || die "There is no earlier version to go back to."
            mv "$dir/wickmere" "$dir/wickmere-swap"
            mv "$dir/wickmere-old" "$dir/wickmere"
            mv "$dir/wickmere-swap" "$dir/wickmere-old"
            say "Back to $("$dir/wickmere" --version). To stay on it, set Updates to 'Ask first' in the game's settings."
            return ;;
    esac

    [ "$(uname -s) $(uname -m)" = "Linux x86_64" ] || die "This is for 64-bit Linux. Other systems: $base"
    local c; for c in curl sha256sum; do command -v "$c" >/dev/null || die "Please install $c first."; done

    local list version sha
    say "Looking for the newest version..."
    list=$(get "$base/latest/download/manifest.txt") || die "Couldn't reach $base. Is there a release yet?"
    version=$(sed -n '1s/^version \([0-9][0-9]*\.[0-9][0-9]*\.[0-9][0-9]*\)$/\1/p' <<<"$list")
    sha=$(awk -v f="$file" '$3 == f { print $1 }' <<<"$list")
    if [ -z "$version" ] || [ ${#sha} != 64 ]; then die "The release list doesn't make sense. Nothing was changed."; fi

    mkdir -p "$dir" "${bin%/*}" "${entry%/*}" "${icon%/*}"
    if [ -f "$dir/wickmere" ] && [ "$(sha256sum <"$dir/wickmere" | cut -d' ' -f1)" = "$sha" ]; then
        say "Version $version is already here."
    else
        say "Downloading version $version..."
        trap 'rm -f "$HOME/.local/opt/wickmere/wickmere-new"' EXIT
        get "$base/download/v$version/$file" -o "$dir/wickmere-new" || die "The download didn't work. Nothing was changed."
        [ "$(sha256sum <"$dir/wickmere-new" | cut -d' ' -f1)" = "$sha" ] || die "The download was damaged. Nothing was changed."
        chmod 755 "$dir/wickmere-new"
        [ "$("$dir/wickmere-new" --version 2>/dev/null)" = "wickmere $version" ] || die "This version won't run on this system. Nothing was changed."
        if [ -f "$dir/wickmere" ]; then mv -f "$dir/wickmere" "$dir/wickmere-old"; fi
        mv -f "$dir/wickmere-new" "$dir/wickmere"
    fi
    ln -sfn "$dir/wickmere" "$bin"
    get "$base/download/v$version/wickmere.png" -o "$icon" || say "(The icon didn't arrive. The game doesn't mind.)"
    cat >"$entry" <<EOF
[Desktop Entry]
Type=Application
Name=Lanterns of Wickmere
Comment=A small farm, a forgetful village, and a light that went out
Exec="$dir/wickmere"
Icon=$icon
Terminal=false
Categories=Game;
EOF
    chmod 755 "$entry"
    if command -v update-desktop-database >/dev/null; then update-desktop-database -q "${entry%/*}" 2>/dev/null || true; fi

    if command -v steamos-add-to-steam >/dev/null && [ ! -e "$dir/in-steam" ]; then
        if [ "$steam" = ask ]; then
            steam=no
            # the script itself may be arriving on standard input, so ask the terminal
            if { exec 3<>/dev/tty; } 2>/dev/null; then
                printf 'Add it to Steam, so it shows in Game Mode? [Y/n] ' >&3
                local answer=; read -r answer <&3 || answer=n
                case $answer in [nN]*) ;; *) steam=yes ;; esac
                exec 3>&-
            fi
        fi
        if [ "$steam" = yes ] && steamos-add-to-steam "$entry"; then
            touch "$dir/in-steam"
            say "Handed to Steam. If it isn't in your library, right-click the game in the menu and choose Add to Steam."
        fi
    fi
    say "Done. Lanterns of Wickmere $version is in your menu under Games."
}
get() { local u=$1; shift; curl -fsSL --connect-timeout 15 --retry 2 "$@" "$u"; }
say() { printf '%s\n' "$*"; }
die() { printf '%s\n' "$*" >&2; exit 1; }

# last line, so a download cut short does nothing
main "$@"
