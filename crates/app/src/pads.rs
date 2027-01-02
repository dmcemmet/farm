//! Controllers. A thread sleeps on the operating system until a button moves, so an idle pad
//! costs nothing; the Steam Deck's two trackpads are read the same way when Steam isn't
//! already turning them into a mouse.
use game::input::{Act, Device, Input};
use gilrs::{ff::*, Axis, Button, EventType, GilrsBuilder};
use std::sync::mpsc::{channel, Sender};
use std::time::{Duration, Instant};
use winit::event_loop::EventLoopProxy;

/// Something a controller did. It wakes the main loop, which may be asleep.
#[derive(Debug, Clone, Copy)]
pub enum Event {
    Button(Button, bool, Device),
    Axis(Axis, f32, Device),
    /// It has been unplugged.
    Gone,
    /// One of the Steam Deck's touchpads, which are read straight from the device.
    Pad(DeckPad),
}
/// What a Deck trackpad did.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum DeckPad {
    /** Right pad: pointer travel, in fractions of the screen height. */
    Move(f32, f32),
    Click(bool),
    /** Left pad: notches. */
    Scroll(f32),
}

/// Are we on a Steam Deck? Steam says so, and the machine's own name does without Steam.
pub fn on_deck() -> bool {
    static D: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *D.get_or_init(|| {
        std::env::var("SteamDeck").is_ok_and(|v| v == "1")
            || std::fs::read_to_string("/sys/devices/virtual/dmi/id/product_name")
                .is_ok_and(|s| matches!(s.trim(), "Jupiter" | "Galileo"))
    })
}
/// Show or hide Steam's on-screen keyboard, by the same link SDL uses. Its letters arrive as ordinary key presses.
pub fn keyboard(up: bool) {
    let link =
        if up { "steam://open/keyboard?XPosition=0&YPosition=0&Width=0&Height=0&Mode=0" } else { "steam://close/keyboard" };
    std::thread::spawn(move || {
        let _ = crate::update::quiet("xdg-open".as_ref()).arg(link).stdout(std::process::Stdio::null()).status();
    });
}
fn kind(name: &str, vendor: Option<u16>) -> Device {
    if on_deck() {
        return Device::Deck;
    }
    let n = name.to_lowercase();
    if vendor == Some(0x054c)
        || n.contains("playstation")
        || n.contains("dualsense")
        || n.contains("dualshock")
        || n.contains("ps4")
        || n.contains("ps5")
    {
        Device::PlayStation
    } else if vendor == Some(0x28de) && n.contains("deck") {
        Device::Deck
    } else {
        Device::Xbox
    }
}

/// What the main loop keeps about controllers. They are read on threads of their own.
pub struct Pads {
    buzz: Sender<f32>,
    stick: [f32; 2],
    flick: bool,
    seen: bool,
}

/// What each button does. One button can mean several things, because a menu and the farm ask for different ones.
pub fn acts(b: Button) -> &'static [Act] {
    match b {
        Button::South => &[Act::Interact],
        Button::West => &[Act::Use, Act::Alt, Act::Sort],
        Button::East => &[Act::Jump, Act::Back],
        Button::North => &[Act::Menu],
        Button::LeftTrigger => &[Act::HotPrev, Act::TabPrev],
        Button::RightTrigger => &[Act::HotNext, Act::TabNext],
        Button::LeftTrigger2 => &[Act::Spell],
        Button::RightTrigger2 => &[Act::Use],
        Button::Start => &[Act::Back],
        Button::Select => &[Act::Map],
        Button::LeftThumb => &[Act::Walk],
        Button::RightThumb => &[Act::Journal],
        Button::DPadUp => &[Act::Up],
        Button::DPadDown => &[Act::Down],
        Button::DPadLeft => &[Act::Left],
        Button::DPadRight => &[Act::Right],
        _ => &[],
    }
}

impl Pads {
    /// Starts the threads that wait for controllers.
    pub fn start(to: EventLoopProxy<Event>) -> Pads {
        let (buzz, want) = channel::<f32>();
        #[cfg(target_os = "linux")]
        if on_deck() {
            let to = to.clone();
            std::thread::spawn(move || deck::watch(|e| to.send_event(Event::Pad(e)).is_ok()));
        }
        std::thread::spawn(move || {
            let mut g = match GilrsBuilder::new().set_axis_to_btn(0.5, 0.35).build() {
                Ok(g) => g,
                Err(gilrs::Error::NotImplemented(g)) => g,
                Err(e) => {
                    eprintln!("Controllers unavailable: {e}");
                    return;
                }
            };
            let mut used = Instant::now() - Duration::from_secs(60);
            let mut last = None;
            let mut playing: Vec<Effect> = vec![]; // dropping an effect stops it
            loop {
                // awake enough to buzz on time while a pad is in hand, asleep otherwise
                let nap = if used.elapsed() < Duration::from_secs(8) { 25 } else { 1000 };
                if let Some(e) = g.next_event_blocking(Some(Duration::from_millis(nap))) {
                    let p = g.gamepad(e.id);
                    let d = kind(p.name(), p.vendor_id());
                    let out = match e.event {
                        EventType::ButtonPressed(b, _) => Some(Event::Button(b, true, d)),
                        EventType::ButtonReleased(b, _) => Some(Event::Button(b, false, d)),
                        EventType::AxisChanged(a, v, _) => Some(Event::Axis(a, v, d)),
                        EventType::Disconnected => Some(Event::Gone),
                        _ => None,
                    };
                    if let Some(o) = out {
                        used = Instant::now();
                        last = Some(e.id);
                        if to.send_event(o).is_err() {
                            return;
                        }
                    }
                }
                let Some(k) = want.try_iter().reduce(f32::max) else { continue };
                let Some(id) = last.filter(|id| g.connected_gamepad(*id).is_some_and(|p| p.is_ff_supported())) else { continue };
                let long = Ticks::from_ms((k * 1000.0).clamp(40.0, 400.0) as u32);
                let play = Replay { play_for: long, ..Default::default() };
                let effect = EffectBuilder::new()
                    .add_effect(BaseEffect {
                        kind: BaseEffectType::Strong { magnitude: 22_000 },
                        scheduling: play,
                        envelope: Default::default(),
                    })
                    .add_effect(BaseEffect {
                        kind: BaseEffectType::Weak { magnitude: 30_000 },
                        scheduling: play,
                        envelope: Default::default(),
                    })
                    .repeat(Repeat::For(long))
                    .gamepads(&[id])
                    .finish(&mut g)
                    .ok();
                playing.clear();
                if let Some(e) = effect {
                    let _ = e.play();
                    playing.push(e)
                }
            }
        });
        Pads { buzz, stick: [0.0; 2], flick: false, seen: false }
    }
    pub fn rumble(&self, s: f32) {
        let _ = self.buzz.send(s);
    }

    /// Fold an event into the input. Says which device it came from if that is news.
    pub fn event(&mut self, e: Event, i: &mut Input) -> Option<Device> {
        match e {
            Event::Button(b, on, d) => {
                for a in acts(b) {
                    if on {
                        i.press(*a)
                    } else {
                        i.release(*a)
                    }
                }
                Some(d)
            }
            Event::Axis(a, v, d) => {
                match a {
                    Axis::LeftStickX => self.stick[0] = v,
                    Axis::LeftStickY => self.stick[1] = -v,
                    // a flick of the right stick turns the hotbar
                    Axis::RightStickX => {
                        if v.abs() > 0.7 && !self.flick {
                            self.flick = true;
                            i.pressed |= if v > 0.0 { Act::HotNext } else { Act::HotPrev }.bit()
                        } else if v.abs() < 0.3 {
                            self.flick = false
                        }
                    }
                    Axis::RightStickY => {
                        if v.abs() > 0.5 {
                            i.scroll -= v * 0.5
                        }
                    }
                    _ => return None,
                }
                self.seen = true;
                (v.abs() > 0.25).then_some(d)
            }
            Event::Gone => {
                self.stick = [0.0; 2];
                i.stick = (0.0, 0.0);
                i.down = 0;
                None
            }
            Event::Pad(p) => {
                match p {
                    DeckPad::Move(x, y) => {
                        let (w, h) = (i.screen.0 as f32, i.screen.1 as f32);
                        let at = i.pointer.unwrap_or((w / 2.0, h / 2.0));
                        i.pointer = Some(((at.0 + x * h).clamp(0.0, w - 1.0), (at.1 + y * h).clamp(0.0, h - 1.0)));
                        i.pointer_moved = true
                    }
                    DeckPad::Click(d) => {
                        i.left_down = d;
                        i.left_pressed |= d
                    }
                    DeckPad::Scroll(n) => i.scroll += n,
                }
                Some(Device::Deck)
            }
        }
    }
    /// The stick persists between events.
    pub fn apply(&mut self, i: &mut Input) {
        if self.seen {
            i.stick = (self.stick[0], self.stick[1]);
            if self.stick == [0.0; 2] {
                self.seen = false
            }
        }
    }
}

#[allow(dead_code)]
pub mod touch {
    //! Finger positions to gestures. Kept apart from the device so it can be tested anywhere.
    use super::DeckPad;
    /// The kernel reports a pad as -32767..32767 on two axes, and exactly zero when untouched.
    #[derive(Default)]
    pub struct Pads {
        left: Option<(f32, f32)>,
        right: Option<(f32, f32)>,
        now: [f32; 4],
        roll: f32,
    }
    impl Pads {
        pub fn axis(&mut self, i: usize, v: i32) {
            self.now[i] = v as f32 / 32767.0
        }
        /// Call when the kernel closes a report.
        pub fn sync(&mut self, mut out: impl FnMut(DeckPad)) {
            let at = |x: f32, y: f32| (x != 0.0 || y != 0.0).then_some((x, y));
            let (l, r) = (at(self.now[0], self.now[1]), at(self.now[2], self.now[3]));
            if let (Some(a), Some(b)) = (self.right, r) {
                let (dx, dy) = (b.0 - a.0, a.1 - b.1);
                // slow is precise, fast covers ground; tiny jitters are nothing
                let v = (dx * dx + dy * dy).sqrt();
                if v > 0.0015 {
                    let k = 0.32 + (v * 9.0).min(0.7);
                    out(DeckPad::Move(dx * k, dy * k))
                }
            }
            if let (Some(a), Some(b)) = (self.left, l) {
                self.roll += if (b.1 - a.1).abs() > (b.0 - a.0).abs() { a.1 - b.1 } else { b.0 - a.0 } / 0.28;
                let n = self.roll.trunc();
                if n != 0.0 {
                    self.roll -= n;
                    out(DeckPad::Scroll(n))
                }
            } else {
                self.roll = 0.0
            }
            self.left = l;
            self.right = r;
        }
    }
    #[cfg(test)]
    mod tests {
        use super::*;
        fn play(v: &[(usize, i32)]) -> Vec<DeckPad> {
            let mut p = Pads::default();
            let mut o = vec![];
            for (a, b) in v {
                p.axis(*a, *b);
                p.sync(|e| o.push(e))
            }
            o
        }
        #[test]
        fn touching_down_does_not_jump_the_pointer() {
            assert!(play(&[(2, 30000)]).is_empty());
            assert!(play(&[(2, 30000), (2, 0)]).is_empty())
        }
        #[test]
        fn right_pad_moves_with_the_finger() {
            let o = play(&[(2, 1000), (2, 4000)]);
            assert!(matches!(o[..], [DeckPad::Move(x, y)] if x > 0.0 && y == 0.0))
        }
        #[test]
        fn up_is_up() {
            let o = play(&[(3, 1000), (3, 4000)]);
            assert!(matches!(o[..], [DeckPad::Move(_, y)] if y < 0.0))
        }
        #[test]
        fn left_pad_scrolls_in_notches() {
            let v: Vec<_> = (1..=20).map(|i| (0, i * 1500)).collect();
            let n: f32 = play(&v).iter().map(|e| if let DeckPad::Scroll(n) = e { *n } else { panic!() }).sum();
            assert_eq!(n, 3.0)
        }
    }
}

#[cfg(target_os = "linux")]
mod deck {
    use super::{touch, DeckPad};
    use evdev::{AbsoluteAxisCode as Ax, EventSummary, KeyCode, SynchronizationCode};
    /// Reads the Deck's own controller. In Game Mode, Steam holds it and presents a mouse and a
    /// plain gamepad instead; then nothing is found here, which is fine.
    pub fn watch(mut send: impl FnMut(DeckPad) -> bool) {
        let Some((_, mut d)) = evdev::enumerate().find(|(_, d)| {
            let i = d.input_id();
            i.vendor() == 0x28de
                && i.product() == 0x1205
                && d.supported_absolute_axes().is_some_and(|a| a.contains(Ax::ABS_HAT1X))
        }) else {
            return;
        };
        let mut p = touch::Pads::default();
        while let Ok(ev) = d.fetch_events() {
            for e in ev {
                let mut ok = true;
                match e.destructure() {
                    EventSummary::AbsoluteAxis(_, a, v) => match a {
                        Ax::ABS_HAT0X => p.axis(0, v),
                        Ax::ABS_HAT0Y => p.axis(1, v),
                        Ax::ABS_HAT1X => p.axis(2, v),
                        Ax::ABS_HAT1Y => p.axis(3, v),
                        _ => {}
                    },
                    EventSummary::Key(_, KeyCode::BTN_THUMB2, v) => ok = send(DeckPad::Click(v != 0)),
                    EventSummary::Synchronization(_, SynchronizationCode::SYN_REPORT, _) => p.sync(|e| ok &= send(e)),
                    _ => {}
                }
                if !ok {
                    return;
                }
            }
        }
    }
}
