//! What each button of a controller does. There are a few layouts to choose from; the shell reports plain buttons and
//! sticks, and [`Hands`] turns them into what the player means.
use crate::input::{Act, Device, Input};

/// A button, by where it is rather than what is printed on it.
#[derive(Copy, Clone, PartialEq, Eq, Debug)]
pub enum Btn {
    South,
    East,
    West,
    North,
    /// Left and right bumper, then the triggers below them.
    LB,
    RB,
    LT,
    RT,
    Start,
    Select,
    /// Pressing a stick in.
    L3,
    R3,
    Up,
    Down,
    Left,
    Right,
}
impl Btn {
    /// Every one of them, those that make the best prompts first.
    pub const ALL: [Btn; 16] = [
        Btn::South,
        Btn::East,
        Btn::West,
        Btn::North,
        Btn::LB,
        Btn::RB,
        Btn::LT,
        Btn::RT,
        Btn::Start,
        Btn::Select,
        Btn::L3,
        Btn::R3,
        Btn::Up,
        Btn::Down,
        Btn::Left,
        Btn::Right,
    ];
}

/// A way of laying out a controller.
#[derive(Copy, Clone, PartialEq, Eq, Debug, Default)]
pub enum Layout {
    #[default]
    Standard,
    /// As in Stardew Valley on a Switch: triggers turn the hotbar, and the right stick moves a pointer.
    Valley,
    /// Tools and talking on the triggers, so the thumbs can stay on the sticks.
    Triggers,
    /// The standard one in a mirror: walk with the right stick, work with the D-pad.
    LeftHanded,
}
impl Layout {
    pub const ALL: [Layout; 4] = [Layout::Standard, Layout::Valley, Layout::Triggers, Layout::LeftHanded];
    /// By its number in the settings.
    pub fn of(n: u8) -> Layout {
        Layout::ALL[n as usize % Layout::ALL.len()]
    }
    pub fn name(self) -> &'static str {
        match self {
            Layout::Standard => "Standard",
            Layout::Valley => "Valley",
            Layout::Triggers => "Triggers",
            Layout::LeftHanded => "Left-handed",
        }
    }
    /// What a button does. It can mean several things, because a menu and the farm ask for different ones.
    /// Nintendo puts A where the others have B, and A still has to mean yes.
    pub fn acts(self, b: Btn, d: Device) -> &'static [Act] {
        use Act::*;
        let b = match b {
            Btn::South if d == Device::Nintendo && self != Layout::LeftHanded => Btn::East,
            Btn::East if d == Device::Nintendo && self != Layout::LeftHanded => Btn::South,
            b => b,
        };
        match (self, b) {
            (Layout::Valley, Btn::East) => &[Back, Menu],
            (Layout::Valley, Btn::North) => &[Craft, Back],
            (Layout::Valley, Btn::LB) => &[Spell],
            (Layout::Valley, Btn::RB) => &[Jump],
            (Layout::Valley, Btn::LT) => &[HotPrev, TabPrev],
            (Layout::Valley, Btn::RT) => &[HotNext, TabNext],
            (Layout::Valley, Btn::Start) => &[Menu, Back],
            (Layout::Valley, Btn::Select) => &[Journal],
            (Layout::Valley, Btn::R3) => &[Map],

            (Layout::Triggers, Btn::West) => &[Spell, Alt, Sort],
            (Layout::Triggers, Btn::LT) => &[Interact],

            (Layout::LeftHanded, Btn::South) => &[Down],
            (Layout::LeftHanded, Btn::East) => &[Right],
            (Layout::LeftHanded, Btn::West) => &[Left],
            (Layout::LeftHanded, Btn::North) => &[Up],
            (Layout::LeftHanded, Btn::Down) => &[Interact],
            (Layout::LeftHanded, Btn::Right) => &[Use, Alt, Sort],
            (Layout::LeftHanded, Btn::Left) => &[Jump, Back],
            (Layout::LeftHanded, Btn::Up) => &[Menu],
            (Layout::LeftHanded, Btn::LT) => &[Use],
            (Layout::LeftHanded, Btn::RT) => &[Spell],
            (Layout::LeftHanded, Btn::L3) => &[Journal],
            (Layout::LeftHanded, Btn::R3) => &[Walk],

            (_, Btn::South) => &[Interact],
            (_, Btn::West) => &[Use, Alt, Sort],
            (_, Btn::East) => &[Jump, Back],
            (_, Btn::North) => &[Menu],
            (_, Btn::LB) => &[HotPrev, TabPrev],
            (_, Btn::RB) => &[HotNext, TabNext],
            (_, Btn::LT) => &[Spell],
            (_, Btn::RT) => &[Use],
            (_, Btn::Start) => &[Back],
            (_, Btn::Select) => &[Map],
            (_, Btn::L3) => &[Walk],
            (_, Btn::R3) => &[Journal],
            (_, Btn::Up) => &[Up],
            (_, Btn::Down) => &[Down],
            (_, Btn::Left) => &[Left],
            (_, Btn::Right) => &[Right],
        }
    }
    /// The buttons that do something, the one to show first.
    pub fn buttons(self, a: Act, d: Device) -> impl Iterator<Item = Btn> {
        // in the mirror the D-pad is where the hand lies
        let first = if self.mirrored() { 12 } else { 0 };
        Btn::ALL.into_iter().cycle().skip(first).take(Btn::ALL.len()).filter(move |b| self.acts(*b, d).contains(&a))
    }
    /// Walking is on the right stick.
    pub fn mirrored(self) -> bool {
        self == Layout::LeftHanded
    }
    /// The other stick moves a pointer about, rather than turning the hotbar.
    pub fn points(self) -> bool {
        self == Layout::Valley
    }
}

/// What a controller is doing just now. The layout can change while a button is down, so what it was pressed for is
/// kept, and that is what is let go.
#[derive(Default)]
pub struct Hands {
    held: Vec<(Btn, &'static [Act])>,
    /// Left and right, down and right being positive.
    sticks: [(f32, f32); 2],
    flick: bool,
    /// A stick has moved since they were last both at rest.
    seen: bool,
}
impl Hands {
    pub fn button(&mut self, b: Btn, on: bool, l: Layout, d: Device, i: &mut Input) {
        if on {
            let v = l.acts(b, d);
            self.held.retain(|h| h.0 != b);
            self.held.push((b, v));
            for a in v {
                i.press(*a)
            }
        } else if let Some(n) = self.held.iter().position(|h| h.0 == b) {
            let (_, v) = self.held.remove(n);
            // another button may be down for the same thing
            for a in v.iter().filter(|a| !self.held.iter().any(|h| h.1.contains(a))) {
                i.release(*a)
            }
        }
    }
    /// A stick has moved along one axis: `right` which stick, `up` whether it is the upright one.
    pub fn axis(&mut self, right: bool, up: bool, v: f32, l: Layout, i: &mut Input) {
        let s = &mut self.sticks[right as usize];
        *(if up { &mut s.1 } else { &mut s.0 }) = v;
        self.seen = true;
        if right == l.mirrored() || l.points() {
            return;
        }
        if up {
            if v.abs() > 0.5 {
                i.scroll += v * 0.5
            }
        } else if v.abs() > 0.7 && !self.flick {
            // a flick of the stick you don't walk with turns the hotbar
            self.flick = true;
            i.pressed |= if v > 0.0 { Act::HotNext } else { Act::HotPrev }.bit()
        } else if v.abs() < 0.3 {
            self.flick = false
        }
    }
    /// It has been unplugged.
    pub fn gone(&mut self, i: &mut Input) {
        *self = Hands::default();
        i.stick = (0.0, 0.0);
        i.point = (0.0, 0.0);
        i.down = 0
    }
    /// Sticks say nothing while they are held still, so this has to be asked for every update.
    pub fn apply(&mut self, l: Layout, i: &mut Input) {
        if self.seen {
            i.stick = self.sticks[l.mirrored() as usize];
            i.point = if l.points() { self.sticks[1] } else { (0.0, 0.0) };
            self.seen = self.sticks != [(0.0, 0.0); 2]
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    const PADS: [Device; 4] = [Device::Xbox, Device::PlayStation, Device::Deck, Device::Nintendo];

    #[test]
    fn nothing_is_out_of_reach() {
        use Act::*;
        for (l, d) in Layout::ALL.iter().flat_map(|l| PADS.map(|d| (*l, d))) {
            for a in [
                Up, Down, Left, Right, Use, Interact, Jump, Back, Menu, Map, Journal, Alt, TabPrev, TabNext, HotPrev, HotNext,
                Spell, Walk,
            ] {
                let b = l.buttons(a, d).next();
                assert!(b.is_some_and(|b| !d.picture(b).is_empty()), "no button for {a:?} on {l:?}, {d:?}")
            }
        }
    }
    #[test]
    fn yes_is_printed_a_on_nintendo_too() {
        for l in [Layout::Standard, Layout::Valley, Layout::Triggers] {
            let at = |d: Device| l.buttons(Act::Interact, d).next().unwrap();
            assert_eq!((at(Device::Xbox), at(Device::Nintendo)), (Btn::South, Btn::East));
            assert_eq!(Device::Nintendo.picture(Btn::East), "da")
        }
    }
    #[test]
    fn nothing_stays_down_when_the_layout_changes() {
        let (mut h, mut i) = (Hands::default(), Input::new(640, 360));
        h.button(Btn::South, true, Layout::Standard, Device::Xbox, &mut i);
        h.button(Btn::South, false, Layout::LeftHanded, Device::Xbox, &mut i);
        assert_eq!(i.down, 0);
        // two buttons for one thing: letting one go isn't letting go
        h.button(Btn::West, true, Layout::Standard, Device::Xbox, &mut i);
        h.button(Btn::RT, true, Layout::Standard, Device::Xbox, &mut i);
        h.button(Btn::West, false, Layout::Standard, Device::Xbox, &mut i);
        assert!(i.is(Act::Use) && !i.is(Act::Alt))
    }
}
