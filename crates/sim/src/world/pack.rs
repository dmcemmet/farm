//! Stacks of things, and carrying them.
use super::*;

/// Slots in the bag.
pub const INV_SIZE: usize = 36;

/// The first so many of them are at hand.
pub const HOTBAR: usize = 12;

/// Some of one thing, all of the same quality.
#[derive(Clone, PartialEq, Debug, Serialize, Deserialize)]
pub struct Stack {
    pub id: ItemId,
    pub n: u32,
    /// 0 normal, 1 silver, 2 gold, 3 lucent
    #[serde(default)]
    pub q: u8,
    /// For preserves: what it was made from.
    #[serde(default)]
    pub of: Option<ItemId>,
}

impl Stack {
    pub fn new(id: ItemId, n: u32) -> Self {
        Stack { id, n, q: 0, of: None }
    }
    pub fn name(&self) -> String {
        match self.of {
            Some(o) => format!("{} {}", o.def().name, self.id.def().name),
            None => self.id.def().name.clone(),
        }
    }
    /// What one of them sells for, by its quality and by what it was made from.
    pub fn price(&self) -> i32 {
        let mut p = self.id.def().price;
        if let Some(o) = self.of {
            let b = o.def().price;
            p = match self.id.key() {
                "jam" => b * 2 + 50,
                "wine" => b * 3,
                "juice" => b * 9 / 4,
                "honey" => 110 + b * 2,
                _ => p,
            };
        }
        p * [4, 5, 6, 8][self.q.min(3) as usize] / 4
    }
    pub fn energy(&self) -> i32 {
        self.id.def().energy * [10, 14, 18, 26][self.q.min(3) as usize] / 10
    }
    pub fn max(&self) -> u32 {
        if self.id.def().cat == Cat::Tool {
            1
        } else {
            999
        }
    }
    pub fn same(&self, o: &Stack) -> bool {
        self.id == o.id && self.q == o.q && self.of == o.of
    }
    pub fn giftable(&self) -> bool {
        !matches!(self.id.def().cat, Cat::Tool | Cat::Quest | Cat::Machine | Cat::Seed | Cat::Sapling)
    }
}

/// Puts a stack into a bag or a chest: first onto others like it, and then into empty slots. What won't fit is left in
/// `s`.
pub fn add_to(inv: &mut [Option<Stack>], s: &mut Stack) {
    for slot in inv.iter_mut().flatten() {
        if slot.same(s) {
            let k = (slot.max() - slot.n.min(slot.max())).min(s.n);
            slot.n += k;
            s.n -= k;
        }
    }
    for slot in inv.iter_mut() {
        if s.n > 0 && slot.is_none() {
            let k = s.n.min(s.max());
            *slot = Some(Stack { n: k, ..s.clone() });
            s.n -= k;
        }
    }
}
