# The harness

It drives the same `Game` the player gets, with made-up input and no window, sound or clock, so runs repeat exactly.

```sh
cargo run --release -p harness -- <command> [part of a name]
```

| Command | What it does | In `cargo test` | In CI |
|---|---|---|---|
| `play` | 34 scripted sessions. Grow a turnip by keyboard, till with a stick, click to walk, pinch, catch a fish, fight, save and load. Input goes in as presses; results are read from the world. | yes | yes |
| `checks` | Every item, face, mood and sprite is distinct and not empty. The interface stays on screen. The atlas has room. | yes | yes |
| `golden` | Compares 150 scenes with `crates/harness/goldens`. Fails if over 0.5% of pixels change noticeably, and writes a picture of the difference to `out/golden`. | | Linux |
| `gpu` | Draws every scene, and one long session, on the graphics card and compares with the reference renderer. | | Linux, software Vulkan |
| `bot` | Random input on every device at changing window sizes, checking that the farmer stays possible and that saves survive a round trip. | short | longer |
| `live` | Somebody plays by themselves, with nobody steering: see [below](#a-player-who-plays-by-themselves). | | 4 towns, 2 weeks |
| `power` | Plays scenes at the pace the game asks for; counts updates, pictures and CPU time, and times the first frame in each map. | | reported |
| `overdraw` | Counts how often each pixel is drawn, scene by scene, heaviest first. With names it also saves heat maps to `out/overdraw`: `overdraw menu_map`. | | |
| `shots` | Saves scenes to `out/shots`. | | |
| `film` | Plays any story scene and lays its shots out on one sheet in `out/film`: `film the_flood`. | | |
| `fight` | How hard the mine is with a middling player, floor by floor and weapon by weapon. | | reported, and tested |
| `blows` | Frames of fighting for the weapons and monsters named: `blows sword bat`. | | |
| `furniture`, `crops`, `doors` | Sheets for checking the art: every piece of furniture on a floor, every crop at every stage, and every door with somebody standing in it. | | |
| `polish` | Draws the scenes in Polish into `out/polish`, and lists every string still in English and every slip in the catalogue. `polish -` checks the catalogue alone, `words talk/<id>.txt` prints the English in the layout the translation needs. | catalogue | yes |
| `docs` | Rewrites `docs/wiki` and `docs/img`. | checked | checked |
| `all` | Everything except `shots`, `docs` and the sheets. | | |

The CI column is what `.github/workflows/ci.yml` asks for.

After changing the look on purpose, run `golden`, look at the differences, then `golden --bless`.

`wickmere --smoke 8` tests the last part: it opens a real window, starts a game, walks about, prints which renderer it used and closes.

## A player who plays by themselves

`harness live` starts a new game and plays it, from the first morning on, through the same buttons as anybody else. There are no pictures in it: the player (`player.rs`) reads the world directly, so four towns live through two weeks in under a minute, and through a year in nine.

```sh
cargo run --release -p harness -- live --days 28 --seeds 4 --polish \
    --goal "gold 2000" --goal "friends 5" --goal "scene:varley_comes" --tell
```

**Steering** is a list of goals and a number of days, and nothing else. `day`, `gold` (earned), `crops`, `met`, `friends`, `floor`, `scenes`, `errands` and `rank` take a number; `scene:`, `errand:` and `flag:` take a name. Each morning and after each thing done, `think` weighs up what there is to do (scenes waiting, jobs in hand, the farm, people who haven't been spoken to, the mine, wild food) and picks one. A goal makes the things that lead to it weigh more.

**What it does** goes in a diary, a line for each day. `--tell` prints each thing as it's done, with the time and place.

**What it looks at:** every game hour, that the farmer and everybody else are somewhere they could be, that nobody has been stuck for an hour, that money, health and bags make sense, and that jobs are at a step that exists. Every night, that the save loads and is the same world. All the time, that no scene or page is a dead end, that doors which should be open can be walked to, and, with `--polish`, that nothing goes by in English. Anything wrong is printed once as `WRONG`, and fails the run, as does a goal that wasn't met. What was merely given up (somebody walked off, a shop was shut) is counted and doesn't.

To teach it something new, add a `Job`, give it a weight in `think`, and write what the hands do. It doesn't fish, cook, court or build yet.

In its first hour it found that the fireplace at the inn stood in front of the notice board, that the trail in the Whisperwood could grow over and shut you in, and a sentence that was half in Polish.

## Adding a scene or session

A scene is a name and a function that returns a `Rig`:

```rust
("beach", || done(Rig::world(1, 9, 10.0).at(Beach, 33, 17, Dir::Down))),  // season, day, hour
```

A session returns `Ok(())` or says what went wrong:

```rust
("pinch zooms", || { let mut r = spring(); /* ... */ want!(r.g.scale == s + 1, "scale {}", r.g.scale); Ok(()) }),
```

## Bugs it has caught

- The bag closed in the same instant it opened, because one press did both.
- A new game showed the title screen's grass on the farmhouse floor.
- Saving and reloading let you give someone a second present in a day.
- Typing on the new farm page did nothing until a box was clicked.
- What neighbours said in passing was cream on cream.

## Looking at the people

`cargo run --release -p art --example people OUT_DIR [scale]` writes sheets of every portrait, mood and sprite, the walking, sitting and tool frames of six builds, and a spread of player looks. Use it when changing `bust.rs` or `chars.rs`.

`--example ruins OUT.png` shows every breakable building whole, broken and under repair. Three more sheets show the rest of the art: `--example props OUT.png` (outdoor and indoor props), `--example rocks OUT.png` (every rock, ore and piece of floor litter in all five biomes) and `--example sheet2` (icons, buildings, trees, props, machines, crops, animals and monsters, into `out/`).

## Moving drawing code about

`cargo run --release -p art --example sums NAMES.txt` prints a checksum of every sprite, one per line, where the file lists the prop names to try. Run it before and after a tidy-up and compare: a change meant to leave the art alone should leave every line alone.

## Style

`cargo fmt --all` and `cargo clippy --workspace --all-targets` should both come back clean. The build checks the first in full and fails on the lints that point at likely bugs. The few lints switched off are listed in `Cargo.toml`, each with its reason.
