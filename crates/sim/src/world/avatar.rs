//! How the player looks.
use super::*;

/// Appearance choices from the character creator.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct Avatar {
    pub skin: u8,
    pub hair: u8,
    pub haircol: u8,
    pub eye: u8,
    pub top: u8,
    pub topcol: u8,
    pub bottom: u8,
    pub acc: u8,
}

impl Default for Avatar {
    fn default() -> Self {
        Avatar { skin: 1, hair: 3, haircol: 2, eye: 0, top: 0, topcol: 1, bottom: 0, acc: 0 }
    }
}

pub const HAIRS: [&str; 12] =
    ["short", "bob", "long", "ponytail", "bun", "curly", "spiky", "swept", "braid", "wavy", "pigtails", "afro"];
pub const TOPS: [&str; 6] = ["overalls", "vest", "dress", "coat", "sweater", "shirt"];
pub const ACCS: [&str; 8] = ["none", "glasses", "freckles", "earrings", "flower", "headband", "hat_straw", "beard"];
pub const SKINS: [u32; 7] = [0xf8dcc4, 0xf0c49c, 0xd8a074, 0xb87c50, 0x8c5836, 0x64402a, 0xf0d0e0];
pub const HAIRCOLS: [u32; 12] =
    [0x2a2430, 0x4e3224, 0x8a4e2a, 0xb8482a, 0xe08838, 0xf0c860, 0xf0ece8, 0x8a92a8, 0xd86a90, 0x7a58c0, 0x4a80c8, 0x4a9a78];
pub const EYECOLS: [u32; 6] = [0x5a3a24, 0x3f8a5a, 0x3a70b8, 0x8a8a98, 0xb87a28, 0x8a50b0];
pub const CLOTHCOLS: [u32; 10] =
    [0x3e64a8, 0xc84a3c, 0x4a8a4a, 0xe0a030, 0x7a4a9a, 0x3a8a90, 0xd0688a, 0x4a4a58, 0xe8e0d0, 0x8a5a38];
pub const BOTTOMCOLS: [u32; 6] = [0x4a4a68, 0x6a4a34, 0x3a5a48, 0x2a2a34, 0x8a7a5a, 0x7a3a3a];
impl Avatar {
    pub fn look(&self) -> Look {
        let p = |a: &[u32], i: u8| a[i as usize % a.len()];
        let acc = ACCS[self.acc as usize % ACCS.len()];
        Look {
            skin: p(&SKINS, self.skin),
            hair: HAIRS[self.hair as usize % HAIRS.len()].into(),
            haircol: p(&HAIRCOLS, self.haircol),
            eye: p(&EYECOLS, self.eye),
            top: TOPS[self.top as usize % TOPS.len()].into(),
            topcol: p(&CLOTHCOLS, self.topcol),
            under: 0xf4ecdc,
            bottom: p(&BOTTOMCOLS, self.bottom),
            acc: if acc == "none" { vec![] } else { vec![acc.into()] },
            build: "adult".into(),
        }
    }
}
