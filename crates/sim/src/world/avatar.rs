//! How the player looks. Everything that can be chosen is a row in `CHOICES`: the creator, the wardrobe,
//! "Surprise me" and the tests all read that one table.
use super::*;

/// Appearance choices from the character creator. Each is a place in the list its `Choice` names.
/// Lists may grow at the end; saves hold the numbers.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
#[serde(default)]
pub struct Avatar {
    /// `WOMAN`, `MAN`, `NEITHER`, or `UNSAID` in games begun before anybody asked.
    pub gender: u8,
    pub age: u8,
    pub build: u8,
    pub skin: u8,
    pub manner: u8,
    pub hair: u8,
    pub haircol: u8,
    pub eyes: u8,
    pub eye: u8,
    pub lens: u8,
    pub beard: u8,
    pub shape: u8,
    pub mark: u8,
    pub top: u8,
    pub topcol: u8,
    pub under: u8,
    pub legs: u8,
    pub bottom: u8,
    pub shoes: u8,
    pub hat: u8,
    pub extra: u8,
    /// The one extra that older saves had room for. `settle` hands it on.
    #[serde(skip_serializing)]
    acc: u8,
}

/// What `Avatar::gender` can be. Polish needs to know.
pub const WOMAN: u8 = 0;
pub const MAN: u8 = 1;
pub const NEITHER: u8 = 2;
pub const UNSAID: u8 = 3;

/// What an older save, which knows only some of this, looks like for the rest.
impl Default for Avatar {
    fn default() -> Self {
        Avatar {
            gender: UNSAID,
            age: 1,
            build: 0,
            skin: 1,
            manner: 0,
            hair: 3,
            haircol: 2,
            eyes: 0,
            eye: 0,
            lens: 0,
            beard: 0,
            shape: 0,
            mark: 0,
            top: 0,
            topcol: 1,
            under: 0,
            legs: 0,
            bottom: 0,
            shoes: 0,
            hat: 0,
            extra: 0,
            acc: 0,
        }
    }
}

/// What a name on the screen stands for on the drawing.
type Names = &'static [(&'static str, &'static str)];
const GENDERS: Names = &[("woman", "fem"), ("man", "masc"), ("neither", "")];
const AGES: Names = &[("twenties", ""), ("thirties", ""), ("forties", ""), ("fifties", ""), ("sixties", ""), ("seventies", "")];
const BUILDS: Names =
    &[("average", "adult"), ("slim", "lanky"), ("small", "petite"), ("tall", "tall"), ("broad", "broad"), ("plump", "stout")];
const MANNERS: Names = &[
    ("easy", ""),
    ("warm", "soft"),
    ("cheerful", "grin"),
    ("wry", "smirk"),
    ("shy", "shy"),
    ("stern", "stern"),
    ("dreamy", "wistful"),
    ("sunny", "sunny"),
    ("bold", "bold"),
    ("worried", "worried"),
];
const HAIRS: Names = &[
    ("short", "short"),
    ("bob", "bob"),
    ("long", "long"),
    ("ponytail", "ponytail"),
    ("bun", "bun"),
    ("curly", "curly"),
    ("spiky", "spiky"),
    ("swept back", "swept"),
    ("braid", "braid"),
    ("wavy", "wavy"),
    ("pigtails", "pigtails"),
    ("afro", "afro"),
    ("cropped", "crew"),
    ("side-shaved", "sidecut"),
    ("untamed", "wild"),
    ("very long", "flow"),
    ("locs", "locs"),
    ("pinned up", "updo"),
    ("loose bun", "messybun"),
    ("crown braid", "crownbraid"),
    ("thinning", "balding"),
    ("bald", "bald"),
    ("buzz cut", "buzz"),
    ("side parting", "parted"),
    ("quiff", "quiff"),
    ("undercut", "undercut"),
    ("flat top", "flattop"),
    ("curtains", "curtains"),
    ("shaggy", "shaggy"),
    ("top knot", "topknot"),
    ("slicked back", "slick"),
    ("curls on top", "curltop"),
    ("mohawk", "mohawk"),
];
/// Cuts most often asked for by men, from short to swept back, and everything from the buzz cut on.
const BARBER: [u8; 5] = [0, 5, 6, 7, 12];
const EYES: Names = &[("plain", ""), ("round", "roundeyes"), ("sleepy", "sleepy"), ("keen", "keen")];
const LENSES: Names = &[("none", ""), ("glasses", "glasses"), ("monocle", "monocle"), ("eyepatch", "eyepatch")];
const BEARDS: Names =
    &[("none", ""), ("stubble", "stubble"), ("moustache", "mustache"), ("beard", "beard"), ("long beard", "longbeard")];
const SHAPES: Names =
    &[("oval", ""), ("round", "roundface"), ("square", "square"), ("heart-shaped", "heart"), ("long", "longface")];
const MARKS: Names = &[
    ("none", ""),
    ("freckles", "freckles"),
    ("rosy cheeks", "rosy"),
    ("mole", "mole"),
    ("scar", "scar"),
    ("plaster", "bandaid"),
    ("heavy brows", "thickbrow"),
    ("big nose", "bignose"),
];
/// The second word, if there is one, is a tag of its own.
const TOPS: Names = &[
    ("overalls", "overalls"),
    ("vest", "vest"),
    ("dress", "dress"),
    ("coat", "coat"),
    ("sweater", "sweater"),
    ("shirt", "shirt"),
    ("apron", "apron"),
    ("robe", "robe"),
    ("checked shirt", "shirt plaid"),
    ("shirt and braces", "shirt suspenders"),
    ("patterned dress", "dress pattern"),
];
const LEGS: Names = &[("trousers", ""), ("shorts", "shorts"), ("skirt", "skirt")];
const SHOES: Names = &[("shoes", ""), ("tall boots", "tallboots")];
const HATS: Names = &[
    ("none", ""),
    ("straw hat", "hat_straw"),
    ("flat cap", "hat_flat"),
    ("headscarf", "kerchief"),
    ("headband", "headband"),
    ("turban", "turban"),
    ("goggles", "goggles"),
    ("captain's cap", "hat_captain"),
];
const EXTRAS: Names = &[
    ("none", ""),
    ("earrings", "earrings"),
    ("flower", "flower"),
    ("feather", "feather"),
    ("scarf", "scarf"),
    ("neckerchief", "neckerchief"),
    ("beads", "beads"),
    ("pearls", "pearls"),
    ("bow tie", "bowtie"),
    ("satchel", "satchel"),
    ("tool belt", "toolbelt"),
];
const SKINS: &[u32] = &[0xf8dcc4, 0xf0c49c, 0xd8a074, 0xb87c50, 0x8c5836, 0x64402a, 0xf0d0e0, 0xe4b48c, 0xa46a44, 0x4c3022];
const HAIRCOLS: &[u32] =
    &[0x2a2430, 0x4e3224, 0x8a4e2a, 0xb8482a, 0xe08838, 0xf0c860, 0xf0ece8, 0x8a92a8, 0xd86a90, 0x7a58c0, 0x4a80c8, 0x4a9a78];
/// Colours from here on come out of a bottle, and don't go grey.
const DYED: u8 = 6;
const EYECOLS: &[u32] = &[0x5a3a24, 0x3f8a5a, 0x3a70b8, 0x8a8a98, 0xb87a28, 0x8a50b0];
const CLOTHCOLS: &[u32] = &[
    0x3e64a8, 0xc84a3c, 0x4a8a4a, 0xe0a030, 0x7a4a9a, 0x3a8a90, 0xd0688a, 0x4a4a58, 0xe8e0d0, 0x8a5a38, 0x8c2f3a, 0x8a9a4a,
    0x7fa8b8,
];
const UNDERCOLS: &[u32] =
    &[0xf4ecdc, 0xe8c878, 0xd88a70, 0xb8584c, 0x9ab878, 0x5a8a68, 0x8cb8c8, 0x54789a, 0xd8a0b0, 0xa89880, 0x6a5448, 0x3c3c48];
const BOTTOMCOLS: &[u32] =
    &[0x4a4a68, 0x6a4a34, 0x3a5a48, 0x2a2a34, 0x8a7a5a, 0x7a3a3a, 0x4a6a8a, 0xb8a888, 0x6a6a70, 0xa86a3c, 0x7a6a8a, 0xd8ccb4];

/// What a choice is made from.
pub enum Range {
    Names(Names),
    Colours(&'static [u32]),
}
impl Range {
    pub fn len(&self) -> u8 {
        match self {
            Range::Names(n) => n.len() as u8,
            Range::Colours(c) => c.len() as u8,
        }
    }
    pub fn is_empty(&self) -> bool {
        false
    }
}
/// One thing to choose: what it's called, which page it is on, what there is, and where the answer goes.
pub struct Choice {
    pub name: &'static str,
    pub page: usize,
    pub range: Range,
    pub at: fn(&mut Avatar) -> &mut u8,
}
/// The pages of the creator.
pub const PAGES: [&str; 3] = ["You", "Head", "Clothes"];
use Range::*;
/// Everything the mirror lets you change, page by page.
pub const CHOICES: [Choice; 21] = [
    Choice { name: "Gender", page: 0, range: Names(GENDERS), at: |a| &mut a.gender },
    Choice { name: "Age", page: 0, range: Names(AGES), at: |a| &mut a.age },
    Choice { name: "Build", page: 0, range: Names(BUILDS), at: |a| &mut a.build },
    Choice { name: "Skin", page: 0, range: Colours(SKINS), at: |a| &mut a.skin },
    Choice { name: "Face shape", page: 1, range: Names(SHAPES), at: |a| &mut a.shape },
    Choice { name: "Expression", page: 1, range: Names(MANNERS), at: |a| &mut a.manner },
    Choice { name: "Hair", page: 1, range: Names(HAIRS), at: |a| &mut a.hair },
    Choice { name: "Hair colour", page: 1, range: Colours(HAIRCOLS), at: |a| &mut a.haircol },
    Choice { name: "Eyes", page: 1, range: Names(EYES), at: |a| &mut a.eyes },
    Choice { name: "Eye colour", page: 1, range: Colours(EYECOLS), at: |a| &mut a.eye },
    Choice { name: "Eyewear", page: 1, range: Names(LENSES), at: |a| &mut a.lens },
    Choice { name: "Beard", page: 1, range: Names(BEARDS), at: |a| &mut a.beard },
    Choice { name: "Marks", page: 1, range: Names(MARKS), at: |a| &mut a.mark },
    Choice { name: "Outfit", page: 2, range: Names(TOPS), at: |a| &mut a.top },
    Choice { name: "Outfit colour", page: 2, range: Colours(CLOTHCOLS), at: |a| &mut a.topcol },
    Choice { name: "Under it", page: 2, range: Colours(UNDERCOLS), at: |a| &mut a.under },
    Choice { name: "Legs", page: 2, range: Names(LEGS), at: |a| &mut a.legs },
    Choice { name: "Legs colour", page: 2, range: Colours(BOTTOMCOLS), at: |a| &mut a.bottom },
    Choice { name: "Footwear", page: 2, range: Names(SHOES), at: |a| &mut a.shoes },
    Choice { name: "Hat", page: 2, range: Names(HATS), at: |a| &mut a.hat },
    Choice { name: "Extra", page: 2, range: Names(EXTRAS), at: |a| &mut a.extra },
];

fn blend(a: u32, b: u32, t: f32) -> u32 {
    [16, 8, 0].iter().fold(0, |o, s| {
        let (x, y) = ((a >> s & 255) as f32, (b >> s & 255) as f32);
        o << 8 | (x + (y - x) * t).round() as u32
    })
}

impl Avatar {
    /// Somebody new, before anything has been changed.
    pub fn fresh() -> Avatar {
        Avatar::preset(WOMAN)
    }
    /// A farmer ready to go: where the creator starts from when you say which you are.
    pub fn preset(gender: u8) -> Avatar {
        let robin = Avatar { gender, age: 0, ..Default::default() };
        if gender == MAN {
            // shirt and braces, sleeves up, and hair combed for the occasion
            Avatar { manner: 1, hair: 23, haircol: 1, eye: 2, shape: 2, top: 9, topcol: 2, bottom: 1, shoes: 1, ..robin }
        } else {
            robin
        }
    }
    /// Which words Polish uses for you, where you have said.
    pub fn she(&self) -> Option<bool> {
        match self.gender {
            WOMAN => Some(true),
            MAN => Some(false),
            _ => None,
        }
    }
    /// Hand the old single extra on to the list it now belongs to.
    pub fn settle(&mut self) {
        match std::mem::take(&mut self.acc) {
            1 => self.lens = 1,
            2 => self.mark = 1,
            3 => self.extra = 1,
            4 => self.extra = 2,
            5 => self.hat = 4,
            6 => self.hat = 1,
            7 => self.beard = 3,
            _ => {}
        }
    }
    /// Somebody at random. `pick(n)` gives a number below `n`. Oddities are rarer than their share of the lists.
    pub fn chance(mut pick: impl FnMut(usize) -> usize) -> Avatar {
        let mut a = Avatar::fresh();
        for c in &CHOICES {
            *(c.at)(&mut a) = pick(c.range.len() as usize) as u8
        }
        for (f, odds) in [
            (&mut a.lens, 3),
            (&mut a.mark, 2),
            (&mut a.hat, 3),
            (&mut a.extra, 2),
            (&mut a.beard, if a.gender == MAN { 2 } else { 12 }),
        ] {
            if pick(odds) > 0 {
                *f = 0
            }
        }
        if a.lens > 1 && pick(4) > 0 {
            a.lens = 1
        }
        if a.gender == MAN && pick(4) > 0 {
            let k = pick(BARBER.len() + HAIRS.len() - 22);
            a.hair = BARBER.get(k).copied().unwrap_or((k + 22 - BARBER.len()) as u8)
        }
        if a.age < 3 && matches!(a.hair, 20 | 21) {
            a.hair = pick(12) as u8
        }
        if a.haircol >= DYED && pick(3) > 0 {
            a.haircol = pick(DYED as usize) as u8
        }
        if a.gender == MAN && a.legs == 2 {
            a.legs = 0
        }
        if a.gender == MAN && matches!(a.top, 2 | 10) {
            a.top = 5
        }
        a
    }
    /// The same person as a `Look`, which is what gets drawn.
    pub fn look(&self) -> Look {
        let c = |a: &[u32], i: u8| a[i as usize % a.len()];
        let n = |a: Names, i: u8| a[i as usize % a.len()].1;
        let mut acc: Vec<String> = vec!["you".into()];
        let mut add = |s: &str| acc.extend(s.split_whitespace().map(|s| s.to_string()));
        if self.gender != UNSAID {
            add(n(GENDERS, self.gender))
        }
        let (top, more) = n(TOPS, self.top).split_once(' ').unwrap_or((n(TOPS, self.top), ""));
        for s in [
            more,
            n(MANNERS, self.manner),
            n(EYES, self.eyes),
            n(LENSES, self.lens),
            n(BEARDS, self.beard),
            n(SHAPES, self.shape),
            n(MARKS, self.mark),
            n(LEGS, self.legs),
            n(SHOES, self.shoes),
            n(HATS, self.hat),
            n(EXTRAS, self.extra),
            // what the years leave behind
            ["fresh", "", "lines temples", "lines temples", "wrinkles", "wrinkles stoop"][self.age.min(5) as usize],
        ] {
            add(s)
        }
        let grey = if self.haircol < DYED { [0.0, 0.0, 0.0, 0.4, 0.72, 0.94][self.age.min(5) as usize] } else { 0.0 };
        Look {
            skin: c(SKINS, self.skin),
            hair: n(HAIRS, self.hair).into(),
            haircol: blend(c(HAIRCOLS, self.haircol), 0xd4d0cc, grey),
            eye: c(EYECOLS, self.eye),
            top: top.into(),
            topcol: c(CLOTHCOLS, self.topcol),
            under: c(UNDERCOLS, self.under),
            bottom: c(BOTTOMCOLS, self.bottom),
            acc,
            build: match (n(BUILDS, self.build), self.gender) {
                ("adult", WOMAN) => "woman",
                ("adult", MAN) => "man",
                (b, _) => b,
            }
            .into(),
            warm: None,
        }
    }
}
