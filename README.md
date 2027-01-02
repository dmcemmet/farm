# Lanterns of Wickmere

![Lantern Head at dusk](docs/img/title.png)

A farming game about a town that has been getting darker for thirty years, and the person who inherits the farm at the edge of it. You grow things, make friends, go down the mine, and find out why the great lantern on the headland went out.

It takes after *Stardew Valley* and *Fields of Mistria*, and leans towards the second: a jump button, swimming off any shore, a town that ranks up as you help it, perks bought with Essence, a little magic, and a story with a spirit in it.

Written in Rust for **Windows, macOS, Linux and Steam Deck**. All artwork, music and sound is made by code in this repository; there are no image or audio assets to download.

Playable in **English and Polish** (*po polsku!*). The game follows your system's language; Settings has a switch.

> **State of play:** a playable prototype with its designs mostly settled. It has been run on Linux with a software graphics driver. It compiles for Windows and macOS but **has not been played on them, on a real graphics card, or on a Steam Deck**. See [what is and isn't tested](docs/STATUS.md).

## Contents

- [Play it](#play-it) · [The story](#the-story) · [The farm](#the-farm) · [The town](#the-town) · [The wilds](#the-wilds) · [The mine](#the-mine) · [Festivals](#festivals) · [Controls](#controls) · [Easy on the battery](#easy-on-the-battery) · [For developers](#for-developers)

## Play it

**Steam Deck and Linux.** On a Deck, switch to Desktop Mode, open Konsole and run:

```sh
curl -fsSL https://raw.githubusercontent.com/dmcemmet/farm/main/install.sh | bash
```

It installs into your home folder without a password, adds a menu entry, and offers to add the game to Steam. Run it again to update. Add `-s -- --rollback` after `bash` to go back a version, or `-s -- --uninstall` to remove the game and keep your farms.

**Windows.** Take the zip from the [latest release](https://github.com/dmcemmet/farm/releases/latest). The program isn't signed, so Windows asks before the first start.

**macOS.** The last version with a Mac download is [0.2.3](https://github.com/dmcemmet/farm/releases/tag/v0.2.3). For anything newer, [build it from source](#from-source).

Released versions look for a newer one once a day, fetch it while you play, and start it the next time. *Settings → Updates* can make it ask first or turn it off; the *Updates* page there checks on the spot, says what is new and restarts into it.

### From source

You need [Rust](https://rustup.rs) 1.90 or newer (`rustup update stable`). On Debian, Ubuntu and relatives, also:

```sh
sudo apt install libasound2-dev libudev-dev
```

Then, on any system:

```sh
cargo run --release -p wickmere
```

| | Saves are kept in |
|---|---|
| Windows | `%APPDATA%\Wickmere` |
| macOS | `~/Library/Application Support/Wickmere` |
| Linux, Steam Deck | `~/.local/share/wickmere` |

The game saves when you sleep, when you leave and now and then in between. It picks up exactly where you stopped, and keeps a spare from the start of the day. `WICKMERE_DIR` puts saves elsewhere. `--cpu` draws without a graphics card.

On a Steam Deck, follow the [controller setup](docs/CONTROLS.md#steam-deck).

## You

| Who you are | What you wear |
|---|---|
| ![](docs/img/title_create.png) | ![](docs/img/title_create_clothes.png) |

Before you move in you choose a name, gender, age and build, then a face, hair and clothes: twenty choices in all, from ten skins and twenty-two haircuts to a tool belt. All of it shows both on the farmer you walk about and on the portrait. Age greys the hair, lines the face and in the end bends the back. The wardrobe at home changes any of it later.

## The story

![Barnaby welcoming you to the farm](docs/img/talk.png)

Your great-aunt Odile kept Wickfield Farm alone for thirty years, and has left it to you. She was very exact about it. On the headland past the harbour stands the Long Lantern, a lighthouse that hasn't been lit since before most people can remember, and nobody quite wants to say why.

On an early night a lantern-moth called Vesper wakes in the Whisperwood. The lantern had four flames. Each can be coaxed back with an offering, and each brings a memory with it. The last thing you need is at the hundredth floor of the mine.

It unfolds over five acts and a finale at whatever pace you farm. Then the town has a story of its own to get on with, ten years long: ships, a flood, an election, a drought, homecomings and goodbyes, played out in animated scenes.

There are older things to find, too: a lamp that the lamplighter walks past, a ship on the rocks with one letter left of her name, a hall under the sixtieth floor of the mine where somebody kept a light long before anybody built a tower, and, past the thorns behind the witch's cottage, a place that the Whisperwood is named after. That one keeps you waiting for a year. And on quiet evenings in the fall there's a bell south of the wood that only you seem to hear.

![An old stone house in a clearing, with a figure on either side of the door](docs/img/hush_court.png)

![A frozen fen: a boardwalk round a drowned village green, and two holes cut in the ice](docs/img/fen_ice.png)

![The night of the flood](docs/img/cut_flood.png)

<img src="docs/img/cast.png" alt="Portraits of all forty-six neighbours" width="100%">

**Forty-four people** live here, once you've made room for them. Each has a home, a daily routine that changes with weekday, weather and season, a birthday, tastes, and things to say that change as they come to know you. Eight can be courted and married. Portraits are the neighbours' own sprites seen close up, and have six moods.

**A hundred conversations each, and more.** Everybody has their own way of speaking and their own ten-chapter story, told a little at a time as you grow close: somebody is grieving, somebody is secretly in love, somebody is thinking of leaving. Your answers matter to them and to each other, there are no wrong ones, and nothing is ever missed by being busy. They gossip among themselves, go fishing together on their days off, and pin up small jobs that grow out of their own lives.

| Fridays at the inn | Notices from the neighbours |
|---|---|
| ![Dancing at the Lantern Rest](docs/img/inn_friday.png) | ![Three cards on the inn's board](docs/img/ui_notices.png) |

## The farm

A farm a few good years in, through the seasons:

| Spring | Summer |
|---|---|
| ![Spring](docs/img/sample_spring.png) | ![Summer](docs/img/sample_summer.png) |
| **Fall** | **Winter** |
| ![Fall](docs/img/sample_fall.png) | ![Winter](docs/img/sample_winter.png) |

- **51 crops** across four seasons, winter included. Some climb trellises, some regrow, all have quality. Fruit trees too.
- Till, water, fertilise. Upgraded hoes and cans charge up to work a wider patch, and seven kinds of sprinkler do it for you, from a row to a rain tower.
- **Eight kinds of animal**, from chickens to alpacas, each in several coats. Pet them, feed them, let them out in good weather.
- Kegs, preserve jars, furnaces, looms and bee houses turn one thing into a dearer thing.
- Odile's barn and coop are ruins. The farmhouse has a leaking roof, a hole in the floor, boarded windows and a cold hearth. Mend them with timber, stone and gold as you find it, then have Bram make them bigger.

![The old coop and barn on the first morning, boarded up with holes in their roofs](docs/img/farm_ruins.png)

| The orchard | The pasture |
|---|---|
| ![Fruit trees in rows, with beehives between them](docs/img/farm_orchard.png) | ![Animals by the coop and barn](docs/img/farm_pasture.png) |

<img src="docs/img/items.png" alt="Every item in the game" width="100%">

## The town

![The Long Lantern lit again, out on the headland](docs/img/town_lantern.png)

Wickmere is a harbour town. Straight streets run from the river to the quay, round a paved square with a fountain at its centre, a hedged rose garden on one side and a playground on the other. There are eighteen buildings to walk into, among them a florist who only wants what is in season, a post office that sends birthday cards, a tea room full of books, a schoolroom, a chandlery that sells bait and the morning's catch, and the lamp-keeper's house below the lighthouse. Fish the river at one end of town and the sea at the other.

| The square | The quay |
|---|---|
| ![The fountain in the square](docs/img/town_square.png) | ![A trading ketch at the quay](docs/img/town_quay.png) |
| **The tea room** | **School** |
| ![The Dog-Eared Page](docs/img/tearoom.png) | ![A lesson at the schoolhouse](docs/img/school.png) |

| Saturday market | After dark |
|---|---|
| ![Market stalls](docs/img/town_market.png) | ![Lamps in the square](docs/img/town_night.png) |
| **By the river** | **Supper at the inn** |
| ![The river at dusk](docs/img/town_river_dusk.png) | ![The Lantern Rest](docs/img/inn.png) |

At dusk an old man with a ladder goes round and lights the lamps one at a time. The light changes through the day, shadows turn with the sun, and summer evenings are long while winter ones aren't.

| Dusk in summer | The same hour in winter |
|---|---|
| ![The square at dusk in summer](docs/img/dusk_summer.png) | ![The square at the same time in winter, already dark](docs/img/dusk_winter.png) |

Fill requests from the board and ship goods to earn renown. Renown raises the **town's rank**, and each of the ten ranks opens something: the mine gate, better stock, finer upgrades.

### Mending it

The winter the lantern went out, storms took the roofs and half the town left up the coast. You arrive to dark street lamps, a dry fountain and boarded windows. As the town grows, notices go up one at a time at ten places. Bring timber, stone and gold in whatever amounts you have, then lend a hand on the scaffolding to finish sooner.

Mended houses bring people home: a bookseller, a schoolteacher, a fishing family, a clockmaker and a painter. Later come two things the town never had, a bakery and a bandstand. Everyone who moves in has a routine, opinions and a birthday.

| Before | During | After |
|---|---|---|
| ![A boarded-up house with holes in its roof](docs/img/ruin_tearoom.png) | ![The timber frame of a new bakery](docs/img/raise_bakery.png) | ![The bakery, open](docs/img/town_bakery.png) |

| The notice | The bandstand |
|---|---|
| ![What the net loft still needs, and who is waiting to move in](docs/img/ui_works.png) | ![The bandstand in autumn](docs/img/town_bandstand.png) |

The museum has five rooms, and everything you give it stands there on display: relics, ores and gems, fish, wild plants, and forty insects to catch in a net. The smith improves tools, the carpenter improves buildings, the shop's stock follows the seasons, and a travelling merchant comes on Saturdays.

| Trading | Neighbours |
|---|---|
| ![The general store](docs/img/ui_shop.png) | ![The neighbours page](docs/img/menu_people.png) |
| **Your bag** | **Skills** |
| ![The bag](docs/img/menu_bag.png) | ![The skills page](docs/img/menu_skills.png) |

![The town on the map page](docs/img/map_town.png)

## The wilds

| The Whisperwood | Lampwater Beach |
|---|---|
| ![A witch's hut in the woods](docs/img/forest_hut.png) | ![The beach](docs/img/beach.png) |
| **Hollow Ridge** | **Fishing** |
| ![The mine gate on the ridge](docs/img/mountain.png) | ![Reeling in a fish](docs/img/fishing.png) |

| The Teeth | The lamplighter |
|---|---|
| ![A shipwreck on black rocks](docs/img/teeth.png) | ![An old man on a ladder, lighting a street lamp](docs/img/lamplighter.png) |

![Willows round the witch's pond in autumn](docs/img/forest_pond.png)

Ten kinds of tree grow wild, in stands: willows by water, spruce and pine on the heights, hawthorn that flowers in spring and carries berries through the snow. Forage changes with the season. Fish show as shadows in the water, so cast just ahead of them, then play it on the line: let it run, lean the rod against it, and reel while it rests. Wild flowers and fruit turn into cordials, jams and wines, once a friend has told you how. Any shore is a place to swim, and there are things to dive for.

## The mine

| Upper Hollows | Deeproot |
|---|---|
| ![](docs/img/mine_1.png) | ![](docs/img/mine_3.png) |
| **Cinderways** | **Lantern Ruins** |
| ![](docs/img/mine_4.png) | ![](docs/img/mine_5.png) |

A hundred floors in five regions, laid out afresh each visit. Break rock to find the way down; a lift stops every fifth floor; a seal every twentieth wants an offering. Ore, gems, relics and **sixteen monsters** that hop, stalk, shoot, hide or fade. Old packs, urns and strongboxes are worth a search: eighteen weapons and five charms are down there, and letters from the people who worked it. Pass out and you wake at home, somewhat the worse for it.

| A spin with the Ember Brand | The Tide Caller |
|---|---|
| ![](docs/img/fight_fire.png) | ![](docs/img/fight_wand.png) |

**Fighting** is about watching. Every monster shows what it is about to do, and has to catch its breath afterwards. Knives, swords, hammers, spears and staffs each have their own row of blows and a charged one, twenty-three weapons in all; some burn, freeze, throw sparks, send shots back or find their own way. Each stretch of the mine has weapons that match it: strongboxes hold them, Emeric makes a few, and one waits at the very end.

Doing things well leaves **Essence**, which buys 27 perks and fuels four spells.

## Festivals

| The Blossom Dance | Drifting Lights |
|---|---|
| ![](docs/img/festival.png) | ![](docs/img/festival_lights.png) |

Nine a year, each with something to do: a hunt, a dance, a shared pot, a night of falling stars, floating lamps, a judged display, a night maze, an ice-fishing derby and a secret gift. Other events come unannounced, including meteors, auroras, weddings, and a few that wait for a later year.

The **[wiki](docs/wiki/README.md)** describes everything in the game: a page for each neighbour, every crop, fish, item and recipe, the shops, the mine, the festivals and the story. It gives everything away.

## Controls

| | Keyboard and mouse | Trackpad | Controller |
|---|---|---|---|
| Walk | WASD or arrows | click where to go | left stick, D-pad |
| Use tool, place, plant | left click, C | tap | X, right trigger |
| Talk, open, pick up | E, right click | two-finger tap | A |
| Jump, dive | Space | | B |
| Choose from the hotbar | 1–0, wheel | two-finger scroll | LB, RB, right stick |
| Bag · Map · Journal | Tab · M · J | two-finger double tap for the map | Y · View · R3 |
| Cast a spell | R | | LT |
| Zoom | + and − | pinch | |
| Pause | Esc | | Menu |

A plain left click also talks, opens and harvests when that is obviously what is under the pointer, so the game can be played with one button. Buttons on screen are drawn to match whatever you last touched, and Settings has a page of them. Controllers have four layouts, one of them close to Stardew Valley on a Switch. [Everything else, including the Steam Deck's two trackpads](docs/CONTROLS.md).

| Keyboard and mouse | Controller |
|---|---|
| ![The controls page for a keyboard](docs/img/controls_keys.png) | ![The controls page for a controller](docs/img/controls_xbox.png) |

![Steam Deck at 1280 by 800](docs/img/deck_play.png)

## Easy on the battery

While you play, the game draws every picture your screen can show, up to 120 a second, so nothing on it ever stutters. That costs little: each picture is a short list of sprites. With a menu open it soon settles down to a handful of updates, and with a menu open in the background to none. A paused audio stream is really paused.

For a longer battery life, set *Power use* to *Balanced* or *Saver*. Then the game asks for only as many updates as the moment needs, and if a picture matches the last one **the graphics card is never woken**.

Measured by the harness on this repository's test machine; graphics driver work is not included.

| Situation | Updates/s | Pictures drawn/s | Game CPU per update |
|---|--:|--:|--:|
| Walking about the farm | 60 | 60 | 0.07 ms |
| Standing on a busy farm | 60 | 60 | 0.06 ms |
| The same, on Saver | 30 | 30 | 0.07 ms |
| Bag open for six seconds | 8 | 6 | 0.08 ms |
| Bag open, window in background | 0 | 0 | none |

On average each screen pixel is painted twice, menus included.

[How it works](docs/ARCHITECTURE.md#power).

## For developers

```sh
cargo test --release --workspace                # everything that needs no graphics card
cargo run --release -p harness -- all           # that, plus goldens, GPU parity and costs
cargo run --release -p harness -- shots farm    # look at any scene without playing to it
```

The harness plays the real game with synthetic keys, clicks, gestures and sticks, checks the artwork, compares 150 scenes with blessed pictures, confirms the graphics card draws exactly what the reference renderer does, and lets random input loose on it.

| Crate | |
|---|---|
| `crates/sim` | The rules and all content. No graphics, no clock, fully repeatable. |
| `crates/art` | Draws every sprite, building, portrait and tile. |
| `crates/game` | Scenes, interface, input meaning, music and sound. |
| `crates/gpu` | The wgpu renderer: Vulkan, Metal, DirectX 12, OpenGL. |
| `crates/app` | The window, controllers and speakers. |
| `crates/harness` | Plays, looks, compares, measures. |

Further reading: [Architecture](docs/ARCHITECTURE.md) · [Design and story](docs/DESIGN.md) · [Controls](docs/CONTROLS.md) · [Writing](docs/WRITING.md) · [Harness](docs/HARNESS.md) · [Wiki](docs/wiki/README.md) · [Releasing](docs/RELEASING.md) · [Status](docs/STATUS.md)
