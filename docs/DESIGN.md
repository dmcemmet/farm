# Design

**Spoilers for the whole story below.**

## What it is

A gentle farming game with a mystery in the middle. Days are fourteen minutes long. Nothing is missed for good: festivals return, people wait, and the story keeps your pace.

## The story

Odile and Isolde Vane kept the Long Lantern, the lighthouse on the headland, together. Thirty years ago the mine flooded and the **Gloam**, a dark made of everything the village couldn't bear, came up behind the water. Isolde walked down with a lamp as everyone else ran up. She got seventeen miners out, then turned back to hold the door shut.

The village thought the lantern's light had called the flood. Barnaby, the young mayor, begged Odile to put it out, and she did. With the light gone came the forgetting: nobody remembered that Isolde had ever lived. Only Odile and Vesper the moth knew, and Odile kept the farm alone until she left it to you.

Each flame you bring back returns a piece of that night.

| Act | Flame | Asks for |
|---|---|---|
| 1 | Root | the first season's harvest and the woods |
| 2 | Tide | the sea |
| 3 | Ember | the mine and autumn |
| 4 | Frost | winter |
| 5 | | the hundredth floor, where Isolde is still holding the door |
| Finale | | the whole village, one lamp each, relights the lantern |

The Gloam is grief that nobody would share, and the ending turns on that: *share the dark, and it's small.* Isolde afterwards lives at the Lamp House, below the tower, with thirty years of gossip to catch up on. Events continue into the second and third years.

Eight villagers can be courted, each with their own scenes at two and six hearts; a bouquet, then a pendant, then a wedding three days later.

## The town

Wickmere sits between a river and the sea: farm road in from the west, ridge road north, beach road south. Streets form a grid. The square with its fountain is the social middle, the market and quay lie east of it, and the Long Lantern stands alone on Lantern Head in the south-east, where a lighthouse belongs. The finale is the one time everybody walks out there together.

Homes: the Quills' house, the inn (four lodgers and staff), the store, Gable House (a clockmaker and a painter), the schoolhouse, the tea room, the chandlery (harbourmaster and nephew), the Net Loft (a fishing family), the clinic, the smithy, the Lamp House, and the carpenter and ranch across the river.

New villagers go at the end of `data/npcs3.txt`, since saves refer to them by position. Saves from before the town grew are fitted to the new map when loaded (`settle_into_new_maps`): belongings left in the village move to open ground nearby.

### Mending the village

The same winter the lantern went out, storms broke the village and families left. `sim::works` holds ten jobs, offered one at a time, each needing a town rank and a few quiet days after the last. A job goes from *broken*, to *raising* once its materials and gold are handed over (in parts, if you like), to *done* after some nights. Helping once a day costs an hour and 25 stamina and saves a day.

- **Lamps, fountain:** the streets are dark and the basin is dry until they're mended.
- **Tea room, school, net loft, Gable House:** boarded up. Nobody can go in, and their people don't live here, until they're done.
- **Museum, chandlery:** open, but leaking. A mended chandlery adds 5% to everything shipped.
- **Bakery, bandstand:** new, on empty plots. Toby moves out of the inn to bake with Nell, and Caspian plays on the green on Sundays.

The farm has three jobs of its own (`works::FARM`): the farmhouse roof (maximum stamina +10), the old coop and the old barn. They're open from the first day, in any order and alongside the village's. Walk up to the building to see its plans. Bram's larger sizes come after, and his jobs put up scaffolding too.

The map itself never changes: plots and houses always take up their finished space, so nothing you own is ever in the way of a building. Only the drawing, the doors and who is about depend on the stage. Drawings of ruins and scaffolding are made from the finished building (`art::ruin`): holes and tarpaulins go only where bare roof shows (`build::roof_mask`), and boards are cut to each window. Saves from before this existed keep every house and neighbour they had, and get the bakery and bandstand as new jobs. If they hadn't built a coop or barn, anything left where the ruins now stand moves to open ground nearby, and growing crops there come back as seeds.

## How it works, and where it came from

The two games' wikis were read for how their systems fit together. Names, text, art, music, maps and characters here are original.

| System | In Wickmere | Closer to |
|---|---|---|
| Moving | jump over low things, swim off any shore, dive | Mistria |
| Town | renown from shipping and requests, ten ranks | Mistria |
| Friendship | ten hearts; a small gift every day (+20 liked, +40 loved, ×4 on birthdays) | Mistria |
| Skills | nine, each with perks bought with Essence | Mistria |
| Magic | four spells on a small pool of mana | Mistria |
| Mine | a hundred floors, five regions, a lift every five, a seal every twenty | both |
| Passing out | wake at home a quarter short | Mistria |
| Fishing | shadows show where to cast, then a bar to hold over the fish | both |
| Crops, quality, shipping | seasons of 28 days, three grades above plain | Stardew |
| Goods | kegs, jars, looms, furnaces | Stardew |
| Animals | feeding, petting, moods, rarer coats | both |

Sources: Fields of Mistria wiki: [The Player](https://fieldsofmistria.wiki.gg/wiki/The_Player), [Skills](https://fieldsofmistria.wiki.gg/wiki/Skills), [The Mines](https://fieldsofmistria.wiki.gg/wiki/The_Mines), [Friendship](https://fieldsofmistria.wiki.gg/wiki/Friendship), [Town improvement](https://fieldsofmistria.wiki.gg/wiki/Town_improvement). Stardew Valley wiki: [The Mines](https://stardewvalleywiki.com/The_Mines), [Friendship](https://stardewvalleywiki.com/Friendship), [Fishing](https://stardewvalleywiki.com/Fishing), [Animals](https://stardewvalleywiki.com/Animals), [Skills](https://stardewvalleywiki.com/Skills).

Exact numbers are in the [Almanac](ALMANAC.md).

## The look

- **World:** pixel art in the spirit of 16-bit consoles. One projection, a three-quarter view from the south, for everything from houses to parasols. Terrain edges are organic, never square, and dressed with grass, stones, flowers and leaves by season.
- **People:** small sprites with distinct silhouettes. A portrait is the same sprite, cropped to the bust and doubled, with the face, hair strands, cloth folds and mood painted in at the finer grid. Behind it is one flat, muted colour. Three values per material, cool shadows, warm lights, coloured lines, never black. Light always falls from the upper left.
- **Faces at rest:** each `look` line in `crates/sim/data/npcs*.txt` names a head tilt (`tilt-3`) and an expression (`smirk`, `soft`, `calm`, `grin`, `shy`, `stern`, `wistful`). The portrait and the walking sprite both follow it. Sprites are 32×48.
- **Interface:** smoked oak and aged brass, cream text, a round clock with hands. No bright blues. The pointer's companion is a small moth.
- **Light:** lamps, windows, fires and glow-worms light the night in visible steps. All three colour channels take the step together, so the edge of a pool of light keeps its hue.
- **Trees:** ten wild kinds in three shapes each, plus six fruit trees, each with its own crown. Fruit sits singly or in pairs in the shaded hollows, and a bearing tree keeps its leaves green so the fruit reads. `farm::wild_tree` decides what grows where.
- **Season and weather** are a pair of small brass-rimmed medallions beside the clock. The weather one shows the moon after dark.
- **Roads:** on the farm and in the village they run straight, along the tile grid, so there are square plots to build on. Trails in the wilds bend.
- **The map page** (`game::chart`) is drawn as an inked, colour-washed chart on old paper that changes with the season, your fields and your buildings. Buildings are small, each with its own mark; their names appear only when pointed at, and a red pennant flies where hands are wanted.
- **Round things look round:** the foot of a well, barrel, pot or plinth curves like its rim.
- **Stone:** rocks are solids cut by planes, in eight shapes. Ore runs across them in a seam. Each stretch of the mine dresses its stone (frost, moss, glowing cracks, runes) and strews its own litter on the floor.
- **The Gloam** wears warm charcoal, with every light it has swallowed burning behind its ribs.

Reading that shaped the art: Slynyrd on [projection](https://www.slynyrd.com/blog/2018/3/14/pixelblog-3-graphical-projections-1) and [top-down objects](https://www.slynyrd.com/blog/2019/9/18/pixelblog-21-top-down-objects), Lospec on [coloured outlines](https://lospec.com/articles/pixel-art-outlines-part-2-using-color).
