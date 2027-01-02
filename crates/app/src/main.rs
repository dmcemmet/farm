//! Lanterns of Wickmere: the window, and everything that touches the machine.
#![cfg_attr(windows, windows_subsystem = "windows")]
mod keys;
mod pads;
mod screen;
mod speaker;
mod update;

use game::{input::*, settings::*, Game, Pace};
use std::sync::Arc;
use std::time::{Duration, Instant};
use winit::application::ApplicationHandler;
use winit::event::*;
use winit::event_loop::{ActiveEventLoop, ControlFlow, EventLoop};
use winit::keyboard::PhysicalKey;
use winit::window::{Fullscreen, Icon, Window, WindowId};

/// Where saves live on each system. `WICKMERE_DIR` overrides it.
fn data_dir() -> std::path::PathBuf {
    let v = |k: &str| std::env::var_os(k).filter(|s| !s.is_empty()).map(std::path::PathBuf::from);
    if let Some(d) = v("WICKMERE_DIR") {
        return d;
    }
    let home = || v("HOME").unwrap_or_else(|| ".".into());
    if cfg!(windows) {
        v("APPDATA").unwrap_or_else(|| ".".into()).join("Wickmere")
    } else if cfg!(target_os = "macos") {
        home().join("Library/Application Support/Wickmere")
    } else {
        v("XDG_DATA_HOME").unwrap_or_else(|| home().join(".local/share")).join("wickmere")
    }
}

struct App {
    g: Game,
    inp: Input,
    win: Option<Arc<Window>>,
    screen: Option<screen::Screen>,
    speaker: speaker::Speaker,
    pads: pads::Pads,
    /// Steam's on-screen keyboard was called up.
    board: bool,
    last: Instant,
    /// When the display was last asked how fast it is.
    looked: Option<Instant>,
    /// Something happened that deserves a prompt answer.
    poke: bool,
    hash: u64,
    hidden: bool,
    dirty: bool,
    full: bool,
    alt: bool,
    cursor: bool,
    /// Trackpad distance not yet worth a notch.
    swipe: f32,
    smoke: Option<Smoke>,
    cpu: bool,
    updater: update::Updater,
}
/// `--smoke <seconds>`: run a scripted visit in a real window, then report and quit.
struct Smoke {
    until: Instant,
    start: Instant,
    ticks: u32,
    shown: u32,
    busy: Duration,
}

impl App {
    /// One update: gathers what was pressed, runs the game, plays its sounds, and asks for a new picture if it changed.
    fn tick(&mut self, el: &ActiveEventLoop) {
        let now = Instant::now();
        let dt = (now - self.last).as_secs_f32();
        self.last = now;
        self.poke = false;
        // screens can be changed, and so can their speed
        if self.looked.is_none_or(|t| now - t > Duration::from_secs(2)) {
            self.looked = Some(now);
            let m = self.win.as_ref().and_then(|w| w.current_monitor()).and_then(|m| m.refresh_rate_millihertz());
            self.inp.hz = m.map_or(0.0, |m| m as f32 / 1000.0)
        }
        self.inp.dt = if self.g.steady { game::pace::even(dt, self.inp.hz) } else { dt }.min(0.25);
        self.pads.apply(&mut self.inp, &self.g.settings);
        if let Some(s) = &mut self.smoke {
            s.ticks += 1;
            self.inp.focused = true;
            let t = (now - s.start).as_secs_f32();
            // new game, then a stroll
            if s.ticks == 20 {
                self.g.start(sim::World::new(3, "Robin", "Wickfield", Default::default()), 2);
                self.g.w.flags.insert("arrived".into());
                self.g.w.scene = None
            }
            if s.ticks > 20 {
                if t % 4.0 < 2.0 {
                    self.inp.press(Act::Down)
                } else {
                    self.inp.release(Act::Down)
                }
            }
            if now > s.until {
                let r = self.screen.as_ref().map_or("none".into(), |s| s.name());
                println!(
                    "smoke ok: {} updates, {} pictures shown in {t:.1}s, {:.2} ms per update, renderer {r}",
                    s.ticks,
                    s.shown,
                    s.busy.as_secs_f32() * 1000.0 / s.ticks as f32
                );
                el.exit();
            }
        }
        self.updater.tick(&mut self.g);
        self.g.update(&self.inp);
        // the Deck has no keys of its own, so Steam's come up over the game. Enter puts them away, and mustn't call them back
        let asked = std::mem::take(&mut self.g.focus.keyboard);
        if pads::on_deck() {
            if asked && self.inp.device != Device::Keys {
                self.board = true;
                pads::keyboard(true)
            } else if self.board && !self.g.typing() {
                self.board = false;
                pads::keyboard(false)
            }
        }
        self.inp.next();
        for s in self.g.sounds.drain(..) {
            self.speaker.play(s)
        }
        self.speaker.set(self.g.track(), self.g.settings.music, self.g.settings.sound, self.inp.focused && !self.hidden);
        if self.g.rumble > 0.0 && self.g.settings.rumble && self.inp.device.pad() {
            self.pads.rumble(self.g.rumble)
        }
        if self.g.quit {
            el.exit()
        }
        let Some(w) = &self.win else { return };
        if self.full != self.g.settings.fullscreen {
            self.full = self.g.settings.fullscreen;
            w.set_fullscreen(self.full.then_some(Fullscreen::Borderless(None)))
        }
        let cur = (self.g.focus.mouse || !self.inp.device.pad()) && self.g.hand.is_none();
        if cur != self.cursor {
            self.cursor = cur;
            w.set_cursor_visible(cur)
        }
        let h = self.g.frame.hash() ^ self.g.view.ground_id.wrapping_mul(0x9e3779b97f4a7c15);
        // the same picture again: leave the graphics card asleep
        if (h != self.hash || self.dirty || self.g.steady) && !self.hidden {
            self.hash = h;
            self.dirty = false;
            w.request_redraw()
        }
        if let Some(s) = &mut self.smoke {
            s.busy += now.elapsed()
        }
    }
    fn step(&self) -> Option<Duration> {
        let f = |n: u32| Some(Duration::from_secs_f64(1.0 / n as f64));
        let quick = match self.g.settings.power {
            2 => 40.0,
            3 => 30.0,
            _ => game::pace::rate(self.inp.hz),
        };
        if self.g.steady && !self.hidden {
            // showing a picture waits for the display, which keeps better time than we could. Waking just before it
            // would only risk being late, so be ready well ahead. A display that doesn't make us wait gets a clock.
            let waits = matches!(self.screen, Some(screen::Screen::Card { .. })) && self.inp.hz <= 125.0;
            return Some(Duration::from_secs_f32(if waits { 0.7 } else { 1.0 } / quick));
        }
        if self.poke {
            return f(quick as u32);
        }
        match self.g.pace() {
            _ if self.hidden => f(4),
            Pace::Fps(n) => f(n),
            Pace::Idle if self.smoke.is_some() => f(10),
            Pace::Idle => None,
        }
    }
    fn used(&mut self, d: Device) {
        self.inp.device = d;
        self.poke = true
    }
    /// Moving a mouse shouldn't take a Deck's button prompts away: its right pad is a mouse.
    fn used_pointer(&mut self) {
        self.poke = true;
        if self.inp.device.pad() && !pads::on_deck() {
            self.inp.device = Device::Keys
        }
    }
    fn fullscreen(&mut self) {
        self.g.settings.fullscreen ^= true;
        self.g.save_settings();
        self.poke = true
    }
}

impl ApplicationHandler<pads::Event> for App {
    /// Opens the window. Some systems only allow it once the program is under way.
    fn resumed(&mut self, el: &ActiveEventLoop) {
        if self.win.is_some() {
            return;
        }
        let mut a = Window::default_attributes()
            .with_title("Lanterns of Wickmere")
            .with_inner_size(winit::dpi::LogicalSize::new(1280.0, 720.0))
            .with_min_inner_size(winit::dpi::LogicalSize::new(480.0, 270.0))
            .with_window_icon(icon());
        self.full = self.g.settings.fullscreen;
        if self.full {
            a = a.with_fullscreen(Some(Fullscreen::Borderless(None)))
        }
        let w = match el.create_window(a) {
            Ok(w) => Arc::new(w),
            Err(e) => {
                eprintln!("Couldn't open a window: {e}");
                el.exit();
                return;
            }
        };
        w.set_ime_allowed(false);
        let s = w.inner_size();
        self.inp.screen = (s.width as i32, s.height as i32);
        match screen::Screen::new(w.clone(), self.cpu) {
            Ok(s) => self.screen = Some(s),
            Err(e) => {
                eprintln!("Couldn't draw to the window: {e}");
                el.exit()
            }
        }
        self.win = Some(w);
        self.poke = true;
    }
    fn user_event(&mut self, _: &ActiveEventLoop, e: pads::Event) {
        if let Some(d) = self.pads.event(e, &mut self.inp, &self.g.settings) {
            self.used(d)
        } else {
            self.poke = true
        }
    }
    /// Turns what the window reports into `Input`. Nothing is decided here but when to draw and when to stop.
    fn window_event(&mut self, el: &ActiveEventLoop, _: WindowId, e: WindowEvent) {
        match e {
            WindowEvent::CloseRequested => {
                self.g.keep(false);
                el.exit()
            }
            WindowEvent::Resized(s) => {
                if s.width == 0 || s.height == 0 {
                    self.hidden = true;
                    return;
                }
                self.hidden = false;
                self.inp.screen = (s.width as i32, s.height as i32);
                if let Some(c) = &mut self.screen {
                    c.resize(s.width, s.height)
                }
                self.dirty = true;
                self.poke = true
            }
            WindowEvent::Occluded(o) => {
                self.hidden = o;
                self.dirty = true;
                self.poke = true
            }
            WindowEvent::Focused(f) => {
                self.inp.focused = f;
                if !f {
                    self.g.leave();
                    self.inp.down = 0;
                    self.inp.stick = (0.0, 0.0);
                    self.inp.left_down = false;
                    self.inp.right_down = false
                }
                self.poke = true
            }
            WindowEvent::RedrawRequested => {
                let g = &mut self.g;
                // a request can arrive before the first update has drawn anything
                if g.frame.w == 0 {
                    return;
                }
                if let (Some(s), Some(w)) = (&mut self.screen, &self.win) {
                    w.pre_present_notify();
                    match s.show(&g.frame, &mut g.atlas, &g.view.ground, g.view.ground_id) {
                        screen::Shown::Yes => {
                            if let Some(s) = &mut self.smoke {
                                s.shown += 1
                            }
                        }
                        screen::Shown::Later => self.dirty = true,
                        screen::Shown::Lost => {
                            let z = w.inner_size();
                            match screen::Screen::new(w.clone(), self.cpu) {
                                Ok(mut n) => {
                                    n.resize(z.width.max(1), z.height.max(1));
                                    g.atlas.dirty.clear();
                                    g.atlas.dirty.push(art::draw::Sp {
                                        x: 0,
                                        y: 0,
                                        w: art::draw::ATLAS as i16,
                                        h: art::draw::ATLAS as i16,
                                    });
                                    *s = n;
                                    self.dirty = true
                                }
                                Err(e) => {
                                    eprintln!("Lost the display: {e}");
                                    el.exit()
                                }
                            }
                        }
                    }
                }
            }
            WindowEvent::ModifiersChanged(m) => self.alt = m.state().alt_key(),
            WindowEvent::KeyboardInput { event, .. } => {
                let down = event.state.is_pressed();
                let typing = self.g.typing();
                // before anything else: on-screen keyboards send letters from keys that don't exist
                if down && typing && !self.alt {
                    if let Some(t) = &event.text {
                        self.inp.text.extend(t.chars().filter(|c| !c.is_control()))
                    }
                }
                let PhysicalKey::Code(k) = event.physical_key else {
                    self.poke = true;
                    return;
                };
                if down
                    && !event.repeat
                    && (k == winit::keyboard::KeyCode::F11 || k == winit::keyboard::KeyCode::Enter && self.alt)
                {
                    self.fullscreen();
                    return;
                }
                if down && typing && k == winit::keyboard::KeyCode::Backspace {
                    self.inp.backspace += 1
                }
                for a in keys::acts(k, typing && down) {
                    if !down {
                        self.inp.release(*a)
                    } else if !event.repeat {
                        self.inp.press(*a)
                    }
                }
                let d = if self.inp.device == Device::Touchpad { Device::Touchpad } else { Device::Keys };
                self.used(d);
            }
            WindowEvent::CursorMoved { position: p, .. } => {
                let p = (p.x as f32, p.y as f32);
                if self.inp.pointer != Some(p) {
                    self.inp.pointer = Some(p);
                    self.inp.pointer_moved = true;
                    self.used_pointer()
                }
            }
            WindowEvent::CursorLeft { .. } => {
                self.inp.pointer = None;
                self.poke = true
            }
            WindowEvent::MouseInput { state, button, .. } => {
                let d = state.is_pressed();
                match button {
                    MouseButton::Left => {
                        self.inp.left_down = d;
                        self.inp.left_pressed |= d
                    }
                    MouseButton::Right => {
                        self.inp.right_down = d;
                        self.inp.right_pressed |= d;
                        if d {
                            self.inp.press(Act::Alt)
                        } else {
                            self.inp.release(Act::Alt)
                        }
                    }
                    MouseButton::Middle | MouseButton::Forward => {
                        if d {
                            self.inp.press(Act::Menu)
                        } else {
                            self.inp.release(Act::Menu)
                        }
                    }
                    MouseButton::Back => {
                        if d {
                            self.inp.press(Act::Back)
                        } else {
                            self.inp.release(Act::Back)
                        }
                    }
                    _ => {}
                }
                self.used_pointer();
            }
            WindowEvent::MouseWheel { delta, phase, .. } => {
                match delta {
                    MouseScrollDelta::LineDelta(x, y) => self.inp.scroll -= if y != 0.0 { y } else { x },
                    // trackpads report distance: one notch per finger-width, with a fresh start for each touch
                    MouseScrollDelta::PixelDelta(p) => {
                        if phase == TouchPhase::Started {
                            self.swipe = 0.0
                        }
                        let k = self.win.as_ref().map_or(1.0, |w| w.scale_factor()) as f32 * 34.0;
                        self.swipe -= if p.y.abs() >= p.x.abs() { p.y } else { p.x } as f32 / k;
                        let n = self.swipe.trunc();
                        self.swipe -= n;
                        self.inp.scroll += n;
                        if !self.inp.device.pad() {
                            self.inp.device = Device::Touchpad
                        }
                    }
                }
                self.used_pointer();
            }
            WindowEvent::PinchGesture { delta, .. } => {
                if delta.is_finite() {
                    self.inp.pinch += delta as f32
                }
                if !self.inp.device.pad() {
                    self.inp.device = Device::Touchpad
                }
                self.poke = true
            }
            // two-finger double tap on a Mac: the map
            WindowEvent::DoubleTapGesture { .. } => {
                self.inp.pressed |= Act::Map.bit();
                self.poke = true
            }
            _ => {}
        }
    }
    fn about_to_wait(&mut self, el: &ActiveEventLoop) {
        if self.win.is_none() {
            return;
        }
        // vsync does the fine timing at full speed, so aim a touch early
        let due = self.step().map(|d| self.last + d - Duration::from_millis(1));
        if due.is_some_and(|t| t <= Instant::now()) {
            self.tick(el)
        }
        match self.step() {
            Some(d) => el.set_control_flow(ControlFlow::WaitUntil(self.last + d - Duration::from_millis(1))),
            None => el.set_control_flow(ControlFlow::Wait),
        }
    }
}

fn icon() -> Option<Icon> {
    let l = sim::data::DATA.npcs.first()?.look.clone();
    let m = art::bust::portrait(&l, "happy", 1).crop(14, 4, 64, 64);
    Icon::from_rgba(m.px.iter().flat_map(|c| [(c >> 16) as u8, (c >> 8) as u8, *c as u8, (c >> 24) as u8]).collect(), 64, 64).ok()
}

fn main() {
    let a: Vec<String> = std::env::args().skip(1).collect();
    if a.iter().any(|s| s == "--help" || s == "-h") {
        println!("wickmere [--cpu] [--smoke SECONDS] [--version]\n  --cpu     draw without a graphics card\n  --smoke   open, walk about, report, close\nWICKMERE_DIR sets where saves go; WGPU_BACKEND picks vulkan, metal, dx12 or gl.");
        return;
    }
    if a.iter().any(|s| s == "--version" || s == "-V") {
        println!("wickmere {}", env!("CARGO_PKG_VERSION"));
        return;
    }
    let smoke = a.iter().position(|s| s == "--smoke").map(|i| a.get(i + 1).and_then(|s| s.parse().ok()).unwrap_or(5.0f32));
    let el = match EventLoop::<pads::Event>::with_user_event().build() {
        Ok(e) => e,
        Err(e) => {
            eprintln!("No display to open a window on: {e}");
            std::process::exit(1)
        }
    };
    let store: Box<dyn Store> = if smoke.is_some() { Box::new(MemStore::default()) } else { Box::new(DirStore(data_dir())) };
    let pads = pads::Pads::start(el.create_proxy());
    let mut inp = Input::new(1280, 720);
    inp.luck = {
        use std::hash::{BuildHasher, Hasher};
        std::hash::RandomState::new().build_hasher().finish()
    };
    if pads::on_deck() {
        inp.device = Device::Deck
    }
    let now = Instant::now();
    let updater = if smoke.is_some() { update::Updater::none() } else { update::Updater::new(&data_dir()) };
    let mut g = Game::new(store);
    g.view.ahead = true;
    if sys_locale::get_locales().next().is_some_and(|l| l.to_lowercase().starts_with("pl")) {
        g.speaks = sim::lang::Lang::Polish
    }
    if smoke.is_none() {
        g.note_version()
    }
    let mut app = App {
        updater,
        g,
        inp,
        win: None,
        screen: None,
        speaker: speaker::Speaker::new(),
        pads,
        board: false,
        last: now,
        looked: None,
        poke: true,
        hash: 0,
        hidden: false,
        dirty: true,
        full: false,
        alt: false,
        cursor: true,
        swipe: 0.0,
        smoke: smoke.map(|s| Smoke {
            until: now + Duration::from_secs_f32(s),
            start: now,
            ticks: 0,
            shown: 0,
            busy: Duration::ZERO,
        }),
        cpu: a.iter().any(|s| s == "--cpu") || std::env::var_os("WICKMERE_CPU").is_some(),
    };
    if let Err(e) = el.run_app(&mut app) {
        eprintln!("{e}");
        std::process::exit(1)
    }
    if app.g.restart {
        app.updater.restart()
    }
}
