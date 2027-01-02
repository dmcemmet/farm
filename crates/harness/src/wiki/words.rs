//! What the game's data can't say for itself: who people are, what places are like, what happens in a scene.
//! Everything here is looked up by id, and `docs` stops if an entry is missing.

pub fn find(v: &[(&'static str, &'static str)], id: &str) -> &'static str {
    v.iter().find(|k| k.0 == id).unwrap_or_else(|| panic!("wiki: nothing written about {id}")).1
}

/// A few sentences about everybody. The rest of their pages is worked out from the game's own data.
pub const PEOPLE: [(&str, &str); 46] = [
    ("maren", "Builds boats on Lampwater Beach that nobody has ordered yet. Her mother sailed out the year the Lantern went dark and couldn't find her way back. Shares a hut, and an unfinished argument, with Nettie."),
    ("rowan", "Bram's son, who carves owls and hides them. His mother Ilse made fiddles, and neither he nor his father has said her name in years."),
    ("sable", "Lives alone in the Whisperwood with herbs, a telescope and very little patience. She once found that a star was missing, and nobody would print it."),
    ("toby", "Dot and Gus's elder son, up at four every morning to bake. A grand bakery in the city wants him. He'd rather have an oven of his own here."),
    ("juniper", "Runs the museum, and is looking for one night that has been cut out of the town ledger. Barnaby's daughter, which turns out to matter."),
    ("caspian", "A bard who stopped for a night at the inn two years ago and hasn't paid for it since. He has a song about Wickmere with a verse missing."),
    ("linnea", "The town doctor. Looks after everybody and forgets that she counts. Disapproves of Sable's tonics, mostly because they work."),
    ("emeric", "The blacksmith, Greta's grandson. Says little, breaks nothing, and makes iron roses in secret."),
    ("barnaby", "Mayor for longer than anyone wanted the job, and kinder than he is brave. He was the one who asked for the Lantern to be put out, and he has a locked drawer to prove it."),
    ("hesper", "The oldest person in Wickmere, Barnaby's mother and Juniper's grandmother. Some days she knows everybody, and some days she knows only the past, which is how she remembers what the rest forgot."),
    ("dot", "Keeps the Lantern Rest, and with it most of the town. Married to Gus, mother of Toby and Pim, and more tired than she lets on."),
    ("gus", "The inn's cook, washed up on the beach years ago with no memory and very good knife skills. Dot kept him."),
    ("pim", "Dot and Gus's younger boy. Collects slimes, dares and trouble. Braver than he should be, about everything but the dark."),
    ("mina", "Owns the general store and knows what everything costs. Closed on Wednesdays, for reasons she won't give. Oswin's wife and Poppy's mother."),
    ("oswin", "Mina's husband. Keeps bees and speaks softly so as not to surprise them, or anyone else."),
    ("poppy", "Mina and Oswin's daughter, a detective who isn't quite ten. Nobody told her that the big case would be real."),
    ("bram", "Carpenter. Builds the town back up and means it literally. A widower and Rowan's father, better with oak than with words."),
    ("greta", "Ran the smithy until her hands went, and now runs everybody else. Her husband Tom stayed at the lift wheel on the night the mine flooded."),
    ("hollis", "Keeps the ranch across the river and sells you your animals. Gentle, slow and generally right. He and Edda have a yellow room that nobody sleeps in."),
    ("edda", "Weaves at the ranch, on a loom older than the inn. Hollis's wife. Edda is the one who opens the door to the yellow room."),
    ("alder", "The hermit on the ridge. He was the ninth of the seventeen miners Isolde brought out, and he went up the mountain and didn't come down. He once walked Hesper home from a dance."),
    ("nettie", "A sea captain, retired to Maren's hut with a gull called Bernard. She hasn't taken a boat out in the dark since the Night, and says that it's her knees."),
    ("vesper", "A lantern-moth, which is a kind of spirit. She kept the light with Odile, lives at the shrine on your farm, and teaches you what your great-aunt knew."),
    ("zephyrine", "Turns up with a cart on Saturdays and is gone by night. Never answers a question directly, though she'll tell you one true thing at a time."),
    ("isolde", "Your great-aunt's sister, and the other keeper of the Long Lantern. She has been holding a door shut at the bottom of the mine for thirty years. She comes home at the end of the story."),
    ("ottilie", "Harbourmaster of a harbour with no ships in it. Keeps the log anyway, as her mother did, to the quarter-hour. Jory's aunt."),
    ("jory", "Ottilie's nephew and deckhand, who drops things. Buys far more bread than one person can eat once Nell comes to the bakery."),
    ("wren", "Has a tea room and bookshop, once there's a roof on it. Somebody keeps leaving pressed flowers in the poetry."),
    ("percival", "The schoolteacher. Stammers a little, reads out the names of children who left long ago, and has been hiding flowers in library books."),
    ("bettany", "Makes nets, and knots that hold. Married to Cass, mother of Finn. Says out loud what her husband doesn't."),
    ("cass", "Fishes alone from a boat with two oars. The second belonged to his brother Davy, who went out and didn't come back. The quietest person in the town."),
    ("finn", "Bettany and Cass's boy, and at present a gull. It's going very well."),
    ("ambrose", "A clockmaker who retired and forgot to stop. Fifty-one clocks, one lost hour, and one wife whose eyes are failing."),
    ("sunniva", "Paints the sea, over and over. She is losing her sight, and is trying to look at everything first. Ambrose's wife."),
    ("tamsin", "Sweeps a lighthouse that has had no light for thirty years, because somebody ought to be there when it's wanted. There are two coat hooks in it, and she'd like to know whose the other one was."),
    ("nell", "A miller whose mill was taken by a flood. She followed a flour cart forty miles to see who was buying, and stayed to bake with Toby."),
    ("rufus", "The postman, born over the post office. He was the telegram boy on the night the lantern went out, and came home thirty years later to finish the round. One letter is left, and nobody can read the name on it."),
    ("varley", "Builds lamps that never go out, and wants to put the biggest of them where the Long Lantern stands. Polite, clever, and never out of doors after dark if he can help it. He arrives in the first spring, once the town has begun to mend itself."),
    ("silas", "The lamplighter. He has gone round the town with a ladder and a can of oil every evening for fifty-six years, one lamp at a time, and lives in a lodge that's mostly roof. There's one lamp he walks past."),
    ("magnus", "The florist, in the shop by the rose garden. He sells seeds and bouquets, and wants flowers from you: wild ones and grown ones, but only what's in season. He talks to the slow ones."),
    ("gideon", "Draws monsters for a book nobody has asked for, and lives in a tent by the river. He turns up in the second spring, for a night or two, and stays. He'll pay well for the rarest bits of what you meet in the mine."),
    ("hobb", "Catches eels in Reedmere, where there used to be nine houses. Every evening he rings a bell that nobody in Wickmere can hear. You meet him past the Whisperwood, once somebody has undone the hurdle."),
    ("liss", "Hobb's granddaughter, who is fifteen and has never been into the town. She makes pipes out of reeds and knows half of a tune."),
    ("wil", "Hobb's son and Liss's father, who steers a coal barge and says very little. He comes home when his old house is mended."),
    ("joan", "She sang in Reedmere before the flood, and in a laundry in Saltreach after it. She comes home when her house is mended, with a piano."),
    ("clem", "A clerk from the bank in Saltreach who bought a vineyard without seeing it. She's up on Ladder Hill at weekends from the third spring, and moves in when [the press house](@/vineyard.md) has a roof. Knows everything that there is in books about wine."),
];

/// And about every place.
pub const PLACES: [(&str, &str); 48] = [
    ("farm", "Yours, and Odile's before you. Eighty tiles by fifty-six, with the house and yard along the north side, a wide clear field in the middle, a pond, and ruins of a coop and a barn. Vesper's shrine is here too. The road to the town leaves from the east side and the path to the Whisperwood from the south."),
    ("farmhouse", "A kitchen, a bedroom and a hole in the roof. It has four repairs of its own, and Bram can make it bigger twice."),
    ("cellar", "Cool and dark, with a brick vault and room for two dozen casks. Bram digs it, and the hatch is on the left of the house. Wine and cheese get better down here if you leave them alone."),
    ("greenhouse", "Glass on a low brick wall, with room for a hundred and forty-four crops in four beds round a lily pool. It can be any season outside. [You choose where it stands](@/plots.md)."),
    ("storehouse", "Four big chests and a dry floor. What's in them counts as if it were in your bag when you make or order something. [You choose where it stands](@/plots.md)."),
    ("workshed", "Room for two dozen machines, and all of them a quarter quicker than they'd be outside. [You choose where it stands](@/plots.md)."),
    ("coop", "Chickens, ducks and rabbits sleep here, once you've mended it."),
    ("barn", "Cows, goats, sheep, alpacas and pigs, once there's a roof."),
    ("town", "Between the river and the sea. The square with its fountain is the middle of it, with the inn and a row of four townhouses along the north side: the shop, the clinic, the post office and the tea room. The market and quay are to the east, the school and museum on the north street, and the green in the south. The Long Lantern stands alone on Lantern Head, in the far south-east. The carpenter and the ranch are over the bridge."),
    ("forest", "Old trees, foxgloves, a pond, and the shrine with four empty bowls. The best place for wild food in every season. Sable's cottage is in the north."),
    ("beach", "Sand, a long pier and tide pools. Shells, coral and sea glass wash up every day of the year."),
    ("mountain", "Rock, thin air and a long view. The gate to the mine is here, with a quarry, hot springs, a telescope and Alder's hut."),
    ("inn", "The middle of town life: a bar, a great hearth, a small stage and a cat called Ballast. Meals by day, company from six. [More about the evenings](@/inn.md)."),
    ("inn_up", "Where the Fennicks sleep, under the beams."),
    ("store", "Seeds for the season, compost, bait and baking things. Later on, saplings. The Penhallows live behind the shop."),
    ("smithy", "Emeric sells ore and coal, opens geodes for 25g, and reworks your tools."),
    ("carpenter", "Bram builds your house, coop and barn bigger. Rowan's owls are behind the timber stack."),
    ("clinic", "Tea, honey and a talking-to from Doctor Frost."),
    ("museum", "Five rooms of cases, most of them waiting for something. [What Juniper would like](@/museum.md)."),
    ("manor", "Barnaby, Hesper and Juniper Quill, and a study with a locked drawer."),
    ("ranch", "Buy animals, hay and heart treats from Hollis. Edda's loom is in the next room."),
    ("beachhut", "Half a boat and two people who argue about it."),
    ("witchhut", "Herbs, charts, a cauldron and a chair that isn't meant for visitors."),
    ("hermitage", "One bed, one cup, and a niche with a lamp in it."),
    ("void", "Where Zephyrine is when it isn't Saturday. You can't go there."),
    ("tearoom", "Bookshelves to the ceiling and a pot always on. Shut until the roof is mended."),
    ("school", "Six desks, a stove and a very old roll. Shut until it has slates."),
    ("harbour", "The harbourmaster's office and shop. A mended chandlery earns you 5% more for everything you ship."),
    ("netloft", "The Rudds live under the nets. Shut until it has a floor."),
    ("gablehouse", "Fifty-one clocks on one side and four hundred paintings of the sea on the other. Shut until somebody opens the shutters."),
    ("lamphouse", "The keepers' cottage below the tower. Two beds, two hooks by the door."),
    ("bakery", "The first new house in thirty years. Toby bakes, Nell mills, and there's a different pie each day."),
    ("postoffice", "Rufus Lark's counter and, behind it, his room. A rack of cards, a tin for the money and a hole for everybody's letters. Send a card the day before a birthday."),
    ("cove", "East of the beach, a spit of sand and black rocks with the sea on three sides: a heap of stones that everybody adds to, and an old ship with her back broken. Shells and glass wash up here too."),
    ("wreck", "You climb in through a hole in her side. The deck has come down into the hold, the sea runs in and out of it, and the master's sea chest is still in the cabin. There's no getting in until you have a reason to look."),
    ("crypt", "The Quills' vault, in the graveyard over the river. Three old tombs and a newer one, with an empty place beside it. Locked; somebody in the town knows where the key is."),
    ("lodge", "One table, one good chair and two bowls. The Council gave it to Silas with the job, and hasn't been back to look at the roof."),
    ("temple", "Somewhere between the sixty-first floor of the mine and the sixty-ninth, different in every game, the rock stops and there's a hall with a floor laid by hand. Two rows of stone women hold lamps. There are three tablets to read, and an altar."),
    ("florist", "Magnus lives over the shop and the flowers live in it. Buckets stand outside in spring, summer and fall, and small firs in winter."),
    ("tent", "A camp bed, a great many drawings, and jars that you shouldn't open. In the first year there's only a bramble patch here."),
    ("hush", "A clearing west of the Whisperwood, at the end of an old road: a broken court, a pool, and stone people with a hand behind one ear. Thorns have grown across the way in, behind Sable's cottage, and nobody gets past them in the first year."),
    ("listening", "One room, with bowls all along the walls and no lock on the door. When its story is told, one of the bowls will take 40 stamina's worth of tiredness off you, once a day, and on Thursdays somebody sits behind the wall."),
    ("fen", "Black water, boards, and nine roofs in a ring. The way down is at the south end of the Whisperwood, behind a hurdle that's tied from the other side. In winter it freezes: you can walk anywhere, cut the ice with a pickaxe, sell the blocks, and fish through the holes."),
    ("bluedoor", "The Sallows' own house, with the blue door. Wil lives in it, and has a brick under one leg of the bed, because the floor keeps still."),
    ("withys", "Joan Withy's house. There are five hooks by the stove, a blue cup on one of them, and a piano that came on a coal barge."),
    ("stilts", "The last house in Reedmere, on legs. Hobb took the front door from the chapel, and there's hair all over the good armchair."),
    ("hill", "Terraces, with a flight of sixty-six steps up the middle, north of your farm. The lane along the foot of it goes east to Hollow Ridge. There's a goat. What to do with the brambles is on [a page of its own](@/vineyard.md)."),
    ("presshouse", "A long room with a screw press and a tub to tread in, where Clem lives. There's a rack for a bottle from every year, and your share of the wine stands beside it."),
];

/// (event, what happens)
pub const SCENES: [(&str, &str); 109] = [
    ("arrival", "One wet evening at the Lost Property Office in Saltreach, a letter turns up in a sack, months late, with your name on it: your great-aunt Odile has left you a farm. Two trains and a slow cart later, Barnaby meets you at the gate, hands over the farm and Odile's letter, and tells you to be in bed by two."),
    ("vesper_wakes", "A very large moth is in your kitchen. Vesper tells you about the Long Lantern and its four lost flames, and teaches you your first spell, Dewfall."),
    ("works_begin", "Barnaby, Bram and Hesper explain why half the town is boarded up, and ask you to help mend it. The first notice goes up."),
    ("built_barn", "Hollis remembers dancing in it, the summer before the flood."),
    ("built_lamps", "The street lamps come on for the first time in years."),
    ("built_fountain", "The fountain runs again."),
    ("built_tearoom", "Wren arrives with nine crates of books."),
    ("built_school", "Percival rings it. Pim can't believe that anybody mended a school on purpose."),
    ("built_netloft", "Bettany, Cass and Finn move back into the Net Loft."),
    ("built_museum", "Juniper shows off a dry ceiling."),
    ("built_harbour", "Ottilie opens the mended chandlery."),
    ("built_gablehouse", "Ambrose and Sunniva Lind come back to Gable House."),
    ("built_bakery", "Toby moves out of the inn, and Nell arrives with the flour."),
    ("built_bandstand", "Caspian tries out the bandstand. The town tries out the grass."),
    ("mine_opens", "Barnaby advises against it. Greta doesn't. The gate is rusted through, and one good hit does it."),
    ("flame_root", "The first memory comes back: two girls laughing at a farmhouse window. You learn Quicken."),
    ("flame_tide", "The town sees the missing night, and Juniper finds a name: Isolde."),
    ("flame_ember", "Barnaby sees himself asking Odile to put the light out. You learn Lampfire."),
    ("flame_frost", "Alder remembers the seventeen, and who went back down."),
    ("isolde", "The Gloam is beaten back, and Isolde is still holding the door. You tell her that it's morning."),
    ("rekindling", "The whole town climbs Lantern Head, one lamp each, and lights the Long Lantern together."),
    ("maren_2", "You hold one end of a boat for Maren."),
    ("maren_6", "Maren lights a lamp for her mother, and you bring a second."),
    ("rowan_2", "You and Rowan sit very still under a tree. The owl answers you."),
    ("rowan_6", "Bram gives Rowan his mother's workbench."),
    ("sable_2", "You keep the wind off Sable's seedlings."),
    ("sable_6", "Sable shows you where the stars bend round a light that isn't there."),
    ("toby_2", "Toby burns something, and you eat it."),
    ("toby_6", "Toby tells Dot about the letter. Dot steamed it open in spring."),
    ("juniper_2", "Juniper wants a second opinion on a very small relic."),
    ("juniper_6", "Juniper finds out who had the memorial's last line chiselled off."),
    ("caspian_2", "You ask Caspian for something he doesn't have ready."),
    ("caspian_6", "Caspian has been holding it since Tuesday. You open it together."),
    ("linnea_2", "Linnea takes a splinter out of you."),
    ("linnea_6", "Linnea falls asleep at her desk, and you stay."),
    ("emeric_2", "You hold the tongs, and Emeric shows you a rose."),
    ("emeric_6", "Emeric says more than three sentences."),
    ("wedding", "On the day you chose, the whole town turns out, and eats at the inn afterwards."),
    ("meteor", "Something lands in your field. It's glimmerite."),
    ("aurora", "The winter sky unrolls in green over the farm, and your mana comes back."),
    ("gloam_night", "The Gloam comes up as far as the windows and looks in."),
    ("isolde_visit", "She sits in her sister's chair and complains about your fences."),
    ("year3", "Vesper gives you what Odile left for this very day: twelve lanternbloom seeds."),
    ("ottilie_4", "There are none. Ottilie likes that you don't round up."),
    ("finn_4", "To join the flock you have to do the noise."),
    ("tamsin_4", "Tamsin finds two people's marks behind the hundred-and-first step."),
    ("the_night", "Thirty years ago, as it really happened: Barnaby at the tower door, and Isolde going down with a lamp."),
    ("letter", "The Coast Council means to strike Wickmere off, unless every household signs a roll now, and again in ten years. Barnaby reads it out at the inn."),
    ("roll_signed", "The roll is full but for one line, and it's yours."),
    ("ships_return", "Captain Wray brings the first trader into harbour since the Night. Nettie knows her."),
    ("the_flood", "The river comes over the quay. Nettie takes a boat out in the dark for the first time since the Night. By morning nobody has been lost."),
    ("the_road", "Mr Plimm of the Coast Council offers a proper road, through Gus's plum trees."),
    ("road_bends", "Mr Plimm is given a tart. The road gets a bend in it."),
    ("barnaby_steps_down", "Barnaby stops being mayor."),
    ("election", "Ottilie counts the votes once. Mina wins, and Nettie wants to know who the ninth was."),
    ("homecoming", "A family that left after the Night comes home, and Percival still has their name on the roll."),
    ("drought", "The wells fail. Alder knows a spring, and the town makes a line."),
    ("rain_comes", "Sunniva sees the cloud first."),
    ("ninety", "One line of a speech, then cake, then fireworks."),
    ("send_off", "Poppy, Pim and Finn sail off to see the world. They're home most Fridays."),
    ("varley_comes", "Conrad Varley explains what he would like to build, and what would have to go. Barnaby asks you to find out what everybody thinks."),
    ("varley_offer", "He'd like to buy your farm, and he stops to look at your lamp. Rufus has something for you at the back of the post office."),
    ("varley_night", "A lamp goes up on the headland, and a boat steers by it."),
    ("varley_vote", "The whole town comes out to the tower, and Barnaby takes off his hat."),
    ("varley_stone", "A stone in the graveyard gets its name."),
    ("vault_light", "Silas lights every lamp in the town but one. He can't say why, so he tells you where to look."),
    ("vault_open", "A will, hidden for thirty years, and what Silas told Margery Quill on the Night."),
    ("vault_family", "Silas tells Mr Varley, Barnaby finds out that he has a cousin, and the last lamp is lit."),
    ("temple_found", "Alder sees where you've been. The old miners used to talk about it."),
    ("temple_bell", "The bell that doesn't ring is hung by the mine gate, and somebody else takes the next turn."),
    ("gideon_comes", "Where there was a bramble patch on Friday there's a tent. Gideon Marrick draws monsters, and would like to see a few bits of them."),
    ("wood_quiet", "The Whisperwood has stopped whispering, and Sable notices that she has never asked what is behind her own back door."),
    ("hush_opens", "You and Sable each tell the thorns something you've never told anybody."),
    ("hush_found", "An old court in the trees, and a door that was made to be easy to open."),
    ("hunter_comes", "A man with yellow eyes reads every card on the board, and can't find the ones about monsters."),
    ("hunter_fire", "Torsten Vey tells you how he works. It's mostly reading."),
    ("hunter_name", "Torsten knows what it's called, and Sable comes to complain about the horse."),
    ("hunter_brew", "A witch, a monster hunter, and one pot. You choose what it makes."),
    ("hunter_down", "What was under the Listener's seat."),
    ("unsaid_end", "What was inside the strzyga: a king's daughter, three hundred years late."),
    ("hunter_sword", "You change your mind about the old silver sword."),
    ("hunter_stays", "Torsten's mare is saddled, but the sheets at the inn are already on."),
    ("hunter_talk1", "Torsten has supper, and there's always a chair free."),
    ("hunter_talk2", "Poppy has asked a monster hunter about monsters."),
    ("hunter_talk3", "Torsten had a house once."),
    ("hunter_talk4", "Torsten has been listening to Sable's book."),
    ("morwen_talk1", "Morwen is worried about the man in the radio."),
    ("morwen_talk2", "Morwen has found the hot water."),
    ("morwen_talk3", "There's something of Morwen's in the museum."),
    ("morwen_talk4", "Morwen has earned some money."),
    ("morwen_talk5", "The lights go out, and it's quiet."),
    ("hunter_hire", "Torsten Vey will go down the mine with you, for a price."),
    ("hunter_goes", "The thaw has come, and somebody has brought a pie."),
    ("hush_hat", "Hesper has something to say to a wall, more than seventy years late."),
    ("fen_bell", "A bell is ringing to the south, over water, and a girl behind a hurdle can't believe that you hear it."),
    ("fen_opens", "You hold up a lamp where it can be seen from a long way off."),
    ("fen_found", "Hobb shows you Reedmere, and tells you about one night on the roofs."),
    ("fen_ice", "Greta walks across the ice in a pair of man's boots."),
    ("fen_lamps", "Hobb takes hold of the bell rope, and then he lets go of it."),
    ("fen_inn", "Liss is inside the box with the party in it."),
    ("sluice_cracks", "A chimney has come down in the thaw, and the water still isn't going anywhere."),
    ("sluice_low", "In the morning the roofs of Reedmere have walls under them."),
    ("reed_begins", "The mud in Reedmere will take a chair, and Barnaby has had answers to his letters."),
    ("built_reed_green", "There's grass in Reedmere, with a string round it."),
    ("built_reed_blue", "Wil Sallow comes home after dark, with an orange."),
    ("built_reed_withy", "Joan Withy is back, and Barnaby has something to tell her."),
    ("built_reed_chapel", "The chapel bell is hung, and somebody has to ring it first."),
    ("built_reed_oake", "Nobody has seen the cook, but there are four plates."),
    ("built_reed_rest", "Every house in Reedmere has a lamp in the window, and Hobb counts."),
];
/// The rest of the scenes, which come late.
pub const LATE: [(&str, &str); 31] = [
    ("page_1", "Bram has found a biscuit tin under your slates."),
    ("page_2", "There's a knot in one of the new boards, and it lifts out."),
    ("page_3", "Why Odile boarded up the window that looks at the tower."),
    ("page_4", "Something rattles in the ashes."),
    ("page_5", "What Odile told the hen, and nobody else."),
    ("page_6", "The last page, from inside the barn door."),
    ("silas_rounds", "Silas looks at your arms, and gives you Mr Penn's pole."),
    ("reed_school", "Liss brings two children who have never been to a school, and there's room on the roll for both."),
    ("hole_begins", "There's a hole in the square. Nobody knows whose it is, and it's very well made."),
    ("hole_ends", "Somebody asks Bram."),
    ("nettie_count", "There are lamps all along the quay, one for each."),
    ("fifth_ship", "Captain Wray is asked to look behind her own wheel."),
    ("wren_percival", "Wren and Percival are married in the museum, with footnotes."),
    ("late_gertrude", "Toby's oven has gone cold, and there are sixty loaves waiting."),
    ("late_first_light", "Elsie Marlow wants to know whether she's on the list."),
    ("late_dull", "There's a prize at the inn for the dullest thing that anybody did this week."),
    ("late_umbrellas", "Mrs Pell is sitting by the fountain on a trunk, with a tag on her top button."),
    ("late_bend", "Mr Plimm is only passing."),
    ("late_case", "Poppy needs to know what goes on on a Wednesday."),
    ("hill_comes", "Somebody at the top of the farm is asking a goat to stop eating the map."),
    ("hill_goat", "The first row is clear, and the goat gets a name. There's still one vine alive, right at the top."),
    ("hill_planted", "Hesper counts the steps, and remembers who used to live here."),
    ("built_press", "Clem comes up the lane with one suitcase."),
    ("hill_cave", "The press house is a yard shorter inside than it ought to be."),
    ("hill_shared", "Everybody brings a chair, and Clem reads out the labels."),
    ("hill_frost", "The buds are out, and it's two degrees."),
    ("hill_picking", "Somebody has to get into the tub."),
    ("hill_vinegar", "The first bottle is opened in front of people."),
    ("hill_good", "So is the second."),
    ("hill_deed", "Mr Tipping from the bank has a form to fill in."),
    ("roll_again", "Ten years on, Barnaby reads the names. Isolde answers to hers."),
];

/// What there is to do at a festival, and what comes of it, by kind.
pub const FESTIVALS: [(&str, &str); 9] = [
    ("hunt", "Find nine straw dolls about the town in a minute. Four or more earn strawberry seeds. Seven or more earn the Sprig Crown, ten seeds and 1000g."),
    ("dance", "Ask somebody to dance. They'll say yes at 3 hearts or more, and it brings you a good deal closer."),
    ("potluck", "Put one dish in the pot. The better it is, the more everybody you've met likes you. Something inedible does the opposite. Rich dishes such as pies, cheese boards and risotto do best."),
    ("stars", "Stars come down all round you for three quarters of a minute. Stand where one lands before it goes out, and it's yours. You go home with one Star Stone whatever happens, and up to four more. Or lie in the grass and watch. Everybody you've met likes you a little better for having been there."),
    ("lights", "Float a lamp for everyone the sea kept. There's nothing to win, and everybody you've met thinks a little better of you."),
    ("fair", "Your nine most valuable things are judged on price, quality and variety. 75 points takes first place (2500g and a Heart Crystal), 50 second (1000g), 30 third (500g)."),
    ("maze", "Follow six wisps through the dark. Five or more earn a moonstone and two lanternbloom seeds."),
    ("derby", "Land as many fish as you can through the ice before the horn. Three or more win the cup, 1500g and an Emberplum."),
    ("gifts", "Give one thing to a secret friend, who is somebody different each year. A loved gift counts for almost four ordinary ones. There's one for you, too."),
];

/// And about everything that lives in the mine.
pub const MONSTERS: [(&str, &str); 21] = [
    ("slime", "Crouches, then jumps at the spot where you're standing. Don't be there."),
    ("bat", "Circles, rises, and dives in a straight line."),
    ("clod", "Looks exactly like a rock until you're close. Then it charges."),
    ("tideslime", "A slime that has been drinking seawater. Jumps twice."),
    ("crab", "Its shell turns most blows until it draws back to charge. Heavy and charged blows go through."),
    ("jelly", "Drifts, and spits. The shots can be swatted out of the air."),
    ("sporeling", "Stands its ground and puffs three spores at a time."),
    ("rootling", "Quicker than a root should be."),
    ("deepclod", "The same trick as its cousin upstairs, and it throws stones all round when it lands."),
    ("ember", "Throws sparks in quick pairs."),
    ("magslime", "Jumps, and splashes when it comes down."),
    ("cinderbat", "A bat that's on fire and seems to like it. Its dive leaves flames on the floor."),
    ("bonelamp", "Somebody's last watch, still walking. Lunges twice, and throws lamplight from a distance."),
    ("shade", "Fades out and comes back beside you. Lampfire and weapons of light hurt it twice as much."),
    ("ghostbat", "Very pale, and dives twice."),
    ("gloam", "On the hundredth floor, once. It can't be ended without the four flames. Watch the light in its chest: rings, fans of light, long charges, and Gloamlings. Below half its health it hurries. Lampfire hurts it twice as much."),
    ("unsaid", "A strzyga: born with two souls and two rows of teeth, and one of the souls never left. She's in the cellar of the Mausoleum, once. Torsten won't take you down below combat level 6, or without a gold sword and silver armour, or something as good. She has three tempers. Each one begins with a burst of feathers and brings more tricks. Most of a blow is lost on her feathers, unless she's getting her breath, reeling or eating. She rakes with her claws, throws quills, and screams in rings that have one gap in them. She flies up, and comes down where her shadow is, so jump. When she's hurt she eats from the bowls to mend: hit her hard, and she's left reeling. Bring food. If you faint, Torsten will be there again the next evening."),
    ("silter", "A heap of silt with other people's spoons in it. It lies flat until you're close. When the water comes up it goes back to being the bottom."),
    ("snapper", "Only its back shows. It leaps out of the water to bite and lies there afterwards, which is the time to hit it. Let the water out from under it, and all it can do is flop."),
    ("rustball", "Nails, hoops and chain. It can't turn once it has started, so step to one side."),
    ("eel", "A very old eel, curled round the chapel bell of Reedmere. She thinks that it's an egg. She has a pool in the last room and rises on whichever side of it you are. When she lunges, get out of the way: she's stretched out on the bricks afterwards, and that's the time to hit her. She spits fans of water, and slaps with her tail as far as the ring of marks. Two paddles on the north wall empty the pool for eight seconds and leave her aground, and take twenty to be ready again. She isn't killed. She has had enough, and goes home."),
];

pub const UNDERSLUICE: &str = "## The Undersluice

The old drains between the mine and [Reedmere](@/places.md#fen). You get in by a brick arch near the landing, once *What the Fen Was Standing On* has got as far as Greta's key. It's the same every time, and it's all open from the first visit.

![The drains, with the water down](../img/sluice_low.png)

Three iron wheels stand against the walls, and each has its number on a plate. The water has three heights, and every wheel moves it between two of them:

| Wheel | Moves the water between |
| --- | --- |
| I | half and high |
| II | high and low |
| III | low and half |

- **Low:** you can walk along the bottom of the channels.
- **Half:** the channels are full. The sloping way out of the first room is open, and the raft by the pump room lies level.
- **High:** the rafts in the upper rooms come up to the edge.

Turn to and fro as you like: there is always a way on, and always a way out. The white staffs on the walls show where the water stands. A lever in the pump room lifts the portcullis by the door, and that's the short way back. There are three chests.

![The Bellkeeper](../img/eel_rise.png)

Once the gate is shut the fen drops a yard overnight, and Reedmere comes up out of it for good.

![Reedmere, the morning after](../img/fen_low.png)

A week or so later the mud will bear a chair, and then Reedmere can be [put back, a house at a time](@/rebuilding.md).

";

pub const FIGHTING: &str = "## Fighting

Every monster shows what it's about to do. It draws back and flashes, or gathers light, and has a mark over its head. Get out of the way, or hit it hard enough to spoil it. After an attack it has to catch its breath, and that's your chance.

- **Press** for a blow. Press again in time and the next one follows on; the last in the row hits harder and leaves the monster reeling.
- **Hold**, and let go when the weapon shines, for a charged blow. Each kind of weapon has its own.
- **Jump as you walk** to leap clear. Nothing can touch you at the start of the leap, and it cuts the end of a swing short.
- A **reeling** monster has stars round its head. It can't hurt you, and it takes a quarter more damage.
- Shots can be knocked out of the air with anything but a staff.

![A charged blow with the Ember Brand](../img/fight_fire.png)

";

pub fn style(s: sim::arms::Style) -> (&'static str, &'static str) {
    use sim::arms::Style::*;
    match s {
        Knife => ("Knives", "Very quick and very short. Charged, you dash straight through whatever is in front of you, and nothing can touch you on the way."),
        Sword => ("Swords", "A wide sweep each way, then a harder one. Charged, you spin and hit everything around you."),
        Heavy => ("Heavy weapons", "Slow, and nothing shrugs them off. Charged, you bring it down on the floor and everything near you reels."),
        Spear => ("Spears", "Long and narrow. Charged, it runs through a whole line of them."),
        Staff => ("Staffs", "Magic, thrown from a distance. It costs no mana. Charged, each does something of its own."),
    }
}

pub const BIOMES: [&str; 5] = [
    "Old workings, mossy timbers and the first ore.",
    "Dripping, blue and half under water.",
    "The Whisperwood's roots have come all the way down.",
    "Hot underfoot, with lava in the low places.",
    "Older than the town. Somebody lit these halls once.",
];
