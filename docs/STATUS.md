# Status

Version 0.1: a playable prototype. All systems, places and people are in, and the story can be finished.

## Tested, and how

| | |
|---|---|
| Rules, content, story | Unit tests and scripted play |
| Keyboard, mouse, trackpad, controller logic | Scripted play with synthetic input |
| Graphics card renderer | Every scene compared with the reference, on Mesa's software Vulkan driver |
| Real window on Linux | Smoke test on a virtual X display, both renderers |
| Windows and macOS | Type-checked from Linux only. The workflow in `.github/workflows/ci.yml` builds and tests on both, but has not run yet: GitHub is refusing to start jobs until the account's billing is sorted out |

## Not tested yet

These need hardware the project hasn't been near:

- A real graphics card, and Metal or DirectX 12.
- A Steam Deck: performance, battery life, trackpads, Steam Input layout.
- Physical controllers, including rumble and button names.
- Trackpad gestures on a real Mac.
- How the music and sounds feel to a listener. Tests only confirm they play, don't clip and aren't silent.
- Battery use. The figures given are updates, pictures and CPU time, not watts.
- A whole playthrough by a person. Balance (prices, energy, monster strength) is set by reasoning and will need play.

## Next

1. A playtest on each system, starting with the Deck.
2. Balance.
3. More scenes for the villagers who can't be courted.
4. Signing for macOS and Windows, and a Flatpak. Until then both systems warn before the first start.
5. Key rebinding. Today, remap through Steam Input or the operating system.
6. Other languages. All text is in data files except the interface's own.

## Installing and updating

The installer and the updater are tested on Linux against make-believe releases: good files, damaged ones, ones that won't start, rolling back and removing. One full update has been clicked through in a real window. The release workflow, the Windows and macOS packages, and "Add to Steam" on a real Deck **have not been run yet**.
