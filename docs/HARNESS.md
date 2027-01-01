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
