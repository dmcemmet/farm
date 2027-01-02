//! Device-independent input. The shell (or the test harness) fills in an [`Input`] each frame;
//! nothing in the game ever asks which physical key was pressed.
use crate::layout::{Btn, Layout};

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
    /// Straight to the recipes.
    Craft,
}
impl Act {
    /// Every one of them.
    pub const ALL: [Act; 34] = [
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
        Act::Craft,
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
    Nintendo,
}
impl Device {
    pub fn pad(self) -> bool {
        !matches!(self, Device::Keys | Device::Touchpad)
    }
    /// The picture of the key for something, by its name in `art::keys`. Empty if there is none, and for a controller,
    /// where it depends on the layout: see `Input::icon`.
    fn key(self, a: Act) -> &'static str {
        use Act::*;
        match (self, a) {
            (Device::Touchpad, Use) => "tap",
            (Device::Touchpad, Interact | Alt) => "tap2",
            (Device::Touchpad, HotPrev | HotNext) => "slide",
            (Device::Touchpad, ZoomIn | ZoomOut) => "pinch",
            (_, Interact) => "E",
            (_, Use) => "lmb",
            (_, Alt) => "rmb",
            (_, Jump) => "Space",
            (_, Back) => "Esc",
            (_, Menu) => "Tab",
            (_, Map) => "M",
            (_, Journal) => "J",
            (_, Spell | TabNext) => "R",
            (_, TabPrev) => "Q",
            (_, Sort) => "Z",
            (_, Walk) => "Shift",
            (_, HotPrev | HotNext) => "wheel",
            (_, ZoomIn) => "+",
            (_, ZoomOut) => "-",
            _ => "",
        }
    }
    /// The picture of a controller's button, by its name in `art::keys`.
    pub fn picture(self, b: Btn) -> &'static str {
        use Device::*;
        match (b, self) {
            (Btn::South, PlayStation) => "cross",
            (Btn::East, PlayStation) => "circle",
            (Btn::West, PlayStation) => "square",
            (Btn::North, PlayStation) => "triangle",
            (Btn::South, Nintendo) | (Btn::East, Deck) => "db",
            (Btn::East, Nintendo) | (Btn::South, Deck) => "da",
            (Btn::West, Nintendo) | (Btn::North, Deck) => "dy",
            (Btn::North, Nintendo) | (Btn::West, Deck) => "dx",
            (Btn::South, _) => "xa",
            (Btn::East, _) => "xb",
            (Btn::West, _) => "xx",
            (Btn::North, _) => "xy",
            (Btn::LB, Nintendo) => "nl",
            (Btn::RB, Nintendo) => "nr",
            (Btn::LT, Nintendo) => "ZL",
            (Btn::RT, Nintendo) => "ZR",
            (Btn::LB, PlayStation | Deck) => "L1",
            (Btn::RB, PlayStation | Deck) => "R1",
            (Btn::LT, PlayStation | Deck) => "L2",
            (Btn::RT, PlayStation | Deck) => "R2",
            (Btn::LB, _) => "LB",
            (Btn::RB, _) => "RB",
            (Btn::LT, _) => "LT",
            (Btn::RT, _) => "RT",
            (Btn::Start, Nintendo) => "plus",
            (Btn::Select, Nintendo) => "minus",
            (Btn::Start, _) => "menu",
            (Btn::Select, PlayStation) => "share",
            (Btn::Select, _) => "view",
            (Btn::L3, _) => "l3",
            (Btn::R3, _) => "r3",
            (Btn::Up, _) => "dpad_up",
            (Btn::Down, _) => "dpad_down",
            (Btn::Left, _) => "dpad_left",
            (Btn::Right, _) => "dpad_right",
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
    /// How the controller is laid out. The game fills it in from the settings.
    pub layout: Layout,
    /// Analogue movement, each axis -1..1. Digital movement goes through `down`.
    pub stick: (f32, f32),
    /// The stick that moves the pointer, in layouts that have one.
    pub point: (f32, f32),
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
    /// The picture of the button for something, by its name in `art::keys`. Empty if there is none.
    pub fn icon(&self, a: Act) -> &'static str {
        if self.device.pad() {
            self.layout.buttons(a, self.device).next().map_or("", |b| self.device.picture(b))
        } else {
            self.device.key(a)
        }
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
