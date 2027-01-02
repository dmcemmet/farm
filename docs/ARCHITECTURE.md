# Architecture

```
 app ──▶ game ──▶ art ──▶ sim
  │        ▲       ▲
  └──▶ gpu─┼───────┘
 harness ──┘
```

**`sim`** holds the rules. `World::tick(dt, &Control)` moves everything on and pushes events (`Ev`) for anyone who wants to show or play them. It has its own random generator, reads no clock and touches no files, so the same seed and inputs always give the same farm. Content is plain text in `crates/sim/data`, parsed once at start; a typo there fails a test, not a player.

**`art`** draws. Every sprite is a function returning an `Img`. Sprites are drawn the first time they are asked for and packed into one 2048² atlas. World art is pixel art in one three-quarter projection; `bust.rs` builds the portraits from the walking sprites.

**`game`** turns a `World` and an `Input` into a `Frame`: two lists of quads (world and interface), a list of lights and an ambient colour. It knows nothing about windows or devices.

**`gpu`** and **`art::draw::raster_at`** both turn a `Frame` into pixels, and must agree.

**`app`** owns the window, controllers and speakers.

## Where things are

| Crate | Module | Holds |
|---|---|---|
| `sim` | `world/` | the clock, the state that is saved, the player's look, pack and skills |
| | `farm/` | crops and machines, `animals`, the `land` they stand on, `plots` for the buildings you place, and what happens at `night` |
| | `player/` | walking, `tools`, what is in the player's `hands`, and what they `interact` with |
| | `map/` | tiles and doors, the `outdoors` maps, the `interior` reader, and the brushes that `paint` them |
| | `works`, `reed`, `hill` | what the town mends, Reedmere, and the vineyard's year |
| | `mine/` | how `floors` are dug, the `fight` on them, and the `minds` of the monsters |
| | `npc`, `life`, `habits`, `lamps`, `tale`, `errand`, `event`, `festival`, `museum` | where people go, what they do there, how they get through a day, what they say, and the story |
| `art` | `props/`, `room/` | scenery outdoors and furniture indoors, by theme; both look a piece up by name |
| | `build/`, `ruin` | houses, one function each, and how they look broken |
| | `chars/`, `bust`, `life` | walking sprites with `head` and `hats`, portraits, and people at work |
| | `items/`, `crops/`, `critters`, `terrain` | icons, plants, animals and monsters, the ground |
| `game` | `view/` | turns the world into quads: `scenery`, `people`, `animals`, `fight`, `light` |
| | `menus/` | every screen, one function each; `foot` and `purse` draw what they share |

## Reading the code

`cargo doc --workspace --no-deps --open` shows every crate as a website. These are good places to begin:

| To understand | Begin at |
|---|---|
| what a game consists of | `sim::World`, then `World::tick` |
| what the data files turn into | `sim::data::Data` |
| a day, and the night after it | `World::pass_time`, `farm/night.rs`, `World::start_day` |
| how people get about | `World::schedule_npc`, `World::find_path`, `World::tick_npcs` |
| a scene | `sim::event::Scene`, `World::tick_scene`, and the top of `events.txt` |
| a monster | `sim::mine::Mon`, `World::tick_mine` |
| a picture | `art::canvas::Img`, and any function that returns one |
| a page of the menu | `game::ui::Cx`, `game::menus::run` |
| what a button does | `app/src/keys.rs` for the keyboard, `game::layout::Layout` for controllers |
| a frame | `Game::update`, `View::draw`, and the next section |

What comments are for:

- Every file begins with what it is for. Every type and every long function says what it is, and `crates/harness/tests/documented.rs` fails if one doesn't. Functions that draw one thing and are called after it are let off.
- A field gets a comment when its name leaves something open: the unit, where counting starts, what nought means, what it is a place in.
- A comment says why, or what you couldn't guess. It doesn't repeat the code.
- Several constants in a row can share the comment above the first.

## A frame

1. The shell gathers `Input`, calls `Game::update`, and gets sounds, rumble and a `Frame`.
2. The simulation runs in fixed 1/60 s steps. Presses that fall between steps wait for the next.
3. The frame is hashed. Same hash, same picture: nothing is drawn or presented, unless the game is keeping a steady pace (below).
4. Otherwise three passes: world at game resolution, lamps at game resolution (light in 24 visible steps, like older hardware), then both enlarged by a whole number and the interface drawn over them at full density.

The world and the interface each have a scale of their own (`Frame::scale`, `Frame::ui_scale`), always a whole number of pixels, and each is adjustable in the settings. Both start at about 270 lines, or 360 on screens taller than 1440p, which are finer rather than bigger (`settings.rs`). Something the interface draws on top of the world goes through `View::world_to_ui`.

The atlas records which parts changed and only those are uploaded. The ground of the current map is one baked picture on a second texture, replaced when its id changes. Ids are unique for the life of the program; when they weren't, a new game showed the title screen's grass indoors.

If no graphics adapter works, the reference renderer draws to the window through shared memory.

## Pace

In play, and for two seconds after the last touch in a menu, the game is *steady* (`Game::steady`): every picture is presented, changed or not, and the display does the timing. Waking by our own clock just before each refresh meant missing one now and then, and slowing down whenever little moved made the frame rate wander.

| Measure | Where |
|---|---|
| One picture for each refresh up to 125 Hz, an even share above that | `pace::rate` |
| The time between pictures is rounded to whole refreshes, so each holds the same number of steps | `pace::even` |
| Between two 1/60 s steps, whoever is walking is drawn a little further on | `Game::lean` |
| What flies, runs or falls goes by the exact time; drawings change by a clock of sixteenths | `View::now`, `world_t` |

*Balanced* and *Saver* give this up for the measures below.

## Power

| Measure | Where |
|---|---|
| Identical frames are never drawn | `Frame::hash`, `App::tick` |
| Animation moves in 1/16 s steps, so most frames *are* identical | `Game::play` |
| The world stands still behind a menu | `world_t` |
| Update rate follows what's happening | `Game::set_pace` |
| Maps next door are drawn on a spare thread before you reach them | `View::look_ahead` |
| Shadows are drawn only where they show | `Cx::under` |
| The loop sleeps until the next update or input | `App::about_to_wait` |
| The low-power adapter is preferred, with vsync and one frame queued | `Gpu::new`, `surface_config` |
| Hidden windows draw nothing; unfocused ones drop to 8 updates/s or stop | `App::step` |
| Sound pauses when silent or unfocused | `speaker.rs` |
| The controller thread blocks in the operating system | `pads.rs` |

Settings → Power use: *Automatic* (steady in play, 6 in menus at rest), *Full speed* (steady everywhere), *Balanced* (40/30/15), *Saver* (30/10).

## Sound

`game::audio` is a synthesiser. Effects are short recipes of tones and filtered noise, rendered once and kept. The pieces of music are written as scale degrees and played by a sequencer, all but one: the fight under the Mausoleum is arranged part by part in `audio/hunt.rs`, in twelves, with drums, a hurdy-gurdy, fiddles and a choir made of sawtooth waves put through two resonances; a four-note figure, the lantern theme, runs through most of them. The audio callback receives messages over a channel and takes no locks.

## Beds left empty, and wild things

`Soil.wild` counts from 0 to 3 as grass takes an empty bed back; one step more and it is gone (`farm/night.rs`). Edges go faster, winter stops it, and seeds or a hoe set it to 0. It has its own dice, so nothing else that night depends on it.

Who lives on a map is in the `KIN` table in `view/wild.rs`: hours, chance in each season, and how many. `passing` does the same for birds and bats overhead. Both are only drawn, never saved.

## Saves

RON text, written to a temporary file and then renamed. The game saves when you sleep, when you leave for the title screen or the desktop, when the window closes or loses focus, and on the way through a door if the last save is more than a minute and a half old. It takes under a millisecond. The save from the start of the day is also kept as `.bak`, and is loaded if the other can't be read.

A save has two parts. The first is `World`: everything that lasts, such as quests, neighbours' jobs, scenes seen, lines heard, friendships and the farm. The second, `world/moment.rs`, is whatever is going on right then: the line a scene or a talk has got to, a festival contest, the floor of the mine and its monsters, and where everybody is. If an update has come in between or it can't be read, the world opens without it and an interrupted scene plays again. **New state that must survive goes in one of the two**: anything marked `#[serde(skip)]` and not in `Moment` is forgotten. `crates/sim/tests/saves.rs` checks it.

## Languages

The game thinks in English. Rules, saves and scripts never see a translation; `sim::lang::tr` swaps words at the moment they are drawn. Whole strings are looked up in a catalogue, and strings with something filled in are matched against patterns such as `You need {n} {}.`

`sim/data/pl` mirrors the English data files line for line, so new English text needs a new line there; `ui.txt` holds everything else as `English = Polish`. `{łeś|łaś}` picks by the player, `{*łem|łam}` by the speaker, and `{1?dzień|dni|dni}` by number. The settings page asks which form the player prefers. Translate before filling in, never after. [Writing](WRITING.md) has the rules for both languages.

## Adding things

| To add | Edit | Then |
|---|---|---|
| a crop, fish, item, recipe | `crates/sim/data/*.txt` | `harness docs`; icons come from the item's shape and colours |
| a neighbour | `npcs3.txt`: look, tastes, routine, lines | add them to the end, since saves go by position; their conversations go in `data/talk/<id>.txt`, listed in `tale.rs` and `lang.rs`; a page in `harness/src/wiki/words.rs` |
| something to say | `data/talk/<id>.txt`; `_banter.txt` for what they say to each other; `_together.txt` for outings | the format is described in [Design](DESIGN.md#talking); `cargo test -p sim --test talk` proofreads it |
| what the player has learned about somebody | `known.txt`, one line `id.chapter\|text` each | a mirror line in `pl/known.txt` |
| a neighbour's notice | `errands.txt` | the format is at its top |
| a scene with dialogue | `events.txt` | commands are listed at its top |
| a winter coat | the `wrap=` line after a neighbour's look in `npcs*.txt`: cut, coat, trim, wool, hat | `tale.rs` decides when it's worn; `cargo run -p art --example people OUT 3 winter` draws everybody in theirs |
| a piece of furniture, a wallpaper or a colour | the tables at the top of `crates/sim/src/home.rs`; the drawing in `crates/art/src/room/suite.rs` | `cargo run -p art --example suites OUT all`; add to the end of `PAPERS`, `FLOORS` and `SUITES`, since saves go by position |
| something for a sweetheart to say, or a place to go out to | `crates/sim/data/hearts.txt`, English and Polish on one line; places in `PLACES` in `crates/sim/src/courting.rs` | add to the end of `PLACES`, and one line to every `[at.…]`; `cargo test -p sim --test courting` |
| a place | `crates/sim/src/map/outdoors.rs`, or `interiors.txt` for rooms | `harness shots` with a new scene |
