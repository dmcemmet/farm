# Story map

[Wiki home](README.md) · [Villagers](villagers.md) · [Items](items.md) · [Calendar](calendar.md) · [Story](story.md)

What leads to what, who is in it, and where it happens. The pictures are drawn from the game's own scripts. Round boxes are scenes, which start by themselves; square ones are jobs, which are yours to do.

## Thirty years ago

Everything in the game comes out of one night.

```mermaid
flowchart TD
  mine[The mine floods, and the Gloam comes up behind the water] --> isolde[Isolde goes down with a small lamp]
  isolde --> miners[Seventeen miners get out. Alder is the last]
  isolde --> door[She stays to hold the door. Everybody forgets her]
  mine -->|the town blames the light| out[Barnaby begs Odile to put out the Long Lantern]
  out --> margery[The Margery can't find the harbour. Joseph Varley sends his crew off and holds her away from the town]
  margery --> sailor[Nettie buries a sailor with no name]
  margery --> conrad[In Saltreach, a boy of nine watches for a light]
  out --> quill[Margery Quill dies asking if the light is burning. Silas says that it is, and hides her will]
  quill --> oil[No money for oil. The street lamps go out one by one]
  out --> leave[Families leave: the Rudds, the Linds, the Marlows, Rufus]
  door --> odile[Only Odile and Vesper remember]
  odile --> you[She leaves the farm to you]
  conrad --> works[A man who builds lamps that never go out]
```

## The Lantern

The main story. Each flame wants an offering, and gives back a piece of that night.

```mermaid
flowchart TD
  s_vesper_wakes(["Vesper Wakes"])
  s_isolde(["The Hundredth Floor"])
  s_arrival(["Arrival"])
  j_seeds["A Notice, Written by a Moth"]
  s_fen_bell(["Three, and a Rest"])
  s_flame_root(["The Rooted Flame"])
  s_gloam_night(["The Dark at the End of the Lane"])
  s_meteor(["Falling Star"])
  s_mine_opens(["The Mine Gate"])
  s_flame_frost(["The Frost Flame"])
  s_rekindling(["Rekindling"])
  s_the_night(["The Night"])
  s_works_begin(["The Argument in the Square"])
  j_fen_way["A Bell to the South"]
  s_flame_tide(["The Tidal Flame"])
  s_flame_ember(["The Ember Flame"])
  j_visit["Things I Have Missed"]
  s_hill_cave(["A Yard Missing"])
  s_isolde_visit(["Isolde Visits"])
  s_late_first_light(["Down for Tuesdays"])
  s_fen_opens(["The Knot"])
  s_hill_shared(["The Other Vane"])
  s_homecoming(["The Marlows"])
  s_fen_found(["Milk in a Pan"])
  j_fen_posts["Nine Posts"]
  s_fen_ice(["Friday Eels"])
  j_fen_boat["Thirty-One Names"]
  s_fen_lamps(["Somebody Rang for a Boat"])
  j_pails["Two Pails"]
  j_pipecase["A Coat for Seven Pipes"]
  s_fen_inn(["The Other Half of the Tune"])
  s_sluice_cracks(["A Brick from the Lambs'"])
  j_sluice_way["Tom Stone's Wheel"]
  j_fen_boat --> s_fen_lamps
  j_fen_posts --> s_fen_ice
  j_fen_way --> s_fen_opens
  s_arrival --> s_vesper_wakes
  s_arrival --> s_works_begin
  s_fen_bell --> j_fen_way
  s_fen_found --> j_fen_posts
  s_fen_ice --> j_fen_boat
  s_fen_lamps --> j_pails
  s_fen_lamps --> j_pipecase
  s_fen_lamps --> s_fen_inn
  s_fen_lamps --> s_sluice_cracks
  s_fen_opens --> s_fen_found
  s_flame_ember --> s_flame_frost
  s_flame_frost --> s_isolde
  s_flame_root --> s_flame_tide
  s_flame_tide --> s_flame_ember
  s_hill_cave --> s_hill_shared
  s_homecoming --> s_late_first_light
  s_isolde --> s_rekindling
  s_isolde --> s_the_night
  s_rekindling --> j_visit
  s_rekindling --> s_hill_cave
  s_rekindling --> s_isolde_visit
  s_rekindling --> s_late_first_light
  s_sluice_cracks --> j_sluice_way
  s_vesper_wakes --> j_seeds
  s_vesper_wakes --> s_fen_bell
  s_vesper_wakes -->|an offering| s_flame_root
  s_vesper_wakes --> s_gloam_night
  s_vesper_wakes --> s_meteor
  s_vesper_wakes --> s_mine_opens
```

| | Where | Who |
|---|---|---|
| *Vesper Wakes* | [Wickfield Farm](places.md#farm) | [Vesper](villagers/vesper.md) |
| *The Hundredth Floor* | [The mine](mine.md) | [Isolde](villagers/isolde.md) |
| *Arrival* | Saltreach | [Barnaby](villagers/barnaby.md) |
| [A Notice, Written by a Moth](notices.md#seeds) |  | [Vesper](villagers/vesper.md), [Hesper](villagers/hesper.md) |
| *Three, and a Rest* | [The Whisperwood](places.md#forest) | [Liss](villagers/liss.md) |
| *The Rooted Flame* | [The Whisperwood](places.md#forest) | [Vesper](villagers/vesper.md) |
| *The Dark at the End of the Lane* | [Wickfield Farm](places.md#farm) | [Vesper](villagers/vesper.md) |
| *Falling Star* | [Wickfield Farm](places.md#farm) |  |
| *The Mine Gate* | [Hollow Ridge](places.md#mountain) | [Greta](villagers/greta.md), [Emeric](villagers/emeric.md), [Barnaby](villagers/barnaby.md) |
| *The Frost Flame* | [The Whisperwood](places.md#forest) | [Vesper](villagers/vesper.md), [Brother Alder](villagers/alder.md) |
| *Rekindling* | [Wickmere Town](places.md#town) | [Vesper](villagers/vesper.md), [Isolde](villagers/isolde.md), [Barnaby](villagers/barnaby.md), [Hesper](villagers/hesper.md), [Juniper](villagers/juniper.md), [Greta](villagers/greta.md), [Emeric](villagers/emeric.md), [Dot](villagers/dot.md), [Toby](villagers/toby.md), [Pim](villagers/pim.md), [Poppy](villagers/poppy.md), [Brother Alder](villagers/alder.md), [Nettie](villagers/nettie.md), [Maren](villagers/maren.md), [Bram](villagers/bram.md), [Rowan](villagers/rowan.md), [Tamsin](villagers/tamsin.md), [Finn](villagers/finn.md), [Ottilie](villagers/ottilie.md), [Cass](villagers/cass.md) |
| *The Night* | [Wickmere Town](places.md#town) | [Isolde](villagers/isolde.md), [Barnaby](villagers/barnaby.md), [Nettie](villagers/nettie.md) |
| *The Argument in the Square* | [Wickmere Town](places.md#town) | [Barnaby](villagers/barnaby.md), [Bram](villagers/bram.md), [Hesper](villagers/hesper.md) |
| [A Bell to the South](notices.md#fen_way) |  | [Brother Alder](villagers/alder.md), [Nettie](villagers/nettie.md), [Vesper](villagers/vesper.md) |
| *The Tidal Flame* | [The Whisperwood](places.md#forest) | [Vesper](villagers/vesper.md), [Juniper](villagers/juniper.md) |
| *The Ember Flame* | [The Whisperwood](places.md#forest) | [Vesper](villagers/vesper.md), [Barnaby](villagers/barnaby.md), [Hesper](villagers/hesper.md) |
| [Things I Have Missed](notices.md#visit) | [Lampwater Beach](places.md#beach), on the sand | [Isolde](villagers/isolde.md), [Tamsin](villagers/tamsin.md) |
| *A Yard Missing* | [The Press House](places.md#presshouse) | [Clem](villagers/clem.md) |
| *Isolde Visits* | [Wickfield Farm](places.md#farm) | [Isolde](villagers/isolde.md) |
| *Down for Tuesdays* | [Wickmere Town](places.md#town) | [Isolde](villagers/isolde.md) |
| *The Knot* | [The Whisperwood](places.md#forest) | [Liss](villagers/liss.md), [Hobb](villagers/hobb.md) |
| *The Other Vane* | [Ladder Hill](places.md#hill) | [Clem](villagers/clem.md), [Isolde](villagers/isolde.md), [Nettie](villagers/nettie.md), [Barnaby](villagers/barnaby.md), [Hesper](villagers/hesper.md), [Greta](villagers/greta.md) |
| *The Marlows* | [Wickmere Town](places.md#town) | [Mina](villagers/mina.md), [Barnaby](villagers/barnaby.md), [Hesper](villagers/hesper.md), [Bram](villagers/bram.md), [Percival](villagers/percival.md) |
| *Milk in a Pan* | [Reedmere](places.md#fen) | [Hobb](villagers/hobb.md) |
| [Nine Posts](notices.md#fen_posts) |  | [Hobb](villagers/hobb.md), [Emeric](villagers/emeric.md), [Greta](villagers/greta.md) |
| *Friday Eels* | [Reedmere](places.md#fen) | [Hobb](villagers/hobb.md), [Liss](villagers/liss.md), [Greta](villagers/greta.md) |
| [Thirty-One Names](notices.md#fen_boat) |  | [Greta](villagers/greta.md), [Barnaby](villagers/barnaby.md), [Nettie](villagers/nettie.md), [Maren](villagers/maren.md) |
| *Somebody Rang for a Boat* | [Reedmere](places.md#fen) | [Hobb](villagers/hobb.md), [Liss](villagers/liss.md), [Nettie](villagers/nettie.md), [Maren](villagers/maren.md), [Barnaby](villagers/barnaby.md) |
| [Two Pails](notices.md#pails) |  | [Hobb](villagers/hobb.md), [Emeric](villagers/emeric.md) |
| [A Coat for Seven Pipes](notices.md#pipecase) |  | [Liss](villagers/liss.md), [Edda](villagers/edda.md), [Caspian](villagers/caspian.md) |
| *The Other Half of the Tune* | [The Lantern Rest](places.md#inn) | [Liss](villagers/liss.md), [Caspian](villagers/caspian.md), [Dot](villagers/dot.md) |
| *A Brick from the Lambs'* | [Reedmere](places.md#fen) | [Hobb](villagers/hobb.md), [Liss](villagers/liss.md) |
| [Tom Stone's Wheel](notices.md#sluice_way) |  | [Hobb](villagers/hobb.md), [Emeric](villagers/emeric.md), [Greta](villagers/greta.md) |

## Mr Varley, and what Silas kept

One story runs into the other. They can be finished before or after the Lantern is lit.

```mermaid
flowchart TD
  s_varley_comes(["A Gentleman with Drawings"])
  j_var_ask["What People Think"]
  s_varley_offer(["Thirty Thousand"])
  j_var_deed["Who Owns Lantern Head"]
  s_varley_night(["The Wrong Light"])
  j_var_hat["The Good Hat"]
  s_varley_vote(["All Those in Favour"])
  s_varley_stone(["By the Light"])
  j_harbour_lamp["The Right Place"]
  s_vault_light(["The Lamp by the Gate"])
  j_vault_key["The Lamp by the Gate"]
  s_vault_open(["There Is Still Room"])
  j_testament["There Is Still Room"]
  s_vault_family(["A Good One"])
  j_ship1["The Patience"]
  j_testament --> s_vault_family
  j_var_ask --> s_varley_offer
  j_var_deed --> s_varley_night
  j_var_hat --> s_varley_vote
  j_vault_key --> s_vault_open
  s_varley_comes --> j_var_ask
  s_varley_night --> j_var_hat
  s_varley_offer --> j_var_deed
  s_varley_stone --> j_harbour_lamp
  s_varley_stone --> s_vault_light
  s_varley_vote --> s_varley_stone
  s_vault_family --> j_ship1
  s_vault_light --> j_vault_key
  s_vault_open --> j_testament
```

| | Where | Who |
|---|---|---|
| *A Gentleman with Drawings* | [Wickmere Town](places.md#town) | [Barnaby](villagers/barnaby.md), [Mr Varley](villagers/varley.md), [Hesper](villagers/hesper.md), [Pim](villagers/pim.md) |
| [What People Think](notices.md#var_ask) |  | [Barnaby](villagers/barnaby.md), [Sable](villagers/sable.md), [Brother Alder](villagers/alder.md), [Dot](villagers/dot.md) |
| *Thirty Thousand* | [Wickfield Farm](places.md#farm) | [Mr Varley](villagers/varley.md), [Rufus](villagers/rufus.md) |
| [Who Owns Lantern Head](notices.md#var_deed) |  | [Rufus](villagers/rufus.md), [Juniper](villagers/juniper.md), [Tamsin](villagers/tamsin.md), [Barnaby](villagers/barnaby.md) |
| *The Wrong Light* | [Wickmere Town](places.md#town) | [Mr Varley](villagers/varley.md), [Nettie](villagers/nettie.md), [Sable](villagers/sable.md) |
| [The Good Hat](notices.md#var_hat) |  | [Nettie](villagers/nettie.md), [Juniper](villagers/juniper.md), [Emeric](villagers/emeric.md), [Mr Varley](villagers/varley.md) |
| *All Those in Favour* | [Wickmere Town](places.md#town) | [Mr Varley](villagers/varley.md), [Barnaby](villagers/barnaby.md), [Hesper](villagers/hesper.md), [Brother Alder](villagers/alder.md), [Sable](villagers/sable.md), [Dot](villagers/dot.md), [Nettie](villagers/nettie.md) |
| *By the Light* | [Wickmere Town](places.md#town) | [Mr Varley](villagers/varley.md), [Emeric](villagers/emeric.md) |
| [The Right Place](notices.md#harbour_lamp) |  | [Mr Varley](villagers/varley.md), [Ottilie](villagers/ottilie.md), [Jory](villagers/jory.md) |
| *The Lamp by the Gate* | [Wickmere Town](places.md#town) | [Silas](villagers/silas.md) |
| [The Lamp by the Gate](notices.md#vault_key) | [Wickmere Town](places.md#town), by the graveyard gate | [Silas](villagers/silas.md), [Juniper](villagers/juniper.md) |
| *There Is Still Room* | [The Quill Vault](places.md#crypt) | [Silas](villagers/silas.md) |
| [There Is Still Room](notices.md#testament) | [Aboard the Wreck](places.md#wreck), the sea chest | [Silas](villagers/silas.md), [Barnaby](villagers/barnaby.md), [Nettie](villagers/nettie.md), [Mr Varley](villagers/varley.md) |
| *A Good One* | [Wickmere Town](places.md#town) | [Silas](villagers/silas.md), [Mr Varley](villagers/varley.md), [Barnaby](villagers/barnaby.md), [Hesper](villagers/hesper.md), [Juniper](villagers/juniper.md), [Nettie](villagers/nettie.md) |
| [The Patience](notices.md#ship1) |  | [Juniper](villagers/juniper.md), [Ottilie](villagers/ottilie.md), [Dot](villagers/dot.md), [Bram](villagers/bram.md) |

## The Keepers Below

Begins when you walk into the temple, under the sixtieth floor.

```mermaid
flowchart TD
  s_temple_found(["Lime on Your Boots"])
  j_temple["The Keepers Below"]
  s_temple_bell(["That's Enough, Alder"])
  j_temple --> s_temple_bell
  s_temple_found --> j_temple
```

| | Where | Who |
|---|---|---|
| *Lime on Your Boots* | [Hollow Ridge](places.md#mountain) | [Brother Alder](villagers/alder.md) |
| [The Keepers Below](notices.md#temple) |  | [Brother Alder](villagers/alder.md) |
| *That's Enough, Alder* | [Hollow Ridge](places.md#mountain) | [Brother Alder](villagers/alder.md), [Greta](villagers/greta.md), [Hesper](villagers/hesper.md), [Emeric](villagers/emeric.md) |

## Ten years

The town's own story. Barnaby's letter starts it, a few weeks in.

```mermaid
flowchart TD
  s_letter(["Barnaby's Letter"])
  s_the_road(["The Straight Road"])
  s_barnaby_steps_down(["The Short Speech"])
  s_drought(["Half a Bucket"])
  s_send_off(["All Aboard"])
  s_roll_again(["The Roll, Again"])
  s_roll_signed(["Forty-One Names"])
  s_road_bends(["Eleven Minutes"])
  s_election(["The Count"])
  s_rain_comes(["Ordinary Grey"])
  s_late_case(["Three Places"])
  s_late_bend(["Plimm's Bend"])
  s_late_dull(["The Other Side of the Gate"])
  s_late_umbrellas(["Who Loses a Trombone?"])
  s_barnaby_steps_down --> s_election
  s_drought --> s_rain_comes
  s_letter --> s_roll_again
  s_letter --> s_roll_signed
  s_rain_comes --> s_late_dull
  s_rain_comes --> s_late_umbrellas
  s_road_bends --> s_late_bend
  s_send_off --> s_late_case
  s_the_road --> s_road_bends
```

| | Where | Who |
|---|---|---|
| *Barnaby's Letter* | [The Lantern Rest](places.md#inn) | [Barnaby](villagers/barnaby.md), [Mina](villagers/mina.md), [Greta](villagers/greta.md), [Dot](villagers/dot.md), [Hesper](villagers/hesper.md), [Nettie](villagers/nettie.md), [Bram](villagers/bram.md), [Toby](villagers/toby.md) |
| *The Straight Road* | [The Lantern Rest](places.md#inn) | [Barnaby](villagers/barnaby.md), [Mina](villagers/mina.md), [Linnea](villagers/linnea.md), [Gus](villagers/gus.md), [Hollis](villagers/hollis.md), [Caspian](villagers/caspian.md), [Greta](villagers/greta.md) |
| *The Short Speech* | [The Lantern Rest](places.md#inn) | [Barnaby](villagers/barnaby.md), [Dot](villagers/dot.md), [Hesper](villagers/hesper.md), [Nettie](villagers/nettie.md), [Mina](villagers/mina.md) |
| *Half a Bucket* | [Wickmere Town](places.md#town) | [Mina](villagers/mina.md), [Barnaby](villagers/barnaby.md), [Brother Alder](villagers/alder.md), [Hollis](villagers/hollis.md), [Linnea](villagers/linnea.md), [Gus](villagers/gus.md), [Pim](villagers/pim.md) |
| *All Aboard* | [Wickmere Town](places.md#town) | [Pim](villagers/pim.md), [Poppy](villagers/poppy.md), [Finn](villagers/finn.md), [Dot](villagers/dot.md), [Gus](villagers/gus.md), [Toby](villagers/toby.md), [Mina](villagers/mina.md), [Oswin](villagers/oswin.md), [Bettany](villagers/bettany.md), [Cass](villagers/cass.md), [Jory](villagers/jory.md), [Percival](villagers/percival.md), [Nettie](villagers/nettie.md), [Ottilie](villagers/ottilie.md) |
| *The Roll, Again* | [Wickmere Town](places.md#town) | [Barnaby](villagers/barnaby.md), [Hesper](villagers/hesper.md), [Mina](villagers/mina.md), [Isolde](villagers/isolde.md), [Nettie](villagers/nettie.md) |
| *Forty-One Names* | [The Lantern Rest](places.md#inn) | [Barnaby](villagers/barnaby.md), [Hesper](villagers/hesper.md), [Caspian](villagers/caspian.md), [Dot](villagers/dot.md) |
| *Eleven Minutes* | [Wickmere Town](places.md#town) | [Greta](villagers/greta.md), [Gus](villagers/gus.md), [Hollis](villagers/hollis.md) |
| *The Count* | [Wickmere Town](places.md#town) | [Ottilie](villagers/ottilie.md), [Mina](villagers/mina.md), [Hollis](villagers/hollis.md), [Nettie](villagers/nettie.md), [Barnaby](villagers/barnaby.md), [Gus](villagers/gus.md) |
| *Ordinary Grey* | [Wickmere Town](places.md#town) | [Hesper](villagers/hesper.md), [Sunniva](villagers/sunniva.md), [Caspian](villagers/caspian.md), [Edda](villagers/edda.md), [Hollis](villagers/hollis.md), [Toby](villagers/toby.md), [Mina](villagers/mina.md), [Oswin](villagers/oswin.md) |
| *Three Places* | [Penhallow's General](places.md#store) | [Mina](villagers/mina.md), [Oswin](villagers/oswin.md) |
| *Plimm's Bend* | [Wickmere Town](places.md#town) | [Greta](villagers/greta.md), [Gus](villagers/gus.md) |
| *The Other Side of the Gate* | [The Lantern Rest](places.md#inn) | [Hollis](villagers/hollis.md), [Barnaby](villagers/barnaby.md), [Mina](villagers/mina.md), [Nettie](villagers/nettie.md), [Caspian](villagers/caspian.md), [Greta](villagers/greta.md), [Silas](villagers/silas.md), [Hesper](villagers/hesper.md), [Linnea](villagers/linnea.md) |
| *Who Loses a Trombone?* | [Wickmere Town](places.md#town) | [Mina](villagers/mina.md), [Oswin](villagers/oswin.md), [Caspian](villagers/caspian.md), [Isolde](villagers/isolde.md), [Magnus](villagers/magnus.md), [Clem](villagers/clem.md) |

## Who is in what

Scenes in italics, jobs plain. Everybody also has ten chapters of their own, which are on their page.

| Neighbour | Scenes | Jobs |
|---|---|---|
| [Maren](villagers/maren.md) | *Rekindling*, *The Lean*, *Two Lamps*, *The Flood*, *Somebody Rang for a Boat*, *Sixty-Two and a Dog* | [Something That Floats](notices.md#boat), [A Proper Fish](notices.md#bait), [Thirty-One Names](notices.md#fen_boat), [The Good Receipt](notices.md#ship2) |
| [Rowan](villagers/rowan.md) | *Rekindling*, *The Owl*, *Ilse's Bench*, *Both Feet* | [Offcuts](notices.md#owl) |
| [Sable](villagers/sable.md) | *In the Middle of a Word*, *All It Wanted Was Manners*, *I Hope She Is Tall*, *Two Cats on One Wall*, *Stir Until You Are Sorry*, *The Sheets Were Already On*, *The Mare Likes the Clearing*, *Better Than a Fence*, *The Gap in the Sky*, *The Wrong Light*, *All Those in Favour* | [Glass, for Science](notices.md#comet), [The Bottom Shelf](notices.md#stock), [What People Think](notices.md#var_ask), [Past the Back Door](notices.md#hush_way), [Three Without a Lid](notices.md#whispers), [Two Swords](notices.md#hunter) |
| [Toby](villagers/toby.md) | *First Loaves*, *Rekindling*, *Char Loaf*, *The City Letter*, *Barnaby's Letter*, *Ordinary Grey*, *All Aboard*, *Gertrude Goes Cold* | [A Friend for Neil](notices.md#neil) |
| [Juniper](villagers/juniper.md) | *No More Buckets*, *The Tidal Flame*, *Rekindling*, *Goblet or Egg Cup*, *The Bottom Line*, *One and One*, *A Good One*, *Sixty-Two and a Dog*, *Not Lost* | [Lost Property](notices.md#pages), [A Question for the Class](notices.md#bell), [Five Empty Boards](notices.md#net), [Who Owns Lantern Head](notices.md#var_deed), [The Good Hat](notices.md#var_hat), [The Lamp by the Gate](notices.md#vault_key), [Past the Back Door](notices.md#hush_way), [How Many](notices.md#count), [The Patience](notices.md#ship1), [The Other Patience](notices.md#ship4) |
| [Caspian](villagers/caspian.md) | *First Music*, *Requests*, *A Letter from His Sister*, *Forty-One Names*, *The Flood*, *The Straight Road*, *Ordinary Grey*, *Hesper Is Ninety*, *One and One*, *The Other Half of the Tune*, *Both Feet*, *The Other Side of the Gate*, *Who Loses a Trombone?* | [A Rhyme for Wickmere](notices.md#rhyme), [Glasses](notices.md#jug), [A Coat for Seven Pipes](notices.md#pipecase), [The G That Coughs](notices.md#felts) |
| [Linnea](villagers/linnea.md) | *Most of a Fence*, *Somebody Makes the Doctor Tea*, *The Flood*, *The Straight Road*, *Half a Bucket*, *The Other Side of the Gate* | [The Bottom Shelf](notices.md#stock), [Neighbours of the Four-Legged Kind](notices.md#hay), [Something to Mend With](notices.md#thread), [A Pot for Every Sill](notices.md#posy) |
| [Emeric](villagers/emeric.md) | *The Mine Gate*, *Rekindling*, *Fancy Hinge*, *The Hot Springs*, *By the Light*, *That's Enough, Alder*, *They Go All the Way Down*, *E Flat* | [Not a Horseshoe](notices.md#rose), [A Spring for a Clock](notices.md#tick), [The Good Hat](notices.md#var_hat), [Nine Posts](notices.md#fen_posts), [Two Pails](notices.md#pails), [Tom Stone's Wheel](notices.md#sluice_way) |
| [Barnaby](villagers/barnaby.md) | *Arrival*, *The Argument in the Square*, *A Night or Two*, *Bread, Mostly*, *Wren Comes Home*, *First Music*, *The Mine Gate*, *The Ember Flame*, *Rekindling*, *The Wedding*, *The Night*, *Barnaby's Letter*, *Forty-One Names*, *The Flood*, *The Straight Road*, *The Short Speech*, *The Count*, *The Marlows*, *Half a Bucket*, *Hesper Is Ninety*, *The Roll, Again*, *A Gentleman with Drawings*, *All Those in Favour*, *A Good One*, *Somebody Rang for a Boat*, *A Chair in the Mud*, *Bend Your Knees*, *Thirty-One of Us*, *A Committee for the Hole*, *Mind the Hole*, *Not Lost*, *Sixty-Six*, *The Other Vane*, *Every Lamp in the Town*, *Gertrude Goes Cold*, *The Other Side of the Gate* | [A Civic Matter (Beans)](notices.md#beans), [What People Think](notices.md#var_ask), [Who Owns Lantern Head](notices.md#var_deed), [There Is Still Room](notices.md#testament), [Three Without a Lid](notices.md#whispers), [Thirty-One Names](notices.md#fen_boat) |
| [Hesper](villagers/hesper.md) | *The Argument in the Square*, *Lamps Lit*, *I Hope She Is Tall*, *First Music*, *The Ember Flame*, *Rekindling*, *The Wedding*, *Barnaby's Letter*, *Forty-One Names*, *The Flood*, *The Short Speech*, *The Marlows*, *Ordinary Grey*, *Hesper Is Ninety*, *One and One*, *The Roll, Again*, *A Gentleman with Drawings*, *All Those in Favour*, *A Good One*, *That's Enough, Alder*, *A Committee for the Hole*, *Mind the Hole*, *Sixty-Six*, *The Other Vane*, *Both Feet*, *Number One*, *Number Two*, *Gertrude Goes Cold*, *The Other Side of the Gate* | [A Rhyme for Wickmere](notices.md#rhyme), [Red, If You Have It](notices.md#wool), [A Notice, Written by a Moth](notices.md#seeds), [Wicks Wanted](notices.md#wicks), [Three Without a Lid](notices.md#whispers), [Two Swords](notices.md#hunter) |
| [Dot](villagers/dot.md) | *Water in the Square*, *First Loaves*, *Rekindling*, *The City Letter*, *Barnaby's Letter*, *Forty-One Names*, *The Flood*, *The Short Speech*, *All Aboard*, *All Those in Favour*, *The Other Half of the Tune*, *The Hatch*, *Sixty-Two and a Dog*, *Both Feet*, *Number One*, *Number Two*, *Gertrude Goes Cold* | [Glasses](notices.md#jug), [What People Think](notices.md#var_ask), [How Many](notices.md#count), [The Patience](notices.md#ship1) |
| [Gus](villagers/gus.md) | *The Straight Road*, *Eleven Minutes*, *The Count*, *Half a Bucket*, *All Aboard*, *Mind the Hole*, *Sixty-Two and a Dog*, *Plimm's Bend* | [Taste This](notices.md#taste), [Overdue](notices.md#marks), [Five Empty Boards](notices.md#net) |
| [Pim](villagers/pim.md) | *Lamps Lit*, *Water in the Square*, *The School Bell*, *Rekindling*, *The Noise*, *The Flood*, *Half a Bucket*, *All Aboard*, *One and One*, *A Gentleman with Drawings*, *Keep Off*, *Five at Their Desks*, *A Committee for the Hole*, *Mind the Hole*, *Every Lamp in the Town*, *Both Feet*, *Number One* | [HEROES WANTED](notices.md#quest), [Five Empty Boards](notices.md#net) |
| [Mina](villagers/mina.md) | *Barnaby's Letter*, *A Ship*, *The Flood*, *The Straight Road*, *The Short Speech*, *The Count*, *The Marlows*, *Half a Bucket*, *Ordinary Grey*, *All Aboard*, *One and One*, *The Roll, Again*, *A Committee for the Hole*, *Mind the Hole*, *Every Lamp in the Town*, *The Other Side of the Gate*, *Who Loses a Trombone?*, *Three Places* | [Stock Taking](notices.md#ledger) |
| [Oswin](villagers/oswin.md) | *Ordinary Grey*, *All Aboard*, *Number One*, *Who Loses a Trombone?*, *Three Places* | [A Friend for Neil](notices.md#neil), [For the Bees, Please](notices.md#bees), [Three Without a Lid](notices.md#whispers) |
| [Poppy](villagers/poppy.md) | *Bread, Mostly*, *The School Bell*, *Rekindling*, *The Flood*, *All Aboard*, *One and One*, *Five at Their Desks*, *A Committee for the Hole*, *Mind the Hole*, *Both Feet* | [HEROES WANTED](notices.md#quest), [Case Number Twelve](notices.md#case), [Case Number Thirty-One](notices.md#hole) |
| [Bram](villagers/bram.md) | *The Argument in the Square*, *The Barn Stands*, *Rekindling*, *Ilse's Bench*, *Barnaby's Letter*, *The Marlows*, *A Chair in the Mud*, *Mind the Hole* | [Taste This](notices.md#taste), [Door Wants Doing](notices.md#pie), [Case Number Thirty-One](notices.md#hole), [The Patience](notices.md#ship1) |
| [Greta](villagers/greta.md) | *The Mine Gate*, *Rekindling*, *Barnaby's Letter*, *The Straight Road*, *Eleven Minutes*, *That's Enough, Alder*, *Friday Eels*, *They Go All the Way Down*, *Thirty-One of Us*, *The Other Vane*, *Every Lamp in the Town*, *Gertrude Goes Cold*, *The Other Side of the Gate*, *Plimm's Bend* | [Offcuts](notices.md#owl), [Bad Iron, Good Iron](notices.md#cup), [Overdue](notices.md#marks), [Something for Page Ninety](notices.md#bestiary), [Nine Posts](notices.md#fen_posts), [Thirty-One Names](notices.md#fen_boat), [Tom Stone's Wheel](notices.md#sluice_way), [Case Number Thirty-One](notices.md#hole), [The Button](notices.md#ship3) |
| [Hollis](villagers/hollis.md) | *The Barn Stands*, *The Straight Road*, *Eleven Minutes*, *The Count*, *Half a Bucket*, *Ordinary Grey*, *The Other Side of the Gate* | [A Civic Matter (Beans)](notices.md#beans), [Neighbours of the Four-Legged Kind](notices.md#hay), [Heavy Sort](notices.md#flour), [A Stick for a Bean](notices.md#bean) |
| [Edda](villagers/edda.md) | *Ordinary Grey*, *Gertrude Goes Cold* | [Red, If You Have It](notices.md#wool), [For the Bees, Please](notices.md#bees), [Something to Mend With](notices.md#thread), [A Coat for Seven Pipes](notices.md#pipecase), [The G That Coughs](notices.md#felts) |
| [Brother Alder](villagers/alder.md) | *The Frost Flame*, *Rekindling*, *Half a Bucket*, *Hesper Is Ninety*, *All Those in Favour*, *Lime on Your Boots*, *That's Enough, Alder* | [Lost Property](notices.md#pages), [Bad Iron, Good Iron](notices.md#cup), [Lights on the Ridge](notices.md#candle), [What People Think](notices.md#var_ask), [The Keepers Below](notices.md#temple), [Past the Back Door](notices.md#hush_way), [A Bell to the South](notices.md#fen_way), [Case Number Thirty-One](notices.md#hole) |
| [Nettie](villagers/nettie.md) | *Rekindling*, *The Night*, *Barnaby's Letter*, *A Ship*, *The Flood*, *The Short Speech*, *The Count*, *Hesper Is Ninety*, *All Aboard*, *The Roll, Again*, *The Wrong Light*, *All Those in Favour*, *A Good One*, *Somebody Rang for a Boat*, *Sixty-Two and a Dog*, *Not Lost*, *The Other Vane*, *The Other Side of the Gate* | [Glasses](notices.md#jug), [Stock Taking](notices.md#ledger), [A Proper Fish](notices.md#bait), [A Hundred and Nine Steps](notices.md#steps), [Five Empty Boards](notices.md#net), [The Good Hat](notices.md#var_hat), [There Is Still Room](notices.md#testament), [Three Without a Lid](notices.md#whispers), [A Bell to the South](notices.md#fen_way), [Thirty-One Names](notices.md#fen_boat), [How Many](notices.md#count), [The Good Receipt](notices.md#ship2) |
| [Vesper](villagers/vesper.md) | *Vesper Wakes*, *The Rooted Flame*, *The Tidal Flame*, *The Ember Flame*, *The Frost Flame*, *Rekindling*, *The Dark at the End of the Lane*, *Something in the Attic* | [A Notice, Written by a Moth](notices.md#seeds), [A Bell to the South](notices.md#fen_way) |
| [Zephyrine](villagers/zephyrine.md) |  | [One Small Favour](notices.md#cart) |
| [Isolde](villagers/isolde.md) | *The Hundredth Floor*, *Rekindling*, *Isolde Visits*, *The Night*, *The Roll, Again*, *The Other Vane*, *Number Two*, *Down for Tuesdays*, *Who Loses a Trombone?* | [Things I Have Missed](notices.md#visit) |
| [Ottilie](villagers/ottilie.md) | *Open for Ships*, *Rekindling*, *Counting Ships*, *A Ship*, *The Flood*, *The Count*, *All Aboard*, *Sixty-Two and a Dog*, *Not Lost* | [Something That Floats](notices.md#boat), [Door Wants Doing](notices.md#pie), [Regulations, Section Nine](notices.md#berth), [The Right Place](notices.md#harbour_lamp), [How Many](notices.md#count), [The Patience](notices.md#ship1), [The Good Receipt](notices.md#ship2), [The Other Patience](notices.md#ship4) |
| [Jory](villagers/jory.md) | *Open for Ships*, *A Ship*, *Hesper Is Ninety*, *All Aboard* | [HELP WITH A LETTER!!!](notices.md#letter), [The Right Place](notices.md#harbour_lamp), [The Good Receipt](notices.md#ship2), [The Other Patience](notices.md#ship4) |
| [Wren](villagers/wren.md) | *Wren Comes Home*, *One and One* | [A Rhyme for Wickmere](notices.md#rhyme), [Overdue](notices.md#marks) |
| [Percival](villagers/percival.md) | *The School Bell*, *The Marlows*, *All Aboard*, *One and One*, *Five at Their Desks* | [HELP WITH A LETTER!!!](notices.md#letter), [A Question for the Class](notices.md#bell) |
| [Bettany](villagers/bettany.md) | *The Rudds Come Home*, *All Aboard* | [Fiber, and a Listening Ear](notices.md#knot), [No Known Address](notices.md#parcel) |
| [Cass](villagers/cass.md) | *The Rudds Come Home*, *Rekindling*, *The Flood*, *All Aboard*, *Sixty-Two and a Dog* | [Overdue](notices.md#marks), [Fiber, and a Listening Ear](notices.md#knot), [No Rush](notices.md#oar), [No Known Address](notices.md#parcel), [How Many](notices.md#count) |
| [Finn](villagers/finn.md) | *The Rudds Come Home*, *Rekindling*, *The Noise*, *A Ship*, *The Flood*, *All Aboard*, *One and One*, *Five at Their Desks* | [Case Number Twelve](notices.md#case), [No Rush](notices.md#oar), [GULL FOOD](notices.md#gull) |
| [Ambrose](villagers/ambrose.md) | *The Shutters Open*, *One and One* | [Glass, for Science](notices.md#comet), [One Small Favour](notices.md#cart), [A Spring for a Clock](notices.md#tick) |
| [Sunniva](villagers/sunniva.md) | *The Shutters Open*, *Ordinary Grey*, *One and One* | [Not a Horseshoe](notices.md#rose), [Blue!](notices.md#blue) |
| [Tamsin](villagers/tamsin.md) | *Rekindling*, *The Tally* | [Things I Have Missed](notices.md#visit), [GULL FOOD](notices.md#gull), [A Hundred and Nine Steps](notices.md#steps), [Who Owns Lantern Head](notices.md#var_deed) |
| [Nell](villagers/nell.md) | *First Loaves*, *Gertrude Goes Cold* | [Heavy Sort](notices.md#flour) |
| [Rufus](villagers/rufus.md) | *Thirty Thousand* | [No Known Address](notices.md#parcel), [Who Owns Lantern Head](notices.md#var_deed) |
| [Mr Varley](villagers/varley.md) | *A Gentleman with Drawings*, *Thirty Thousand*, *The Wrong Light*, *All Those in Favour*, *By the Light*, *A Good One*, *Not Lost* | [The Good Hat](notices.md#var_hat), [The Right Place](notices.md#harbour_lamp), [There Is Still Room](notices.md#testament), [The Other Patience](notices.md#ship4) |
| [Silas](villagers/silas.md) | *The Lamp by the Gate*, *There Is Still Room*, *A Good One*, *Mr Penn's Pole*, *Not Lost*, *Every Lamp in the Town*, *The Other Side of the Gate* | [Wicks Wanted](notices.md#wicks), [The Lamp by the Gate](notices.md#vault_key), [There Is Still Room](notices.md#testament), [The Button](notices.md#ship3) |
| [Magnus](villagers/magnus.md) | *Who Loses a Trombone?* | [A Pot for Every Sill](notices.md#posy) |
| [Gideon](villagers/gideon.md) | *A Night or Two* | [Something for Page Ninety](notices.md#bestiary), [Her Good Side](notices.md#label) |
| [Hobb](villagers/hobb.md) | *The Knot*, *Milk in a Pan*, *Friday Eels*, *Somebody Rang for a Boat*, *A Brick from the Lambs'*, *They Go All the Way Down*, *A Chair in the Mud*, *Keep Off*, *Put It Down, Son*, *E Flat*, *The Hatch*, *Thirty-One of Us* | [Nine Posts](notices.md#fen_posts), [Two Pails](notices.md#pails), [Tom Stone's Wheel](notices.md#sluice_way) |
| [Liss](villagers/liss.md) | *Three, and a Rest*, *The Knot*, *Friday Eels*, *Somebody Rang for a Boat*, *The Other Half of the Tune*, *A Brick from the Lambs'*, *They Go All the Way Down*, *A Chair in the Mud*, *Keep Off*, *Put It Down, Son*, *E Flat*, *Thirty-One of Us*, *Five at Their Desks* | [A Coat for Seven Pipes](notices.md#pipecase) |
| [Wil](villagers/wil.md) | *Put It Down, Son*, *Bend Your Knees*, *E Flat*, *The Hatch*, *Thirty-One of Us* | [A Stick for a Bean](notices.md#bean) |
| [Joan](villagers/joan.md) | *Bend Your Knees*, *E Flat*, *Thirty-One of Us* | [The G That Coughs](notices.md#felts) |
| [Clem](villagers/clem.md) | *Eleven Terraces, Productive*, *Not in the Deed*, *Sixty-Six*, *Claimed*, *A Yard Missing*, *The Other Vane*, *Every Lamp in the Town*, *Both Feet*, *Number One*, *Number Two*, *Lived In*, *Who Loses a Trombone?* | [Her Good Side](notices.md#label) |
