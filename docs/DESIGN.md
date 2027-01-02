# Design

**Spoilers for the whole story below.**

## What it is

A gentle farming game with a mystery in the middle. Days are fourteen minutes long. Nothing is missed for good: festivals return, people wait, and the story keeps your pace.

**At your own pace.** Nobody is made to do anything. This is the first thing to check about anything new:

- There are no deadlines. A job, a scene or a person waits until you come, for as many years as that takes.
- Waiting costs nothing. What you didn't do today isn't worse or dearer tomorrow, and nobody is hurt or cross about it.
- What's new never stands in the way of the main story, and the main story never stands in the way of a farm.
- There's always a way round what you don't enjoy: fighting, fishing and company are all things you can leave alone.

## The story

Odile and Isolde Vane kept the Long Lantern, the lighthouse on the headland, together. Thirty years ago the mine flooded and the **Gloam**, a dark made of everything the town couldn't bear, came up behind the water. Isolde walked down with a lamp as everyone else ran up. She got seventeen miners out, then turned back to hold the door shut.

The town thought the lantern's light had called the flood. Barnaby, the young mayor, begged Odile to put it out, and she did. With the light gone came the forgetting: nobody remembered that Isolde had ever lived. Only Odile and Vesper the moth knew, and Odile kept the farm alone until she left it to you.

You come from Saltreach, the city up the coast. For six years you've tied tags on what other people leave on trains, at the Lost Property Office, until Barnaby's letter turns up in a sack, lost since the autumn, with your name on it. Mrs Pell, who works beside you, ties the last tag to your suitcase: *Claimed*. The game opens there (`lostoffice`, which nobody goes back to).

Each flame you bring back returns a piece of that night.

| Act | Flame | Asks for |
|---|---|---|
| 1 | Root | the first season's harvest and the woods |
| 2 | Tide | the sea |
| 3 | Ember | the mine and autumn |
| 4 | Frost | winter |
| 5 | | the hundredth floor, where Isolde is still holding the door |
| Finale | | the whole town, one lamp each, relights the lantern |

The Gloam is grief that nobody would share, and the ending turns on that: *share the dark, and it's small.* Isolde afterwards lives at the Lamp House, below the tower, with thirty years of gossip to catch up on. The town's own story then runs on for ten years, a chapter or so a year:

| Year | |
|---|---|
| 1 | Barnaby's letter: what he did on the Night, read aloud, and the roll signed |
| 2 | Ships come back to the harbour |
| 3 | The river floods. Nettie takes a boat out in the dark for the first time since that night |
| 4 | A straight road through the orchard is put to the vote, and gets a bend in it |
| 5 | Barnaby steps down, and Mina is elected |
| 6 | The Marlows come home, thirty-five years after they left |
| 7 | Drought, and then rain |
| 8 | Hesper is ninety |
| 9 | Poppy, Pim and Finn leave to see the world, and come back on the Friday coach |
| 10 | The roll is signed again |

### Mr Varley

A threat to the town that isn't a monster. Conrad Varley, of Varley Light and Power, wants Lantern Head for a factory with a lamp that never goes out, and the green, the orchard and the old graveyard for its workers' houses. He's courteous throughout, and has quietly bought up the neighbours' debts. The player learns what people think (`var_ask`), finds the deed that ties the headland to the farm (`var_deed`), sees his trial lamp nearly put Jory on the rocks (`varley_night`), and works out that the unnamed sailor in the graveyard was his father, who drowned looking for the light on the Night (`var_hat`). The town votes the factory down. Varley tears up the loans himself, and comes back on Fridays as a neighbour who builds small harbour lamps, with ten chapters of his own. Pegs, a billboard and a mast stand about the town while the matter is open (`everlight.rs`).

### What Silas kept

Silas Garrow has lit the street lamps for fifty-six years, one at a time, with a ladder (`lamps.rs`): a lamp burns only once he has climbed up to it. He leaves out the one by the graveyard gate. Once the sailor has his name back, he shows you why (`vault_light`). On the Night he sat with Margery Quill, who paid for the lamps, while she waited for her lost son, and he told her that the Long Lantern was burning. It was a kindness for one evening. By morning it was a lie with a drowned man in it, and he hid her will, and the key to the vault, rather than say so. The will leads from Barnaby to Nettie, to the wreck on the Teeth, and to Mr Varley, whose grandmother Margery was. So the man who came to buy the town is a Quill, and the lamps that went out for want of oil had money in the bank the whole time.

It is the same story as Barnaby's and as Isolde's, a third time: somebody carried a thing alone because saying it aloud seemed worse.

### The Keepers Below

Every other floor is dug by `mine/digger.rs` from the seed, the day and the number, in one of seven ways: a cavern, a warren of chambers and winding passages, a lake with an island, a river, a rift, a cave with holes in it, or halls with corners. Each stretch of the mine has its own mix. The first twenty floors grow from two thirds of the full size, and down to the twelfth there are more ladders, because breaking stone uses up a new farmer's day. Water, lava and rifts cut a floor up freely, and then bridges are laid until it's in one piece again, so that whatever is put on a floor can be walked to. Nothing that stays (a chest, a lever, the lift) stands where it would close a way. `tests/floors.rs` walks six thousand floors to make sure, and digs every one of them out until it gives up its ladder. A chasm can be leapt, or dropped into: that costs about an eighth of the player's health, and leads one to three floors down, never past the next lift, a seal or the temple. On a floor with something to do first (an arena, a lever) the player climbs back instead.

Between floors 61 and 69 the mine breaks into a hall where women kept a light long before there was a tower (`mine/temple.rs`). Brother Alder, who got out on the Night and has stood guard at the gate ever since without telling anybody, learns from their tablets how they bore it: *we don't fight the dark, we take turns with it.* The bell that is handed from one to the next makes no sound. It hangs by the gate afterwards, and other people take their turn.

The [story map](wiki/threads.md) shows how all of it hangs together: what leads to what, who is in it and where.

Eight neighbours can be courted, each with their own scenes at two and six hearts; a bouquet, then a pendant, then a wedding on the day you choose.

Sweethearts can be asked out for the evening (`courting.rs`, with the words in `data/hearts.txt`): talk to them a second time in a day, choose one of five places, and they walk there and wait from six to eleven. Three evenings with each of them are written from beginning to end, and each has something to say about every place. The wedding never starts unless you are on the farm or in the town, and can be put off a week at a time. Whoever you marry brings one thing of their own, goes to work on four days out of seven, sees their own people on a Sunday, goes to the inn on Fridays and sleeps at home. Each morning they have done one job. Anniversaries wait until you are home in the evening. Nothing in any of this is lost by not turning up.

## The town

Wickmere sits between a river and the sea: farm road in from the west, ridge road north, beach road south. Streets form a grid. The square with its fountain is the social middle. Four townhouses stand wall to wall along its north side, beside the inn: the store, the clinic, the post office and the tea room, narrow and tall, each with its own front (`art/src/build/terrace.rs`). They are the only close building in the town; everything else keeps a garden or a lawn round it, so the middle is busy and two streets away is quiet: a duck pond by the ridge road, the doctor's herb garden with its hives and sundial, a court for bowls beside the smithy. The tea room is boarded up until the player mends it, which finishes the row. Inside, the row is as narrow and deep as it looks: the shop at the front, the living room behind it, the bedrooms at the back. The other trades have plans of their own (`data/interiors.txt`): the smithy is one big hall with rooms down its side, the chandlery has a cabin on either hand, the ranch is a longhouse. Woods at the edge of a map are scattered, never a row of trunks, and carry on past the bottom edge so that only crowns show there (`Map::border`). The market and quay lie east of the square, and the Long Lantern stands alone on Lantern Head in the south-east, where a lighthouse belongs. The finale is the one time everybody walks out there together.

Rufus Lark keeps the post office, and lives behind it. He was the telegram boy on the Night, and ran with nine letters still in his bag. He has delivered eight. The ninth is Isolde's, so nobody can read the name on it until the lantern is lit: it's a bill for a pair of gloves, ready on Thursday.

Homes: the Quills' house, the lodge (Silas), the inn (four lodgers and staff), the store, Gable House (a clockmaker and a painter), the schoolhouse, the tea room, the chandlery (harbourmaster and nephew), the Net Loft (a fishing family), the clinic, the smithy, the Lamp House, and the carpenter and ranch across the river.

### Evenings at the inn

Most of the town eats at the Lantern Rest from about five. On Fridays there is a party: bunting, a band, dancing, and rounds you can stand. The common room follows two pages of the Fields of Mistria wiki, [the inn](https://fieldsofmistria.wiki.gg/wiki/The_Sleeping_Dragon_Inn) and [its Fridays](https://fieldsofmistria.wiki.gg/wiki/Friday_Night_at_the_Inn), for what goes on there; the room and everybody in it are our own.

### An ordinary day

Everybody gets up, washes, eats, works, goes home to the lavatory, has a bath every other evening and sleeps (`habits.rs`). Whoever keeps a shop stays in it for its hours; once or twice a day they slip out for ten minutes, and the door says *Be right back*. Outings with friends wait until after work. A test walks through several days and checks that the shops are kept, the lamps get lit and hands get washed. The postman brings the letters: one that was written yesterday is in your box only after he has been.

### Talking

Every neighbour has at least a hundred things to say, in `data/talk/<id>.txt`: everyday lines, which depend on friendship, season, weather, place, day and year, and ten chapters of their own story. A chapter waits until enough days have gone by and you're close enough, and it waits for good: nothing can be missed, and not talking to somebody never costs you anything. Answers only ever add friendship, sometimes with a third person. Nobody mentions a neighbour who hasn't moved in yet.

```
b+rain: An everyday line, for middling friends, in the rain. | An answer > +8 > What they say back.
== Title :: What the journal says. :: 6 lit      (not before year 6, and only once the lantern is lit)
- Spoken.      * Told.      {flag}- Only if the flag is set.
? An answer > +40 +bram:10 !a_flag > What they say. // * And then what happens.
```

`a`, `b` and `c` are how well they know you. They also talk to each other when you're near (`_banter.txt`) and meet up on their days off (`_together.txt`).

### Notices

Neighbours pin up small jobs on four boards, once their own story has reached the right place. They never run out. A card is up for two days, and if nobody takes it, it comes back some days later. The format is at the top of `errands.txt`.

Anything finished, a notice or a quest, waits in the journal with a button to collect what it pays (`World::rewards`). Story quests that are over move to a page of their own, with a few lines on how they went (`told` in `quests.txt`).

### What you know about people

The neighbours page writes down each person's story as you find it out (`known.txt`: one or two lines to a chapter). Lines appear in the order of the story with gaps left where something hasn't been heard, and a note tells you when a page has something new.

### Two who ask for things

`orders.rs` gives two people wants of their own. **Magnus Sorrel**, the florist, asks for flowers that are in season on that very day, wild or grown, and takes his cards down when the season turns. **Gideon Marrick** pitches a tent by the river in the second spring and asks for the rarest parts of monsters you have already met; those drop three times in a hundred, and more often while he is asking.

### Scorching days

About one summer day in five, after the first three, is too hot (`Weather::Heat`). Tools and casting cost half as much again out of doors, and the usual amount under a roof or in the mine. The radio warns of it the night before, the air shimmers, and everybody has something to say about it.

### The Hush

West of Sable's cottage an old road ends in thorns. Until the second summer there is nothing but a stray remark now and then: lines tagged `rare` turn up about one day in nine for each of six people. Then the wood goes quiet, and a quest leads past the thorns to the Mausoleum (`map/outdoors.rs` `hush`, `hush.rs`), where people once told a stone bowl what they could tell nobody. The Keepers Below kept a light going; the Listeners kept secrets, and the story is about the one time it was right to break one.

### Reedmere

South of the Whisperwood's stream a hurdle is tied across the path (`fen::HURDLE`), and thickets either side keep anyone from walking round it. From the first fall a bell can be heard there at dusk (`fen_bell`). Everybody asked about it changes the subject, because the fog that took the Night from Wickmere took this with it: on that night Tom Stone opened the old sluice to let seventeen miners out, and the water went down on a village of nine houses. Thirty-one people sat on their roofs until morning, ringing for a boat.

The story runs `fen_bell`, `fen_opens`, `fen_found`, then the nine name posts, and waits for winter for `fen_ice` and `fen_lamps`. Nothing in it can be missed: whatever needs ice comes back every winter. Hobb and Liss are hidden until `fen_open`. Liss comes to the inn on Fridays after `fen_done`; Hobb never does.

The map is drawn in `map/fen.rs`. All winter its water is ice (`World::frozen`). What you'd walk on then is the same `G::Water`, so neighbours, who won't path over water, keep to the boards. On the ice the player keeps some of their speed (`World::skid`), and skates give more speed and more grip. A pickaxe cuts a hole where there is firm ice all round it; the hole yields a block, can be fished, and is gone by morning.

### The Undersluice

`sim/src/mine/sluice.rs`. One floor, `FloorKind::Sluice`, number 102 so that it can't be mistaken for a real one. `drains(level, up, dry)` draws it from rectangles: ledges are always dry, trenches are dry at level 0, walks at 0 and 1, and each raft lies level at one height only. The level is the stat `sluice_mark`, so it stays where it was left and is saved with everything else. Three wheels each swap between two levels. `tests/drains.rs` searches every (place, level, portcullis) and checks that from each of them there is a way out and a way to the gate.

When the water moves the map is drawn again and anybody who would be standing in it steps out (`redraw_drains`). Monsters know what water is: `Ai::Lurk` lives in it and flops about without it, and a silter that is covered goes back to being the bottom. `World::drain_look` is the number that tells the view to paint the ground again.

The Bellkeeper's mind is `sluice::hunt`. The simulation only knows where her head is. The view draws the other forty feet after it like a rope, out of slices (`art/src/eel.rs`, `game/src/view/eel.rs`). Her health is scaled to the best blade in the bag, as Morwen's is.

`sluice_shut` becomes `fen_low` overnight. From then on `World::map` hands out `low_fen(step)` instead of the old fen: the same size, the same doors, spots and solid things, and some of the water has turned into mud. Nothing that could be stood on has moved, so no save needs changing.

### Nine houses

`reed.rs`. Eight mornings after the player has seen the mud, `reed_dry` lets `reed_begins` happen, and from `reed_begun` on six jobs go up by the pump, one after another (`REED`, which are ordinary `works::Site`s with a notice of their own). They cost 139,000g between them. They're meant to: `harness decade` showed farms with more money than that by the fourth year, and nothing to do with it. Nothing waits for them and they have no date.

`World::reed` counts how far along it is, two for each finished job and one more while the builders are in, and `low_fen(step)` draws Reedmere for each of the thirteen steps. Mud becomes grass, a `mudhouse` becomes a `raisehouse` and then a `reedhouse`. Nothing that could be stood on is ever filled in (`tests/reed.rs`), and two of the doors open.

Wil and Joan are `folk` of their jobs, so they're hidden until those are finished. The other families are never met: they're lamps, boots on a step, and a plate through a hatch. Thirty-one people lived in Reedmere before the Night. At the end Hobb counts thirty, and the player.

### Ladder Hill

North of the farm, and a second way to Hollow Ridge (`map/hill.rs`, `hill.rs`). Eleven terraces with a row of vines each. It's for the years after the town is mended: it begins in the third spring, there are cuttings for three rows in the first year and for four more in each year after, and a vine bears from its second. So the story can't be hurried, and it can't be missed either, because **Clem does whatever the player doesn't**, late in each season. Help only adds: bottles, and a grade on the wine.

Clem Thrupp worked in "unclaimed deeds" at a bank, as the player worked in lost property. She knows wine from eleven books and has never seen a vine. By then the player knows how to start from nothing, and for once is the one who is asked. She is `folk` of the press house (`PRESS`, an ordinary `works::Site`), so she lives nowhere until it has a roof.

Ansell Tarn, who had the hill before the Night, left a bottle on every step in the town each winter. The last ones were never fetched. There's one for `Vane, I.`, in a wall where nobody knew that there was anything to forget, and it's the only paper in Wickmere that the fog didn't get.

The scenes are `hill_*` and `built_press`. What each of them waits for is a condition of its own, `hill cleared:n`, `planted:n`, `bearing:n` or `wine:n`.

### The museum and the insects

`museum.rs`, `data/museum.txt`. Five rooms and a case in them for each set. A thing belongs to one set and has its own place in the case, so that giving it away is how you get to see it every day. The reward comes for a finished set, and not for a count, because "the other two fish in this case" is something a player can go and look for. Cases are filled at the desk or at any case, and old saves are paid for whatever was already finished. `the_museum_has_a_place_for_everything` checks that no fish, gem, ore, relic or insect has been left out.

`bugs.rs`, `data/bugs.txt`. Insects are there from the first day, and until the net is found they can only be looked at. They throw their own dice, so that they change nothing else in the world. Each season has at least a dozen above ground, winter too. The net costs no energy and a miss costs nothing.

### The long middle

`evenings.rs`, `data/evenings.txt`. Ten-year runs had whole seasons in which nothing new was said to the player, mostly in the second, third and fifth years. Small stories fill them (`page_*`, `silas_rounds`, `hole_*`, `nettie_count`, `ship1` to `ship4`), and four things can be done over and over: a guest to supper, a turn by the bell, eight of Silas's lamps, and a lesson.

Those four use scenes put together on the spot (`Scene::new`) from who is there and what's in the bag, so they aren't in `events.txt` or in the cutscene viewer. Each comes once a week at most, and missing one costs nothing. A test gives all the neighbours their supper.

Lottie and Wilf aren't villagers. They're drawn at their desks while Percival is at his, and can be asked what they think.

### The man with two swords

Three weeks after the Mausoleum is found (`since hush_day:21`), Torsten Vey rides into town. His first scene opens at the player's own gate the next time they are on the farm by day, so it can't be missed. He is an homage to the monster hunters of fantasy, and the joke and the point are the same: he would rather read about a thing than kill it. He camps in the Whisperwood while his quest runs (`hunter.rs`), reads three signs with you, and brews one of three things with Sable: an oil (harder blows), a ward (softer ones) or a draught (slow healing). After eight in the evening he waits in the Mausoleum. He goes down at midnight, whenever you come (`wait_until`, which leaves what you have eaten alone), and the clock stands still below, so nobody is sent to bed in the middle of it. The scene afterwards ends the day (`rest`) as if the player had gone to bed. What waits below is Morwen o' the Hush, a strzyga from Polish folklore: somebody born with two souls, one of which stays behind and is hungry. She eats words. The book has her down as the first Listener, and the book is wrong: she was a king's daughter, cursed by a man who had told her a secret, and the Listeners built their house on top of her without knowing. He won't take anybody down below combat level 6, or without a weapon that does as much harm in a second as a gold sword (`World::not_yet`).

She fights in `mine/strzyga.rs`. At two thirds and at one third of her health her temper changes, with a burst, and she gets quicker and repeats herself more. Her attacks are claws, quills, a swoop on to her own shadow, a scream in rings with one gap, and a meal from the bowls that mends her unless it is spilt. Outside her openings a blow does two fifths of its harm. Her health follows the best blade in the bag, and Torsten does about one part in 130 at a time. `tests/strzyga.rs` plays the fight with a careful player and a careless one, and both the difficulty and the fairness are checked there. She is drawn from joints (`art/strzyga.rs`): seventeen moods of eight pictures each. The fight can be tried again each night. Then `unsaid_end` takes over: a duel staged with the orders in `duel.rs` (`dash`, `leap`, `cut`, `volley`, `beast`, `zoom`, `pace`, `gloom`), and then the curse comes off. She is a princess again (`princess` in `STRANGERS`, in her gown), and the last choice is how to speak to her. Afterwards he offers the player his old silver sword (`old_silver`), which does more harm in a second than any other weapon. Saying no leaves it by his fire (`hunter_sword`), and a save from before he had the idea gets the offer there too. 

Then he means to leave, and doesn't (`hunter_stays`). Until the first night of the next spring he lodges at the inn (`stay.rs`). He is a walker like any neighbour, with a round of his own: the inn, the Whisperwood by day, the notice board towards evening, his corner at night, and one day in three the mine. He isn't in the list of neighbours, since he has no hearts and no birthday. Neighbours have lines about him (`f.hunter_stays` in the talk files), and whoever he comes close to takes a step away, except for a few who have got used to him (`make_way`). Four evening talks come one at a time as the weeks pass. He can be hired for a day at 500g and 60g for each floor the player has reached. He fights beside the player (`tick_hand`): he goes for a monster other than the one the player is on, finds his way round walls, and every nine seconds he can turn aside a blow that is about to land on the player. He finishes off no more than a third of a floor and never the last monster; the others he leaves at under a third of their health. When there is something near enough to fight, he draws the silver sword from his back and keeps it in his hand until two seconds after (`sword_out`), so it's never in both places. He won't go down to the bottom floor, which is the player's own. `tests/stay.rs` measures all of it.

Morwen has the room next to his (`ward`, and `morwen` in `STRANGERS`, in clothes that the neighbours could spare). Before noon Torsten takes her round the town, unless it rains, he is hired or he has gone down the mine; in the afternoon she is at the playground, and in the evening she sits at his table. She has something to say the first time she is met at each of six things (`SIGHTS`), twenty remarks for the rest of the time, and five evening talks (`morwen_talk1` to `5`). She is the opposite of him: whoever comes near her stops, turns round and says good morning (`greet`). Her story is about telling instead of keeping, and it ends when she asks the player the question that she was asked. On his own days in the mine he can be met on an ordinary floor. When the thaw comes the two of them pack (`hunter_goes`), and after that he comes back for a week every fall.

### Monsters, drawn

`art/beasts.rs` draws everything else that lives in the mine from five numbers: where it is in its stride, and how far it is into drawing back, striking, resting and being hurt. That makes five moods of eight pictures each, chosen in `view/fight.rs` from what the monster is doing. Tells have to be readable from the shape alone.

### Practice

*Practice* on the title screen (`sim::drill`) starts any stretch of the mine or any big fight with a bag to match: what somebody would have who has just got that far, or the best there is. Nothing is saved, and leaving the mine goes back to the list.

### Watching the scenes again

*Cutscenes* on the title screen lists every scene by the part of the story it belongs to. `sim::reel` has their names and makes up a world for each one to play in; nothing that happens there is saved. `harness film` uses the same worlds.

New neighbours go at the end of `data/npcs3.txt`, since saves refer to them by position. Saves from before the town grew are fitted to the new map when loaded (`settle_into_new_maps`): belongings left in the town move to open ground nearby.

### Mending the town

The same winter the lantern went out, storms broke the town and families left. `sim::works` holds ten jobs, offered one at a time, each needing a town rank and a few quiet days after the last. A job goes from *broken*, to *raising* once its materials and gold are handed over (in parts, if you like), to *done* after some nights. Helping once a day costs an hour and 25 stamina and saves a day.

- **Lamps, fountain:** the streets are dark and the basin is dry until they're mended.
- **Tea room, school, net loft, Gable House:** boarded up. Nobody can go in, and their people don't live here, until they're done.
- **Museum, chandlery:** open, but leaking. A mended chandlery adds 5% to everything shipped.
- **Bakery, bandstand:** new, on empty plots. Toby moves out of the inn to bake with Nell, and Caspian plays on the green on Sundays.

The farm has six jobs of its own (`works::FARM`): the farmhouse roof, floor, windows and hearth, each worth a little health or stamina, then the old coop and the old barn. The house looks better with each, down to the flowers under its windows. They're open from the first day, in any order and alongside the town's. Walk up to the building to see its plans. Bram's larger sizes come after, and his jobs put up scaffolding too.

The map itself never changes: plots and houses always take up their finished space, so nothing you own is ever in the way of a building. Only the drawing, the doors and who is about depend on the stage. Drawings of ruins and scaffolding are made from the finished building (`art::ruin`): holes and tarpaulins go only where bare roof shows (`build::roof_mask`), and boards are cut to each window. Saves from before this existed keep every house and neighbour they had, and get the bakery and bandstand as new jobs. If they hadn't built a coop or barn, anything left where the ruins now stand moves to open ground nearby, and growing crops there come back as seeds.

## How it works, and where it came from

The two games' wikis were read for how their systems fit together. Names, text, art, music, maps and characters here are original.

| System | In Wickmere | Closer to |
|---|---|---|
| Moving | jump over low things, wade off any shore and search the bottom | Mistria |
| Town | renown from shipping and requests, ten ranks | Mistria |
| Friendship | ten hearts; a small gift every day (+20 liked, +40 loved, ×4 on birthdays) | Mistria |
| Skills | nine, each with perks bought with Essence | Mistria |
| Magic | four spells on a small pool of mana | Mistria |
| Mine | a hundred floors, five regions, a lift every five, a seal every twenty | both |
| Passing out | wake at home a quarter short | Mistria |
| Fishing | shadows show where to cast; a hooked fish is played on the line: it runs or leaps, and you ease off, lean the rod against it, and reel while it rests | casting from Mistria, the fight is our own |
| Recipes | some come with skill, others are told by a friend in conversation or bought on a card | both |
| Equipment | eight pieces to craft, each of which works from the bag | our own |
| Post | letters and small presents from friends, festival notices, and birthday cards: posted the day before, worth 10 points, less than any present on the day | our own |
| Calendar | shows only the birthdays of people you have met and the festivals you have heard of | our own |
| Radio | the weather, what's on, tips and a serial, from about 250 lines | our own |
| Crops, quality, shipping | seasons of 28 days, three grades above plain | Stardew |
| Field work | hold a button and walk to do a row; a swing that would do nothing is never made | our own |
| Goods | kegs, jars, looms, furnaces | Stardew |
| Sprinklers | seven, from a copper one that wets four squares to a tower that wets sixty | Stardew |
| The farmer | twenty choices on three pages, all of them seen on the sprite and the portrait; age greys, lines and bends; a wardrobe at home | our own |
| Fighting | attacks announced and followed by an opening; five kinds of weapon with rows of blows, charged blows and a knack each; a leap that nothing can touch | our own |
| Mine finds | packs, urns and strongboxes to search; eighteen found weapons, five charms and six pieces of armour | both |
| Armour | head, body and feet (`wear.rs`): each piece takes a share off a blow after everything else has. Fifteen plain ones in five metals and five broadswords are forged at an anvil on the farm; nine with a trick are found or given. It is never drawn on the player. Monsters bite up to a fifth harder towards the bottom to make up for it, and `harness fight` shows each floor without armour, with what is fair, and with the best | own |
| Animals | feeding, petting, moods, rarer coats | both |

Sources: Fields of Mistria wiki: [The Player](https://fieldsofmistria.wiki.gg/wiki/The_Player), [Skills](https://fieldsofmistria.wiki.gg/wiki/Skills), [The Mines](https://fieldsofmistria.wiki.gg/wiki/The_Mines), [Friendship](https://fieldsofmistria.wiki.gg/wiki/Friendship), [Town improvement](https://fieldsofmistria.wiki.gg/wiki/Town_improvement). Stardew Valley wiki: [The Mines](https://stardewvalleywiki.com/The_Mines), [Friendship](https://stardewvalleywiki.com/Friendship), [Fishing](https://stardewvalleywiki.com/Fishing), [Animals](https://stardewvalleywiki.com/Animals), [Skills](https://stardewvalleywiki.com/Skills).

### How hard the mine is

`harness fight` plays the mine with a simulated player who notices an attack late and dodges three in five, carrying what somebody who keeps up would have. A test holds it to these figures.

| Floors | Health a floor of four monsters costs | Seconds a monster |
|---|---|---|
| 1 to 20 | about 8 | 2 |
| 21 to 40 | about 24 | 2.4 |
| 41 to 60 | about 28 | 3 |
| 61 to 80 | about 45 | 3.5 |
| 81 to 99 | about 70 | 3 |

At the start of a stretch the best weapons of the last one are slow going, and the ones found there put that right. In the middle of their stretch all of them fell monsters within a fifth as fast as a sword kept up to date. *First Light*, which comes after the end, is meant to be better than that.

Exact numbers are in the [wiki](wiki/README.md).

## The house

`sim/src/home.rs`, `game/src/menus/furnish.rs`, `art/src/room/suite.rs`. The farmhouse in `data/interiors.txt` is only a shell: walls, windows, the chimney and the kitchen. Everything else is a `Piece` in `World.home`, and `Home::furnish` stands the pieces in the shell as ordinary props, so the rest of the game doesn't know that they can be moved. The plan on the kitchen wall opens the arranging mode: point at a thing, pick it up, turn it, put it down or put it away. A piece goes down only where it leaves a way to the door, the bed and the stairs (`Home::fits`), and there is always a bed.

Bram makes eighteen or so kinds of furniture in five sets (`SUITES`), and a dozen things that come by themselves, most of which do something. The dearer sets wait for the town, the year or Reedmere. Papers, floors, fittings and the colours of the outside are paid for once and can then be changed for nothing, because trying things out is the point.

**The cellar** (`farm/cellar.rs`) is dug by Bram on the left of the house, if nothing stands there. Its casks take wine, juice and cheese in sixes and raise them one grade at a time, in 7, 14 and 28 nights. Nothing spoils if you forget it. Kegs run a quarter faster down there.

**Farm buildings** (`farm/plots.rs`) are bought from Bram as a plan and marked out by the player, whenever and wherever they like. Everything is paid for with the plan, so nothing can be half bought, and moving a building is free and keeps what's inside. `plot_fits` is the one answer to "can it stand here?": the ground has to be clear, with a step of room all round, and a flood from the gate must still reach every door, exit and shrine. The greenhouse has its own beds: `World::soil` always holds the ones you can reach, `World::beds` the others, and `mind_beds` swaps them at the door, so digging, watering and harvesting need no second copy of the code. What's in the storehouse counts through `World::stock` and `World::spend`, which crafting, Bram, Emeric and the town works use instead of looking in the bag.

## The look

- **World:** pixel art in the spirit of 16-bit consoles. One projection, a three-quarter view from the south, for everything from houses to parasols. Terrain edges are organic, never square, and dressed with grass, stones, flowers and leaves by season.
- **People:** small sprites with distinct silhouettes. A portrait is the same sprite, cropped to the bust and doubled, with the face, hair strands, cloth folds and mood painted in at the finer grid. Behind it is one flat, muted colour. When a feeling is too big for a face there is something in the air as well (`game/src/air.rs`): rain, sunshine, stars, music, the dark coming in, or steam. It is asked for by hand, as in `[sad+rain]`, and there are fewer than eighty in the whole game, because the second one in a scene is worth half of the first. Three values per material, cool shadows, warm lights, coloured lines, never black. Light always falls from the upper left.
- **Faces at rest:** each `look` line in `crates/sim/data/npcs*.txt` names a head tilt (`tilt-3`) and an expression (`smirk`, `soft`, `calm`, `grin`, `shy`, `stern`, `wistful`). The portrait and the walking sprite both follow it. Sprites are 32×48.
- **Dressed for the weather:** each neighbour has a `wrap` line beside their `look`: a cut (`parka`, `long`, `cloak`), a colour, a trim, the colour of their wool, and a hat unless they keep their own. In winter they have it on out of doors, and in their portraits out of doors too; late in the fall and in the first days of spring it's only the scarf. `World::look` decides.
- **Interface:** smoked oak and aged brass, cream text, a round clock with hands and no digits. No bright blues. The pointer's companion is a small moth.
- **Light:** lamps, windows, fires and glow-worms light the night in visible steps. All three colour channels take the step together, so the edge of a pool of light keeps its hue.
- **Sun:** shadows are long and lie to the west at dawn, shrink by noon and stretch east by evening, and the light runs from rose through white to amber. The sun is up for fifteen and a half hours at midsummer and ten and a half at midwinter; lamps, shop windows and lights in houses go by the sun, not the clock.
- **Indoors:** every home has separate rooms and is furnished for whoever lives there. Furniture has a top, a front and a height.
- **Crops** stand apart in their rows, in three shapes each.
- **Doors** are as tall as the people who use them.
- **Trees:** ten wild kinds in three shapes each, plus six fruit trees, each with its own crown. Fruit sits singly or in pairs in the shaded hollows, and a bearing tree keeps its leaves green so the fruit reads. `farm::wild_tree` decides what grows where.
- **Season, sky and weather** are small brass-rimmed medallions beside the clock. The sky one shows the sun, then the sun going down, then the moon. Rain, storm, snow and wind get one of their own next to the date; a clear day needs none.
- **Roads:** on the farm and in the town they run straight, along the tile grid, so there are square plots to build on. Trails in the wilds bend.
- **The map page** (`game::chart`) is drawn as an inked, colour-washed chart on old paper that changes with the season, your fields and your buildings. Buildings are small, each with its own mark; their names appear only when pointed at, and a red pennant flies where hands are wanted.
- **Round things look round:** the foot of a well, barrel, pot or plinth curves like its rim.
- **Stone:** rocks are solids cut by planes, in eight shapes. Ore runs across them in a seam. Each stretch of the mine dresses its stone (frost, moss, glowing cracks, runes) and strews its own litter on the floor.
- **The Gloam** wears warm charcoal, with every light it has swallowed burning behind its ribs.

Reading that shaped the art: Slynyrd on [projection](https://www.slynyrd.com/blog/2018/3/14/pixelblog-3-graphical-projections-1) and [top-down objects](https://www.slynyrd.com/blog/2019/9/18/pixelblog-21-top-down-objects), Lospec on [coloured outlines](https://lospec.com/articles/pixel-art-outlines-part-2-using-color).

## Where it could go

Thought about, in order of how much they would add for the work. None of it is promised.

**To the days**

1. **A tide.** Low water twice a day uncovers the sandbar, the wreck and things to gather, and gives the beach a clock.
2. **The temple as a floor of your own.** After the bell is taken it stays quiet; it could be swept, lit lamp by lamp, and give a place to plant what grows in the dark.
