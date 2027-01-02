# Controls

The game never asks which key was pressed. Every device is turned into the same short list of intentions (`Act` in `crates/game/src/input.rs`), and on-screen prompts follow whatever was touched last. With a keyboard and mouse, menus show mouse buttons while you point and keys while you use the keys, and both always work. Prompts can be fixed in Settings, which also has a page showing all of this. The buttons are drawn in `crates/art/src/keys.rs`.

## Keyboard

Keys go by position, so WASD is a cross on any layout.

| Key | In the world | In menus |
|---|---|---|
| WASD, arrows | walk | move the highlight |
| Shift | walk slowly | |
| E, F, Enter | talk, open, pick up, harvest | choose |
| C | use what you're holding; with a weapon, press to strike, hold and let go for a charged blow | |
| Space | jump; while walking in the mine, leap clear | |
| 1 to 0, `[` `]` | hotbar | |
| Tab, I | bag | close the bag |
| M, J | map, journal | go to that tab; again to close. In the journal, Enter on a finished job collects what it pays |
| R, Page Down | R casts; Shift+R changes spell | next tab |
| Q, Page Up | | previous tab |
| X | | half a stack, five at a time |
| Z | | sort the bag |
| Esc | pause | back |
| + and − | zoom | zoom |
| F11, Alt+Enter | full screen | full screen |

## Mouse

**Hold and walk.** Keep the use button down and walk along a row to till, sow or water it, or keep the talk button down to pick it. Standing still, holding a copper or better hoe or can gathers strength for a wider stroke instead. Faint corners show the tile a hoe or a can is about to work on.

**Out of reach.** Click a neighbour, a door, a ripe crop or a tile your tool has work on, up to eight tiles away, and the farmer walks up and does it. Keep the button down and move the pointer along a row, and the farmer follows it, working as they go. Any movement key calls it off. A faint square marks whatever a click would act on.

Left click uses the held item on the tile under the pointer. Walking on the keys doesn't change that. The keys (E, C) act on what you face, unless the pointer is on something within reach. Seeds, machines and decorations can go up to four tiles away, and corners mark the tile while you hold one. The hoe clears any shrub, flower, weed or tall grass as it tills, and the scythe and the axe clear them too. The watering can runs out: the bar on it shows what is left, and using it on a well, the pump or open water fills it. The pickaxe takes up tilled soil at a swing, and the farm's old paths a tile at a time over several blows. If that tile plainly wants something else (a neighbour, a ripe crop, a door), the click does that instead. Holding a gift, it gives it. Right click always talks or opens; in menus it takes half. The wheel turns the hotbar and scrolls lists. Hold left to charge an upgraded tool or a weapon. A blow goes towards the pointer; without one it goes towards the nearest monster.

## Arranging the house

Open the plan on the kitchen wall. With a mouse, click a piece to pick it up, click again to put it down, and right-click to turn it while you hold it or to put it away when you don't. With keys or a controller, move the frame with the stick, the D-pad or the movement keys; the prompts at the bottom show the button for each thing. The next-tab button opens the cupboard, where furniture waits to be put out, along with papers, floors and fittings.

## Fishing

Hold *use* to draw the rod back and let go to cast. When the float goes under, press *use*. Hold it to reel while the fish rests. When it runs, let go, or the line will part, and lean the rod against it with the stick, the keys or the pointer. The arrow by the float shows which way.

## Typing

Names are typed on the keyboard. On a Steam Deck, or with a controller in Steam, choosing a text box brings up Steam's own on-screen keyboard.

## Trackpads, and Macs in particular

- **Click to walk.** Click anywhere and the farmer finds the way, then does the obvious thing on arrival. On by default on macOS, optional elsewhere.
- **Two-finger scroll** turns the hotbar and scrolls lists. Distance adds up, so slow scrolling is precise.
- **Pinch** zooms by whole steps, so pixels stay square.
- **Two-finger tap** is the right button. **Two-finger double tap** opens the map.
- Everything can be reached with one-finger clicks alone.

Pinch and double tap come from macOS. Windows and Linux report trackpad scrolling but not always gestures; `+` and `−` do the same job.

## Controllers

There are four layouts, chosen at the bottom of the controller's page in Settings, Controls. The page and every prompt on screen change with them. They are in `crates/game/src/layout.rs`, and a test there checks that no layout leaves anything out of reach.

**Standard.** Xbox names; PlayStation, Steam Deck and Nintendo pads show their own.

| Button | In the world | In menus |
|---|---|---|
| Left stick, D-pad | walk | move the highlight |
| A | talk, open, pick up | choose |
| X, right trigger | use | half a stack, five at a time |
| B | jump | back |
| Y | bag | close the bag |
| LB, RB | hotbar | tabs |
| Right stick, flick | hotbar | |
| LT | cast; with L3 held, change spell | |
| View, Menu | map, pause | map tab, back |
| L3, R3 | walk slowly on or off, journal | |

**Valley.** Close to Stardew Valley on a Switch. Switch names, with Xbox in brackets.

| Button | In the world | In menus |
|---|---|---|
| Left stick, D-pad | walk | move the highlight |
| Right stick | move a pointer, to choose the tile to work on; walking on puts it away | scroll |
| A (A) | talk, open, pick up | choose |
| Y (X) | use | half a stack, five at a time |
| B (B) | bag | back |
| X (Y) | crafting | back |
| ZL, ZR (LT, RT) | hotbar | tabs |
| L, R (LB, RB) | cast, jump | |
| +, − (Menu, View) | bag, journal | close, journal tab |
| Right stick, pressed | map | map tab |
| Left stick, pressed | walk slowly on or off; held, L changes spell | |

L and R turn to another row of the bag in Stardew. The hotbar here is one row, and there is jumping and casting to do, so they do that. Pausing is on the last tab of the bag.

**Triggers.** As Standard, but the right trigger uses, the left trigger talks and picks up, and X casts. Both thumbs can stay where they are.

**Left-handed.** The standard layout in a mirror. The right stick walks, and the D-pad does what the lettered buttons do: down chooses and talks, right uses, left jumps and goes back, up opens the bag. The lettered buttons move the highlight. The left trigger uses and the right one casts.

**Nintendo controllers** have A on the right and B below. A is always yes, and B always back. If Steam's own *Use Nintendo Button Layout* is on, Steam swaps them as well: turn it off, or leave Button prompts on Automatic.

Rumble marks hits, bites and falling trees, and can be turned off.

## Steam Deck

The interface is laid out for 1280×800 and shows Deck prompts when it finds itself on one.

**Game Mode.** Steam reads the hardware and hands the game a gamepad and a mouse. Start from the *Gamepad with Mouse Trackpad* template and set:

| Control | Set to | Gives you |
|---|---|---|
| Right trackpad | As mouse; click = left mouse | point at the exact tile to till, plant or water; drag things about the bag |
| Left trackpad | Scroll wheel; click = right mouse | hotbar and lists; click to talk or halve a stack |
| L4 / R4 | Tab / M | bag / map under your fingers |
| L5 / R5 | Shift / R | walk slowly / cast |

Everything works from sticks and buttons alone too. Moving the pointer aims at the tile under it; touching the stick goes back to the tile in front of you.

**Desktop Mode without Steam.** The game reads both pads itself through the kernel's `hid-steam` driver: right pad moves the pointer and clicks, left pad scrolls. This needs read access to the input device under `/dev/input`.

The conversion from finger to gesture is covered by tests. **None of this has been tried on a real Deck yet.**
