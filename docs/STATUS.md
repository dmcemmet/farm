# Status

Version 1.4. All systems, places and people are in, and the story can be finished. What comes next is in the [roadmap](ROADMAP.md).

## Tested, and how

| | |
|---|---|
| Rules, content, story | Unit tests and scripted play |
| Keyboard, mouse, trackpad, controller logic | Scripted play with synthetic input |
| Graphics card renderer | Every scene compared with the reference, on Mesa's software Vulkan driver |
| Real window on Linux | Smoke test on a virtual X display, both renderers |
| Long play | `harness live`: four towns played for a year each by a player with no hands on them, in Polish, checking the world every game hour |
| Windows and macOS | Built and tested by GitHub on every change, without a window |
| Polish | Every scene is drawn in Polish and any English left over fails the build; every line read through, then spell-checked. No other native reader has been over it |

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
2. Balance. The mine is measured with a simulated player (see [DESIGN](DESIGN.md)); real ones will differ.
3. Signing for macOS and Windows, and a Flatpak. Until then both systems warn before the first start.
4. Key rebinding. Today, remap through Steam Input or the operating system.

## Installing and updating

Releases are on [GitHub](https://github.com/dmcemmet/farm/releases), for Windows and Linux. Macs have 0.2.3, and get nothing newer for now because there is no build machine to be had for them.

The installer and the updater are also tested on Linux against make-believe releases: good files, damaged ones, ones that won't start, rolling back and removing. "Add to Steam" on a real Deck **has not been run yet**.
