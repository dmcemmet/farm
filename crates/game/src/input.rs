//! Device-independent input. The shell (or the test harness) fills in an [`Input`] each frame;
//! nothing in the game ever asks which physical key was pressed.

/// What the player can mean, whatever they are holding.
#[derive(Copy, Clone, PartialEq, Eq, Debug, Hash)]
#[repr(u8)]
pub enum Act {
    Up,
    Down,
    Left,
    Right,
    /// Swing the tool, place, plant, gift.
    Use,
    /// Talk, open, pick up; "yes" in menus.
    Interact,
    Jump,
    /// Cancel in menus, pause outside of them.
    Back,
    Menu,
    Map,
    Journal,
    /// Secondary action in menus: half a stack, five at a time.
    Alt,
    TabPrev,
    TabNext,
    HotPrev,
    HotNext,
    Spell,
    Walk,
    ZoomIn,
    ZoomOut,
    Sort,
    Slot0,
    Slot1,
    Slot2,
    Slot3,
    Slot4,
    Slot5,
    Slot6,
    Slot7,
    Slot8,
    Slot9,
    Slot10,
    Slot11,
}
impl Act {
    /// Every one of them.
    pub const ALL: [Act; 33] = [
        Act::Up,
        Act::Down,
        Act::Left,
        Act::Right,
        Act::Use,
        Act::Interact,
        Act::Jump,
        Act::Back,
        Act::Menu,
        Act::Map,
        Act::Journal,
        Act::Alt,
        Act::TabPrev,
        Act::TabNext,
        Act::HotPrev,
        Act::HotNext,
        Act::Spell,
        Act::Walk,
        Act::ZoomIn,
        Act::ZoomOut,
        Act::Sort,
        Act::Slot0,
        Act::Slot1,
        Act::Slot2,
        Act::Slot3,
        Act::Slot4,
        Act::Slot5,
        Act::Slot6,
        Act::Slot7,
        Act::Slot8,
        Act::Slot9,
        Act::Slot10,
        Act::Slot11,
    ];
    pub fn bit(self) -> u64 {
        1 << self as u8
    }
    pub fn slot(i: usize) -> Act {
        Act::ALL[21 + i]
    }
}

/// Which prompts to show.
#[derive(Copy, Clone, PartialEq, Eq, Debug, Default)]
pub enum Device {
    #[default]
    Keys,
    Touchpad,
    Xbox,
    PlayStation,
    Deck,
}
impl Device {
    pub fn pad(self) -> bool {
        matches!(self, Device::Xbox | Device::PlayStation | Device::Deck)
    }
    /// What to call the button for something, on this device.
    pub fn prompt(self, a: Act) -> &'static str {
        match self {
            Device::Keys => match a {
                Act::Interact => "E",
                Act::Use => "LMB",
                Act::Jump => "Space",
                Act::Back => "Esc",
                Act::Alt => "RMB",
                Act::Menu => "Tab",
                Act::Map => "M",
                Act::Journal => "J",
                Act::Spell => "R",
                Act::Sort => "Z",
                Act::TabPrev => "Q",
                Act::TabNext => "R",
                _ => "",
            },
            Device::Touchpad => match a {
                Act::Interact => "2-tap",
                Act::Use => "Tap",
                Act::Alt => "2-tap",
                Act::HotPrev | Act::HotNext => "Swipe",
                a => Device::Keys.prompt(a),
            },
            Device::PlayStation => match a {
                Act::Interact => "X",
                Act::Use => "Sq",
                Act::Jump | Act::Back => "O",
                Act::Menu => "\u{25b2}",
                Act::Alt | Act::Sort => "Sq",
                Act::TabPrev => "L1",
                Act::TabNext => "R1",
                Act::Map => "Share",
                Act::Spell => "L2",
                _ => "",
            },
            _ => match a {
                Act::Interact => "A",
                Act::Use => "X",
                Act::Jump | Act::Back => "B",
                Act::Menu => "Y",
                Act::Alt | Act::Sort => "X",
                Act::TabPrev => "LB",
                Act::TabNext => "RB",
                Act::Map => "View",
                Act::Spell => "LT",
                _ => "",
            },
        }
    }
    /// The picture of a button, by its name in `art::keys`. Empty if this device has none for it.
    pub fn icon(self, a: Act) -> &'static str {
        use Act::*;
        match self {
            Device::Keys => match a {
                Interact => "E",
                Use => "lmb",
                Alt => "rmb",
                Jump => "Space",
                Back => "Esc",
                Menu => "Tab",
                Map => "M",
                Journal => "J",
                Spell | TabNext => "R",
                TabPrev => "Q",
                Sort => "Z",
                Walk => "Shift",
                HotPrev | HotNext => "wheel",
                ZoomIn => "+",
                ZoomOut => "-",
                _ => "",
            },
            Device::Touchpad => match a {
                Use => "tap",
                Interact | Alt => "tap2",
                HotPrev | HotNext => "slide",
                ZoomIn | ZoomOut => "pinch",
                a => Device::Keys.icon(a),
            },
            Device::PlayStation => match a {
                Interact => "cross",
                Use | Alt | Sort => "square",
                Jump | Back => "circle",
                Menu => "triangle",
                HotPrev | TabPrev => "L1",
                HotNext | TabNext => "R1",
                Spell => "L2",
                Map => "share",
                Walk => "l3",
                Journal => "r3",
                _ => "",
            },
            Device::Deck => match a {
                Interact => "da",
                Use | Alt | Sort => "dx",
                Jump | Back => "db",
                Menu => "dy",
                HotPrev | TabPrev => "L1",
                HotNext | TabNext => "R1",
                Spell => "L2",
                Map => "view",
                Walk => "l3",
                Journal => "r3",
                _ => "",
            },
            Device::Xbox => match a {
                Interact => "xa",
                Use | Alt | Sort => "xx",
                Jump | Back => "xb",
                Menu => "xy",
                HotPrev | TabPrev => "LB",
                HotNext | TabNext => "RB",
                Spell => "LT",
                Map => "view",
                Walk => "l3",
                Journal => "r3",
                _ => "",
            },
        }
    }
}

/// Everything a player did since the last frame, whatever they did it with. The shell fills it in.
#[derive(Clone, Debug, Default)]
pub struct Input {
    /// Seconds since the previous frame.
    pub dt: f32,
    /// How often the display shows a new picture, in hertz. Nought if nobody knows.
    pub hz: f32,
    /// Window size in physical pixels.
    pub screen: (i32, i32),
    pub device: Device,
    /// Analogue movement, each axis -1..1. Digital movement goes through `down`.
    pub stick: (f32, f32),
    /// A bit for each `Act` being held, and below for each that has just gone down.
    pub down: u64,
    pub pressed: u64,
    /// Pointer in physical pixels, if one is in use.
    pub pointer: Option<(f32, f32)>,
    pub pointer_moved: bool,
    pub left_down: bool,
    pub left_pressed: bool,
    pub right_pressed: bool,
    pub right_down: bool,
    /// Wheel notches or accumulated trackpad distance; positive is down/right.
    pub scroll: f32,
    /// Pinch: +0.1 is ten percent larger.
    pub pinch: f32,
    pub text: String,
    pub backspace: u32,
    pub focused: bool,
    /// Chance from outside, different every time the game is started. Nought in tests, which must repeat.
    pub luck: u64,
}
impl Input {
    pub fn new(w: i32, h: i32) -> Input {
        Input { dt: 1.0 / 60.0, screen: (w, h), focused: true, ..Default::default() }
    }
    pub fn is(&self, a: Act) -> bool {
        self.down & a.bit() != 0
    }
    pub fn hit(&self, a: Act) -> bool {
        self.pressed & a.bit() != 0
    }
    pub fn press(&mut self, a: Act) {
        self.pressed |= a.bit();
        self.down |= a.bit()
    }
    pub fn release(&mut self, a: Act) {
        self.down &= !a.bit()
    }
    /// Forget everything that only lasts one frame.
    pub fn next(&mut self) {
        self.pressed = 0;
        self.pointer_moved = false;
        self.left_pressed = false;
        self.right_pressed = false;
        self.scroll = 0.0;
        self.pinch = 0.0;
        self.text.clear();
        self.backspace = 0;
    }
    /// Has anything at all been done?
    pub fn active(&self) -> bool {
        self.pressed != 0
            || self.pointer_moved
            || self.left_pressed
            || self.right_pressed
            || self.scroll != 0.0
            || self.pinch != 0.0
            || !self.text.is_empty()
            || self.backspace > 0
    }
    /// Which way to walk, from the stick and the keys together, each axis from -1 to 1.
    pub fn dir(&self) -> (f32, f32) {
        let mut v = self.stick;
        if v.0.abs() < 0.2 && v.1.abs() < 0.2 {
            v = (0.0, 0.0)
        }
        if self.is(Act::Left) {
            v.0 -= 1.0
        }
        if self.is(Act::Right) {
            v.0 += 1.0
        }
        if self.is(Act::Up) {
            v.1 -= 1.0
        }
        if self.is(Act::Down) {
            v.1 += 1.0
        }
        (v.0.clamp(-1.0, 1.0), v.1.clamp(-1.0, 1.0))
    }
}
