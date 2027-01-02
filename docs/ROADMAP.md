# Roadmap

What comes next, and why. The reasons come from three towns played for ten years each by `harness decade`; the stories come from holes that the existing ones left. Each part is a release of its own. Old saves have to keep working through all of it.

## What ten years looked like

A farmer who waters, sells, mends, mines, gives presents and talks to everybody, every day. Three towns for ten years, and then three more for five years with a farmer who digs better:

| | Year 1 | Year 2 | Year 3 | Year 4 | Year 5 | Years 6 to 10 |
|---|---|---|---|---|---|---|
| New scenes | 50 | 5 | 2–6 | 2 | 3–7 | 1 or 2 a year |
| New things said | 2,960 | 410 | 190 | 60–180 | 60–180 | 60–180 |
| Gold in hand at the end | 2k–14k | 8k–24k | 13k–28k | 22k–140k | 91k–222k | 73k–172k |

- **The first year is full and the rest are not.** There are fifty scenes in the first year. In the years after it there were gaps of 100, 126 and 150 days without one.
- **Everybody is a friend too soon.** By the end of the first year 36 neighbours out of 38 are at six hearts, and the town is at its highest rank. From then on presents are only habit.
- **From the fourth year on there's nothing to buy.** A good farm makes 80,000g to 120,000g a year, and the dearest thing for sale is long since bought.
- **Nothing broke.** Nobody got lost, nobody got stuck, and every save could be loaded again.

So: something large to spend money on and to look at afterwards (1.0), and then small stories spread over the long middle (1.1).

## 0.7: Deeper

- [x] Mine floors that are worth walking round: caverns, warrens, lakes, rivers, rifts, pits and halls. Every one can be finished (`tests/floors.rs`).
- [x] Chasms to leap or to drop into.
- [x] Four ways to say thank you for a present, instead of two.
- [x] Nothing grows in front of a notice board.
- [x] `harness decade`: ten years at a sitting, and a report on them.

## 0.8: Reedmere

*Tom Stone's at the wheel, and he won't leave it.* Nobody in Wickmere ever asked what the wheel was for. It opened the old sluice under the mine, and that is how seventeen miners found dry stairs. The water had to go somewhere. It went down on Reedmere, a village of nine houses in the fen, and everybody there sat on their roofs until morning and waited for a boat from Wickmere. None came. They think that the town looked away. The town had forgotten, along with everything else that it forgot on the Night.

- [x] **The fen**, a new country past the Whisperwood's stream: black water, willows, reeds, boardwalks, mist. It opens in the first fall, when there is least to do.
- [x] **In winter it freezes.** The water can be walked on, and what it kept apart is joined. Holes to fish through, ice to cut and sell.
- [x] **Two neighbours and a house on stilts:** Hobb Sallow, who catches eels and rings a bell for a village that isn't there, and his granddaughter Liss, who rows to the edge of the town at night to hear the music and has never come in.
- [x] **A story in six parts** over fall and winter, about being owed something by people who don't know it. Greta learns what Tom's wheel did. The town goes out over the ice, with lamps.
- [x] Conversations, errands, map, wiki, Polish.

## 0.9: The Undersluice

- [x] **A dungeon that is made by hand:** the old drains between the mine and the fen, in six rooms. Three wheels raise and lower the water, and where it stands decides where you can walk. `tests/drains.rs` walks every state of it, to prove that nobody can get stuck.
- [x] Three things that live only down there, and something large that has been guarding a bell.
- [x] When the gate is down the fen drops a yard, and the roofs of Reedmere come up. The map changes for good.

## 1.0: Nine Houses

- [x] Reedmere is rebuilt, a job at a time: six of them, for 139,000g. Mud turns into a green, and the houses get their roofs, lamps and smoke back.
- [x] **Two people come home:** Wil Sallow, who held up a lamp all night when he was ten, and Joan Withy, who taught Barnaby to skate. Ten chapters each.
- [x] Seven scenes, two houses to go into, a chapel with its own bell again, and a hatch with a hot dinner in it on Sundays.
- [x] The rest of the town has things to say about it.

## 1.1: The Long Middle

- [x] Small stories for the years when nothing happened, from the gaps above. Odile's journal, one page for each thing mended in the farmhouse; Margery's other four ships; how many people Nettie has pulled out of the sea; a comic one for the whole town.
- [x] Rounds with Silas, a turn at the gate, supper for a neighbour.
- [x] More of the school: sit in on a lesson, and the children from Reedmere at the empty desks.

## 1.2: The House

- [x] **Furniture**, from Bram's workshop, in five sets. You put it where you like, and the farmhouse is built to be rearranged.
- [x] Papers, floors, fittings, and the colours of the outside.
- [x] **A cellar**, with its own way in from beside the house, where wine, juice and cheese get better.
- [x] Smaller floors at the top of the mine, and ladders that turn up sooner.
- [x] Winter clothes for everybody, snow on every roof, and nine different houses in Reedmere.

## 1.3: The Farm, and Two People on It

- [x] Plots on the farm for buildings that you choose: a greenhouse, a storehouse, a shed.
- [x] **Marriage in full:** going out together, a wedding worth the name, and somebody who lives with you, helps, and still has a job, friends and Friday evenings of their own. They never hurry you, and they never sulk.

## 1.4: North of the Farm

- [x] **Ladder Hill**, joined to the east with Hollow Ridge: an old vineyard of eleven terraces, and a clerk who has bought it without seeing it. Eleven scenes between the third year and the seventh.
- [x] Work that follows the year instead of the day, which somebody else does if you don't.
- [x] What's new in each later year, charted with `harness decade`: from the fifth year on there were one or two scenes a year. Six more, in the widest gaps.

## 1.5: A Prettier Farm

- [x] Thirteen things to put up only because they look nice: hedges that grow together, a rose arch to walk under, a bird bath that songbirds find, a stone lantern, a fountain and the rest. `props/garden.rs` draws them for every season.
