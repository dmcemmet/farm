//! What the game's data can't say for itself: who people are, what places are like, what happens in a scene.
//! Everything here is looked up by id, and `docs` stops if an entry is missing.

pub fn find(v: &[(&'static str, &'static str)], id: &str) -> &'static str {
    v.iter().find(|k| k.0 == id).unwrap_or_else(|| panic!("wiki: nothing written about {id}")).1
}

pub const PEOPLE: [(&str, &str); 41] = [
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
];

pub const PLACES: [(&str, &str); 38] = [
    ("farm", "Yours, and Odile's before you. Eighty tiles by fifty-six, with the house and yard along the north side, a wide clear field in the middle, a pond, and ruins of a coop and a barn. Vesper's shrine is here too. The road to the town leaves from the east side and the path to the Whisperwood from the south."),
    ("farmhouse", "A kitchen, a bedroom and a hole in the roof. It has four repairs of its own, and Bram can make it bigger twice."),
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
    ("museum", "Glass cases, most of them waiting for something. [What Juniper would like](@/museum.md)."),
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
];

/// (event, what to call it, what happens)
pub const SCENES: [(&str, &str, &str); 75] = [
    ("arrival", "Arrival", "One wet evening at the Lost Property Office in Saltreach, a letter turns up in a sack, months late, with your name on it: your great-aunt Odile has left you a farm. Two trains and a slow cart later, Barnaby meets you at the gate, hands over the farm and Odile's letter, and tells you to be in bed by two."),
    ("vesper_wakes", "Vesper Wakes", "A very large moth is in your kitchen. Vesper tells you about the Long Lantern and its four lost flames, and teaches you your first spell, Dewfall."),
    ("works_begin", "The Argument in the Square", "Barnaby, Bram and Hesper explain why half the town is boarded up, and ask you to help mend it. The first notice goes up."),
    ("built_barn", "The Barn Stands", "Hollis remembers dancing in it, the summer before the flood."),
    ("built_lamps", "Lamps Lit", "The street lamps come on for the first time in years."),
    ("built_fountain", "Water in the Square", "The fountain runs again."),
    ("built_tearoom", "Wren Comes Home", "Wren arrives with nine crates of books."),
    ("built_school", "The School Bell", "Percival rings it. Pim can't believe that anybody mended a school on purpose."),
    ("built_netloft", "The Rudds Come Home", "Bettany, Cass and Finn move back into the Net Loft."),
    ("built_museum", "No More Buckets", "Juniper shows off a dry ceiling."),
    ("built_harbour", "Open for Ships", "Ottilie opens the mended chandlery."),
    ("built_gablehouse", "The Shutters Open", "Ambrose and Sunniva Lind come back to Gable House."),
    ("built_bakery", "First Loaves", "Toby moves out of the inn, and Nell arrives with the flour."),
    ("built_bandstand", "First Music", "Caspian tries out the bandstand. The town tries out the grass."),
    ("mine_opens", "The Mine Gate", "Barnaby advises against it. Greta doesn't. The gate is rusted through, and one good hit does it."),
    ("flame_root", "The Rooted Flame", "The first memory comes back: two girls laughing at a farmhouse window. You learn Quicken."),
    ("flame_tide", "The Tidal Flame", "The town sees the missing night, and Juniper finds a name: Isolde."),
    ("flame_ember", "The Ember Flame", "Barnaby sees himself asking Odile to put the light out. You learn Lampfire."),
    ("flame_frost", "The Frost Flame", "Alder remembers the seventeen, and who went back down."),
    ("isolde", "The Hundredth Floor", "The Gloam is beaten back, and Isolde is still holding the door. You tell her that it's morning."),
    ("rekindling", "Rekindling", "The whole town climbs Lantern Head, one lamp each, and lights the Long Lantern together."),
    ("maren_2", "The Lean", "You hold one end of a boat for Maren."),
    ("maren_6", "Two Lamps", "Maren lights a lamp for her mother, and you bring a second."),
    ("rowan_2", "The Owl", "You and Rowan sit very still under a tree. The owl answers you."),
    ("rowan_6", "Ilse's Bench", "Bram gives Rowan his mother's workbench."),
    ("sable_2", "Better Than a Fence", "You keep the wind off Sable's seedlings."),
    ("sable_6", "The Gap in the Sky", "Sable shows you where the stars bend round a light that isn't there."),
    ("toby_2", "Char Loaf", "Toby burns something, and you eat it."),
    ("toby_6", "The City Letter", "Toby tells Dot about the letter. Dot steamed it open in spring."),
    ("juniper_2", "Goblet or Egg Cup", "Juniper wants a second opinion on a very small relic."),
    ("juniper_6", "The Bottom Line", "Juniper finds out who had the memorial's last line chiselled off."),
    ("caspian_2", "Requests", "You ask Caspian for something he doesn't have ready."),
    ("caspian_6", "A Letter from His Sister", "Caspian has been holding it since Tuesday. You open it together."),
    ("linnea_2", "Most of a Fence", "Linnea takes a splinter out of you."),
    ("linnea_6", "Somebody Makes the Doctor Tea", "Linnea falls asleep at her desk, and you stay."),
    ("emeric_2", "Fancy Hinge", "You hold the tongs, and Emeric shows you a rose."),
    ("emeric_6", "The Hot Springs", "Emeric says more than three sentences."),
    ("wedding", "The Wedding", "Three days after the pendant, the whole town turns out."),
    ("meteor", "Falling Star", "Something lands in your field. It's glimmerite."),
    ("aurora", "Northern Lights", "The winter sky unrolls in green over the farm, and your mana comes back."),
    ("gloam_night", "The Dark at the End of the Lane", "The Gloam comes up as far as the windows and looks in."),
    ("isolde_visit", "Isolde Visits", "She sits in her sister's chair and complains about your fences."),
    ("year3", "Something in the Attic", "Vesper gives you what Odile left for this very day: twelve lanternbloom seeds."),
    ("ottilie_4", "Counting Ships", "There are none. Ottilie likes that you don't round up."),
    ("finn_4", "The Noise", "To join the flock you have to do the noise."),
    ("tamsin_4", "The Tally", "Tamsin finds two people's marks behind the hundred-and-first step."),
    ("the_night", "The Night", "Thirty years ago, as it really happened: Barnaby at the tower door, and Isolde going down with a lamp."),
    ("letter", "Barnaby's Letter", "The Coast Council means to strike Wickmere off, unless every household signs a roll now, and again in ten years. Barnaby reads it out at the inn."),
    ("roll_signed", "Forty-One Names", "The roll is full but for one line, and it's yours."),
    ("ships_return", "A Ship", "Captain Wray brings the first trader into harbour since the Night. Nettie knows her."),
    ("the_flood", "The Flood", "The river comes over the quay. Nettie takes a boat out in the dark for the first time since the Night. By morning nobody has been lost."),
    ("the_road", "The Straight Road", "Mr Plimm of the Coast Council offers a proper road, through Gus's plum trees."),
    ("road_bends", "Eleven Minutes", "Mr Plimm is given a tart. The road gets a bend in it."),
    ("barnaby_steps_down", "The Short Speech", "Barnaby stops being mayor."),
    ("election", "The Count", "Ottilie counts the votes once. Mina wins, and Nettie wants to know who the ninth was."),
    ("homecoming", "The Marlows", "A family that left after the Night comes home, and Percival still has their name on the roll."),
    ("drought", "Half a Bucket", "The wells fail. Alder knows a spring, and the town makes a line."),
    ("rain_comes", "Ordinary Grey", "Sunniva sees the cloud first."),
    ("ninety", "Hesper Is Ninety", "One line of a speech, then cake, then fireworks."),
    ("send_off", "All Aboard", "Poppy, Pim and Finn sail off to see the world. They're home most Fridays."),
    ("varley_comes", "A Gentleman with Drawings", "Conrad Varley explains what he would like to build, and what would have to go. Barnaby asks you to find out what everybody thinks."),
    ("varley_offer", "Thirty Thousand", "He'd like to buy your farm, and he stops to look at your lamp. Rufus has something for you at the back of the post office."),
    ("varley_night", "The Wrong Light", "A lamp goes up on the headland, and a boat steers by it."),
    ("varley_vote", "All Those in Favour", "The whole town comes out to the tower, and Barnaby takes off his hat."),
    ("varley_stone", "By the Light", "A stone in the graveyard gets its name."),
    ("vault_light", "The Lamp by the Gate", "Silas lights every lamp in the town but one. He can't say why, so he tells you where to look."),
    ("vault_open", "There Is Still Room", "A will, hidden for thirty years, and what Silas told Margery Quill on the Night."),
    ("vault_family", "A Good One", "Silas tells Mr Varley, Barnaby finds out that he has a cousin, and the last lamp is lit."),
    ("temple_found", "Lime on Your Boots", "Alder sees where you've been. The old miners used to talk about it."),
    ("temple_bell", "That's Enough, Alder", "The bell that doesn't ring is hung by the mine gate, and somebody else takes the next turn."),
    ("gideon_comes", "A Night or Two", "Where there was a bramble patch on Friday there's a tent. Gideon Marrick draws monsters, and would like to see a few bits of them."),
    ("wood_quiet", "In the Middle of a Word", "The Whisperwood has stopped whispering, and Sable notices that she has never asked what is behind her own back door."),
    ("hush_opens", "All It Wanted Was Manners", "You and Sable each tell the thorns something you've never told anybody."),
    ("hush_found", "No Handle", "An old court in the trees, and a door that was made to be easy to open."),
    ("hush_hat", "I Hope She Is Tall", "Hesper has something to say to a wall, more than seventy years late."),
];
/// The rest of the scenes, which come late.
pub const LATE: [(&str, &str, &str); 2] = [
    ("wren_percival", "One and One", "Wren and Percival are married in the museum, with footnotes."),
    ("roll_again", "The Roll, Again", "Ten years on, Barnaby reads the names. Isolde answers to hers."),
];

/// What there is to do at a festival, and what comes of it, by kind.
pub const FESTIVALS: [(&str, &str); 8] = [
    ("hunt", "Find nine straw dolls about the town in a minute. Four or more earn strawberry seeds. Seven or more earn the Sprig Crown, ten seeds and 1000g."),
    ("dance", "Ask somebody to dance. They'll say yes at 3 hearts or more, and it brings you a good deal closer."),
    ("potluck", "Put one dish in the pot. The better it is, the more everybody you've met likes you. Something inedible does the opposite. Rich dishes such as pies, cheese boards and risotto do best."),
    ("lights", "Float a lamp for everyone the sea kept. There's nothing to win, and everybody you've met thinks a little better of you."),
    ("fair", "Your nine most valuable things are judged on price, quality and variety. 75 points takes first place (2500g and a Heart Crystal), 50 second (1000g), 30 third (500g)."),
    ("maze", "Follow six wisps through the dark. Five or more earn a moonstone and two lanternbloom seeds."),
    ("derby", "Land as many fish as you can through the ice before the horn. Three or more win the cup, 1500g and an Emberplum."),
    ("gifts", "Give one thing to a secret friend, who is somebody different each year. A loved gift counts for almost four ordinary ones. There's one for you, too."),
];

pub const MONSTERS: [(&str, &str); 16] = [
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
];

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
