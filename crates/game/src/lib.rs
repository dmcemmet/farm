//! Presentation and interface of *Lanterns of Wickmere*, free of any window, GPU or OS code.
//! Feed it an [`input::Input`], get back a [`art::draw::Frame`] and a list of sounds.
mod air;
pub mod audio;
pub mod chart;
pub mod dress;
pub mod hud;
pub mod input;
pub mod layout;
pub mod menus;
pub mod names;
pub mod pace;
pub mod settings;
pub mod title;
pub mod ui;
pub mod update;
pub mod view;

use art::draw::*;
use hud::*;
use input::*;
use menus::*;
use settings::*;
use sim::*;
use std::collections::VecDeque;
use ui::*;
pub use update::{Ask, Update, Updates};
use view::Mark;

/// Fixed simulation step.
pub const STEP: f32 = 1.0 / 60.0;

/// The title page or the farm.
#[derive(Clone, Debug, PartialEq)]
pub enum Screen {
    Title(title::Page),
    Play,
}

/// How soon the shell needs to come back.
#[derive(Copy, Clone, Debug, PartialEq)]
pub enum Pace {
    Fps(u32),
    /** Nothing changes until there is input. */
    Idle,
}

/// The whole game without a window: give it an `Input`, and get a `Frame` and sounds. docs/ARCHITECTURE.md follows one
/// frame through it.
pub struct Game {
    pub updates: Updates,
    /// The button in the hint on screen.
    pub shown: Option<&'static str>,
    /// Quit, then start again.
    pub restart: bool,
    pub screen: Screen,
    /// Only watching a scene: nothing is saved, and it goes back to the list.
    pub reel: bool,
    /// Only practising: nothing is saved, and the way out of the mine leads back to the list.
    pub drill: bool,
    pub w: World,
    pub view: view::View,
    pub atlas: Atlas,
    pub frame: Frame,
    pub focus: Focus,
    pub menu: Option<Menu>,
    pub mem: Mem,
    pub talk: Option<Talk>,
    /// Words still to be shown after these.
    pub queue: VecDeque<Talk>,
    /// Menus to open once nobody is talking.
    pub later: VecDeque<Menu>,
    pub toasts: Vec<Toast>,
    pub gots: Vec<Got>,
    pub banner: Option<Banner>,
    banners: VecDeque<Banner>,
    /// Jobs just finished, shown one at a time.
    pub cards: VecDeque<hud::Card>,
    pub settings: Settings,
    /// The language of the computer, as far as the shell can tell.
    pub speaks: sim::lang::Lang,
    pub store: Box<dyn Store>,
    pub sounds: Vec<&'static str>,
    pub quit: bool,
    pub slot: usize,
    pub spell: usize,
    /// Seconds of rumble requested this frame.
    pub rumble: f32,
    pub title: title::TitleMem,
    clock: f32,
    world_t: f32,
    /// Where everybody was a step ago.
    was: Vec<(f32, f32)>,
    /// Seconds since anything was pressed.
    rest: f32,
    /// Show every picture, even one the same as the last.
    pub steady: bool,
    acc: f32,
    idle: f32,
    fade: f32,
    bars: f32,
    /// How far the clock has slid out of the way of the player, 0 to 1.
    tuck: f32,
    path: Vec<(i32, i32)>,
    /// What to do at the end of it.
    errand: Option<Errand>,
    /// The pointer says where to act, and how long since it last moved.
    pointing: bool,
    rested: f32,
    /// Where a stick has taken the pointer, in physical pixels. It goes away when you walk on.
    pub hand: Option<(f32, f32)>,
    /// The tile the button went down on, until the pointer leaves it.
    pressed_at: Option<(i32, i32)>,
    held_use: bool,
    held_pick: bool,
    /// Seconds since the last save.
    since: f32,
    walking: bool,
    walk_toggle: bool,
    pace: Pace,
    pub scale: i32,
    /// The same for the interface.
    pub ui_scale: i32,
    /// The pointer, in the world's pixels.
    spot: Option<(i32, i32)>,
    screen_px: (i32, i32),
    last_map: Option<MapId>,
}

/// How far you walk of your own accord to get at what was clicked on, in tiles.
const STROLL: i32 = 8;
#[derive(Clone, Copy)]
enum Job {
    Use,
    Talk,
}
/// Something clicked on from too far away, to be done on getting there.
struct Errand {
    at: (i32, i32),
    job: Job,
    who: Option<usize>,
}
fn tile(a: (f32, f32)) -> (i32, i32) {
    ((a.0 / 16.0).floor() as i32, (a.1 / 16.0).floor() as i32)
}

impl Game {
    /// Starts at the title page, with the settings from last time.
    pub fn new(store: Box<dyn Store>) -> Game {
        let settings: Settings = store.read("settings").and_then(|s| ron::from_str(&s).ok()).unwrap_or_default();
        let mut g = Game {
            updates: Updates::default(),
            shown: None,
            restart: false,
            screen: Screen::Title(title::Page::Main),
            reel: false,
            drill: false,
            w: title::backdrop(),
            view: Default::default(),
            atlas: Atlas::new(),
            frame: Frame::default(),
            focus: Default::default(),
            menu: None,
            mem: Mem::default(),
            talk: None,
            queue: VecDeque::new(),
            later: VecDeque::new(),
            toasts: vec![],
            gots: vec![],
            banner: None,
            banners: VecDeque::new(),
            cards: VecDeque::new(),
            settings,
            speaks: sim::lang::now(),
            store,
            sounds: vec![],
            quit: false,
            slot: 0,
            spell: 0,
            rumble: 0.0,
            title: Default::default(),
            clock: 0.0,
            world_t: 0.0,
            was: vec![],
            rest: 0.0,
            steady: false,
            acc: 0.0,
            idle: 9.0,
            fade: 1.0,
            bars: 0.0,
            tuck: 0.0,
            path: vec![],
            errand: None,
            pointing: false,
            rested: 9.0,
            hand: None,
            pressed_at: None,
            held_use: false,
            held_pick: false,
            since: 0.0,
            walking: false,
            walk_toggle: false,
            pace: Pace::Fps(60),
            scale: 3,
            ui_scale: 3,
            spot: None,
            screen_px: (1280, 720),
            last_map: None,
        };
        g.title.refresh(g.store.as_ref());
        g
    }

    /// Begin a brand-new farm.
    pub fn start(&mut self, w: World, slot: usize) {
        self.w = w;
        self.slot = slot;
        self.enter();
        if !self.w.flag("arrived") {
            self.w.start_event("arrival");
            // it opens on the farm, out of the dark, and not with a glimpse of the house you start in
            if let Some(s) = &mut self.w.scene {
                (s.fade, s.fade_to) = (1.0, 1.0)
            }
        }
    }
    fn enter(&mut self) {
        self.screen = Screen::Play;
        self.view = self.view.fresh();
        self.menu = None;
        self.talk = None;
        self.queue.clear();
        self.later.clear();
        self.toasts.clear();
        self.gots.clear();
        self.banner = None;
        self.banners.clear();
        self.cards.clear();
        self.focus.reset();
        self.fade = 1.0;
        self.path.clear();
        self.last_map = None;
        self.w.ev.clear();
    }
    /// Opens a save, or its backup if the save can't be read. False if neither can.
    pub fn load(&mut self, slot: usize) -> bool {
        let n = format!("save{slot}");
        let w = self
            .store
            .read(&n)
            .and_then(|s| World::load(&s).ok())
            .or_else(|| self.store.backup(&n).and_then(|s| World::load(&s).ok()));
        let Some(w) = w else { return false };
        self.w = w;
        self.slot = slot;
        self.enter();
        self.spell = self.w.stat("spell") as usize;
        for (who, mood, text) in std::mem::take(&mut self.w.unread) {
            if who.is_none() && mood == "note" {
                self.later.push_back(Menu::Note(text))
            } else {
                self.queue.push_back(Talk { who, mood, text, ..Default::default() })
            }
        }
        true
    }
    /// Save everything as it stands, down to the line somebody is in the middle of. At `dawn` a second copy is put by.
    pub fn keep(&mut self, dawn: bool) {
        if !matches!(self.screen, Screen::Play) || self.reel || self.drill {
            return;
        }
        // what you had hold of in the bag goes back in it
        if let Some(h) = self.mem.hand.take() {
            self.w.put_back(h)
        }
        self.mem.plan.let_go(&mut self.w);
        self.w.stats.insert("spell".into(), self.spell as u32);
        let said = self.talk.iter().filter(|t| !t.chat && !t.scene).chain(&self.queue);
        let said = said.map(|t| (t.who.clone(), t.mood.clone(), t.text.clone()));
        let notes = self.menu.iter().chain(&self.later).filter_map(|m| match m {
            Menu::Note(s) => Some((None, "note".to_string(), s.clone())),
            _ => None,
        });
        self.w.unread = said.chain(notes).collect();
        self.since = 0.0;
        self.save();
        if dawn {
            if let Ok(s) = self.w.save() {
                self.store.spare(&format!("save{}", self.slot), &s)
            }
        }
        self.w.unread.clear()
    }
    /// The window is going away, or something else has come in front of it.
    pub fn leave(&mut self) {
        if self.since > 5.0 {
            self.keep(false)
        }
    }
    pub fn save(&mut self) {
        let r = self.w.save().and_then(|s| self.store.write(&format!("save{}", self.slot), &s));
        if let Err(e) = r {
            self.toast(format!("Couldn't save: {e}"))
        }
    }
    pub fn save_settings(&mut self) {
        if let Ok(s) = ron::to_string(&self.settings) {
            let _ = self.store.write("settings", &s);
        }
    }
    pub fn toast(&mut self, s: String) {
        if self.toasts.iter().any(|t| t.text == s && t.t < 2.0) {
            return;
        }
        self.toasts.push(Toast { text: s, t: 0.0 })
    }

    /// Track to play, by name.
    pub fn track(&self) -> &'static str {
        if let Screen::Title(_) = self.screen {
            return "title";
        }
        let w = &self.w;
        if let Some(s) = &w.scene {
            match s.music.as_deref() {
                Some("lantern") => return "lantern",
                Some("wedding") => return "wedding",
                Some("hunt") => return "hunt",
                Some("reckoning") => return "reckoning",
                Some("none") => return "",
                _ => {}
            }
            if s.night {
                return "night";
            }
        }
        if w.fest.is_some() {
            return "festival";
        }
        if w.p.map == MapId::Mine {
            return if w.mine.as_ref().is_some_and(|m| m.mons.iter().any(|b| b.looms((w.p.x, w.p.y)))) {
                if w.mine.as_ref().is_some_and(|m| m.kind == sim::mine::FloorKind::Under) {
                    "hunt"
                } else {
                    "boss"
                }
            } else if w.mine.as_ref().is_some_and(|m| m.map.biome >= 3) {
                "deep"
            } else {
                "mine"
            };
        }
        if w.p.map == MapId::Void {
            return "deep";
        }
        if w.p.map == MapId::Inn {
            return if w.inn_party() { "party" } else { "inn" };
        }
        if w.min > 1200.0 {
            return "night";
        }
        if w.raining() {
            return "rain";
        }
        ["spring", "summer", "fall", "winter"][w.season()]
    }
    /// A name is being typed, so letters are letters.
    pub fn typing(&self) -> bool {
        self.screen == Screen::Title(title::Page::Create)
    }
    pub fn pace(&self) -> Pace {
        self.pace
    }
    pub fn blocked(&self) -> bool {
        self.menu.is_some() || self.talk.is_some()
    }

    /// A stick that moves the pointer. In menus it scrolls instead, and the highlight does the pointing.
    fn steer(&mut self, inp: &mut Input) {
        let (x, y) = inp.point;
        let far = (x * x + y * y).sqrt();
        let out = matches!(self.screen, Screen::Play) && !self.blocked() && self.w.scene.is_none();
        if !out && y.abs() > 0.3 {
            inp.scroll += y * inp.dt * 14.0
        }
        let pushed = out && far > 0.25;
        let walks = inp.dir() != (0.0, 0.0);
        if self.hand.is_some() && (!out || walks && !pushed || inp.pointer_moved || !inp.device.pad()) {
            self.hand = None;
            self.pointing = inp.pointer_moved;
            self.focus.mouse = inp.pointer_moved
        }
        if pushed && !inp.pointer_moved {
            let (w, h) = (inp.screen.0 as f32, inp.screen.1 as f32);
            // it sets out from the farmer, slowly for a light touch
            let at = self.hand.unwrap_or_else(|| {
                let p = self.view.world_to_screen(&self.frame, self.w.p.x, self.w.p.y - 8.0);
                ((p.0 * self.scale) as f32, (p.1 * self.scale) as f32)
            });
            let k = h * 0.9 * far.min(1.0) * inp.dt;
            self.hand = Some(((at.0 + x * k).clamp(0.0, w - 1.0), (at.1 + y * k).clamp(0.0, h - 1.0)));
            inp.pointer_moved = true
        }
        if let Some(p) = self.hand {
            inp.pointer = Some(p)
        }
    }

    /// Advance and draw. The result stays available as `self.frame`.
    pub fn update(&mut self, inp: &Input) {
        sim::lang::set(
            match self.settings.lang {
                1 => sim::lang::Lang::English,
                2 => sim::lang::Lang::Polish,
                _ => self.speaks,
            },
            // your own answer, or in older games what the settings say
            match self.screen {
                Screen::Title(_) => self.title.avatar.she(),
                _ => self.w.p.avatar.she(),
            }
            .unwrap_or(self.settings.she),
        );
        let mut inp = inp.clone();
        inp.device = self.settings.device(inp.device);
        inp.layout = self.settings.layout();
        let (sw, sh) = (inp.screen.0.max(320), inp.screen.1.max(180));
        if inp.pinch.abs() > 0.0 {
            self.title.pinch += inp.pinch;
            if self.title.pinch.abs() > 0.35 {
                let d = self.title.pinch.signum() as i8;
                self.title.pinch = 0.0;
                self.zoom(d)
            }
        }
        if inp.hit(Act::ZoomIn) {
            self.zoom(1)
        }
        if inp.hit(Act::ZoomOut) {
            self.zoom(-1)
        }
        self.screen_px = (sw, sh);
        (self.scale, self.ui_scale) = self.settings.scales((sw, sh));
        let fits = |k: i32| ((sw + k - 1) / k, (sh + k - 1) / k);
        let ((ww, wh), (vw, vh)) = (fits(self.scale), fits(self.ui_scale));
        self.atlas.maintain();
        self.frame.clear(ww, wh);
        (self.frame.scale, self.frame.ui_scale) = (self.scale, self.ui_scale);
        (self.frame.uw, self.frame.uh) = (vw, vh);
        self.steer(&mut inp);
        let under = |k: i32| inp.pointer.map(|p| ((p.0 / k as f32) as i32, (p.1 / k as f32) as i32));
        let ptr = under(self.ui_scale);
        self.spot = under(self.scale);
        self.clock += inp.dt;
        self.since += inp.dt;
        self.rumble = 0.0;
        self.idle = if inp.active() || inp.down != 0 || inp.stick.0.abs() + inp.stick.1.abs() > 0.2 || self.hand.is_some() {
            0.0
        } else {
            self.idle + inp.dt
        };
        self.focus.begin(&inp, ptr, &mut self.sounds);
        if !self.blocked() && matches!(self.screen, Screen::Play) {
            self.sounds.retain(|s| *s != "ui_move")
        }
        if matches!(self.screen, Screen::Title(_)) {
            title::run(self, &inp, ptr)
        } else if self.reel && (self.w.scene.is_none() && self.talk.is_none() || inp.hit(Act::Menu) || inp.hit(Act::Back)) {
            // the same press would close the list as well, so it only shows from the next picture on
            self.stop_watching()
        } else if self.drill && self.w.p.map != sim::MapId::Mine && self.w.scene.is_none() && self.talk.is_none() {
            self.stop_watching();
            self.screen = Screen::Title(title::Page::Drill)
        } else {
            self.play(&inp, ptr)
        }
        self.fade = (self.fade - inp.dt * 3.0).max(0.0);
        let scene_fade = if let Screen::Play = self.screen { self.w.scene.as_ref().map_or(0.0, |s| s.fade) } else { 0.0 };
        let f = ((self.fade.max(scene_fade) * 12.0).round() / 12.0).clamp(0.0, 1.0);
        if f > 0.0 {
            let q = quad(self.atlas.white, 0, 0).size(vw, vh).flat(((f * 255.0) as u32) << 24 | 0x120c1c);
            if scene_fade > self.fade {
                let n = self.title.ui_from.min(self.frame.ui.len());
                self.frame.ui.insert(n, q)
            } else {
                self.frame.ui.push(q)
            }
        }
        if let Some(p) = self.hand {
            let s = self.atlas.get(key("hand", &[]), art::keys::pointer);
            let k = self.ui_scale as f32;
            self.frame.ui.push(quad(s, (p.0 / k) as i32, (p.1 / k) as i32))
        }
        // story scenes are watched through a wider, lower window
        let on = matches!(self.screen, Screen::Play) && self.w.scene.is_some();
        self.bars = (self.bars + if on { inp.dt } else { -inp.dt } * 3.0).clamp(0.0, 1.0);
        if self.bars > 0.0 {
            let h = (self.bars * vh as f32 * 0.07) as i32;
            for y in [0, vh - h] {
                self.frame.ui.insert(0, quad(self.atlas.white, 0, y).size(vw, h).flat(0xff14100e))
            }
        }
        self.set_pace(&inp);
    }
    fn zoom(&mut self, d: i8) {
        let (lo, hi) = zooms(self.screen_px);
        self.settings.zoom = (self.settings.zoom.clamp(lo, hi) + d).clamp(lo, hi);
        self.save_settings();
        self.view.reset()
    }

    /// Decides how often to draw: see Pace and Power in docs/ARCHITECTURE.md.
    fn set_pace(&mut self, inp: &Input) {
        let play = matches!(self.screen, Screen::Play);
        self.rest = if inp.active() || inp.down != 0 { 0.0 } else { self.rest + inp.dt };
        // with power to spare every picture is drawn and shown, so nothing on screen ever changes its rhythm
        self.steady = inp.focused
            && match self.settings.power {
                0 => self.menu.is_none() || self.rest < 2.0,
                1 => true,
                _ => false,
            };
        let w = &self.w;
        let fast = self.steady
            || self.fade > 0.0
            || play
                && !self.blocked()
                && (w.p.moving
                    || w.p.act.is_some()
                    || w.p.z > 0.0
                    || w.fishing.is_some()
                    || self.view.busy
                    || w.scene.is_some()
                    || w.p.map == MapId::Mine
                    || !self.path.is_empty()
                    || self.banner.is_some())
            || self
                .talk
                .as_ref()
                .is_some_and(|t| t.shown < t.text.chars().count() as f32 && t.shown < 9000.0 && self.settings.text < 2)
            || inp.active()
            || inp.down != 0;
        let full = match self.settings.power {
            2 => 40,
            3 => 30,
            _ => pace::rate(inp.hz).round() as u32,
        };
        let calm = match self.settings.power {
            1 => 30,
            3 => 10,
            _ => 15,
        };
        self.pace = if !inp.focused {
            if play && !self.blocked() {
                Pace::Fps(8)
            } else {
                Pace::Idle
            }
        } else if fast {
            Pace::Fps(full)
        } else if self.menu.is_some() && self.focus.mouse {
            Pace::Fps(4)
        } else if self.blocked() {
            Pace::Fps(6)
        } else if self.view.stir {
            Pace::Fps(calm.max(30).min(full))
        } else {
            Pace::Fps(calm)
        };
    }

    /// One update of the farm: buttons, the simulation, the camera, and everything drawn on top.
    fn play(&mut self, inp: &Input, ptr: Option<(i32, i32)>) {
        let blocked = self.blocked();
        let (vw, vh) = (self.frame.uw, self.frame.uh);
        if !blocked && self.w.scene.is_none() {
            self.shortcuts(inp, ptr)
        }
        let mut aim = None;
        let mut hint = None;
        if !blocked && !self.blocked() {
            // walking on the keys doesn't take the pointer's word away; working on them does, once it has lain still
            self.rested = if inp.pointer_moved { 0.0 } else { self.rested + inp.dt };
            if inp.pointer_moved || inp.left_pressed || inp.right_pressed {
                self.pointing = true
            } else if inp.hit(Act::Use) && self.rested > 1.0 && self.hand.is_none() {
                self.pointing = false
            }
            if self.pointing {
                aim = self.spot.map(|p| self.view.screen_to_world(&self.frame, p.0, p.1))
            }
            let c = self.control(inp, ptr, aim);
            self.advance(inp.dt, c)
        }
        self.scene_line();
        // the press that opened a window must not also act inside it
        let spent;
        let inp = if !blocked && self.blocked() {
            spent = Input { pressed: 0, left_pressed: false, right_pressed: false, ..inp.clone() };
            &spent
        } else {
            inp
        };
        let v = &mut self.view;
        v.tick(inp.dt, &self.w);
        self.notices(inp.dt);

        // the world
        let show = !self.blocked() && self.w.scene.is_none() && self.w.fishing.is_none();
        let target = if show {
            let near = self.near_aim(aim);
            let t = self.w.reach_tile(near);
            hint = self.w.hint(t).map(|h| (h, self.hint_button(inp, near, t)));
            let t = self.w.work_tile(aim);
            let over = aim.map(tile).filter(|t| self.clickable(*t));
            if self.w.plan_in_hand().is_some() {
                None
            } else if self.w.placing() && over.is_none_or(|o| o == t || self.w.hint(o).is_none()) {
                Some((t, Mark::Place))
            } else if let Some(o) = over {
                Some((o, Mark::Hover))
            } else {
                // and, faintly, the tile a hoe or a can would work on
                self.w.tends(t).then_some((t, Mark::Tend))
            }
        } else {
            None
        };
        self.view.lay_out(&self.w, aim.filter(|_| show));
        if let Some(l) = self.view.lay.as_ref().filter(|_| show) {
            hint = Some(match l.ok {
                Ok(()) => ("Build It Here".into(), inp.icon(Act::Use)),
                Err(e) => (e.into(), ""),
            })
        }
        self.shown = hint.as_ref().map(|h| h.1);
        // animation time only advances in visible steps, which is what lets still frames be skipped
        let t = (self.clock * 16.0).floor() / 16.0;
        // behind a menu the world holds its breath, so an open bag costs next to nothing
        if self.menu.is_none() {
            self.world_t = t;
            self.view.now = self.clock
        }
        self.view.smooth = self.steady;
        self.view.gaze = (self.menu == Some(Menu::Of(Ui::Arrange))).then(|| self.mem.plan.gaze(&self.w));
        let ahead = self.lean();
        self.view.draw(&self.w, &mut self.atlas, &mut self.frame, self.world_t, inp.dt, target);
        self.unlean(ahead);
        if !self.settings.shake {
            self.view.shake = 0.0
        }
        self.mem.plan.eye = self.view.world_to_screen(&self.frame, 0.0, 0.0);
        let at = self.view.world_to_ui(&self.frame, self.w.p.x, self.w.p.y - 16.0);
        // rooms are drawn right up to the corner, so the clock moves up when somebody walks under it
        let under = self.menu.is_none() && at.0 > vw - 145 && at.1 < 84;
        self.tuck = (self.tuck + if under { inp.dt } else { -inp.dt } * 5.0).clamp(0.0, 1.0);
        let float = self.w.fishing.as_ref().map_or(at, |f| self.view.world_to_ui(&self.frame, f.bob.0, f.bob.1));
        self.title.ui_from = self.frame.ui.len();

        let words: Vec<((i32, i32), String)> = self
            .w
            .bubbles
            .iter()
            .map(|b| {
                let n = &self.w.npcs[b.npc];
                (self.view.world_to_ui(&self.frame, n.x, n.y - 50.0), b.text.clone())
            })
            .collect();
        let mut picked = None;
        let (mut menu, mut talk) = (self.menu.take(), self.talk.take());
        let mut done = None;
        let mut out = Out::Stay;
        {
            let mut cx = Cx {
                atlas: &mut self.atlas,
                f: &mut self.frame,
                inp,
                focus: &mut self.focus,
                ptr,
                sfx: &mut self.sounds,
                t,
                tip: None,
                grids: vec![],
                tip_grid: None,
            };
            let tabs = matches!(menu, Some(Menu::Bag(_)));
            if self.w.scene.is_none() && menu.is_none() {
                for (at, s) in &words {
                    hud::bubble(&mut cx, at.0, at.1, s)
                }
            }
            if self.w.scene.is_none() && menu != Some(Menu::Of(Ui::Arrange)) {
                picked = hud::draw(
                    &mut cx,
                    &self.w,
                    &self.gots,
                    self.banner.as_ref(),
                    self.cards.front().filter(|_| self.menu.is_none()),
                    hint.as_ref().map(|h| (h.0.as_str(), h.1)),
                    self.spell,
                    self.idle,
                    if tabs { 120 } else { (self.tuck * 60.0) as i32 },
                    talk.is_some(),
                );
            }
            if let Some(f) = &self.w.fishing {
                hud::fishing(&mut cx, &self.w, f, at, float)
            }
            if let Some(m) = &menu {
                let moving = *m == Menu::Of(Ui::Arrange);
                if !matches!(m, Menu::Note(_)) && !moving {
                    cx.fill(r(0, 0, vw, vh), 0x60140c20)
                }
                out = menus::run(&mut cx, &mut self.w, m, &mut self.mem, &mut self.settings, &mut self.updates)
            } else if let Some(k) = &mut talk {
                done = hud::talk(&mut cx, &self.w, k, self.settings.text)
            }
            // above a counter or a chest; the pages of the bag need the room, and messages wait for them
            if self.w.scene.is_none() && !tabs {
                hud::toasts(&mut cx, &self.w, &self.toasts)
            }
            cx.draw_tip();
        }
        if menu.is_none() && talk.is_none() {
            if let Some(i) = picked {
                self.w.p.sel = i
            }
        }
        match out {
            Out::Stay => {}
            Out::Close => {
                if menu == Some(Menu::Of(Ui::DaySummary)) {
                    self.fade = 0.6
                }
                menu = None;
                self.focus.reset();
                self.sounds.push("ui_move")
            }
            Out::Go(m) => {
                menu = Some(m);
                self.focus.reset()
            }
            Out::Save => self.save_settings(),
            Out::Title => {
                self.keep(false);
                menu = None;
                self.show_title()
            }
            Out::Quit => {
                self.keep(false);
                self.quit = true
            }
            Out::Restart => {
                self.keep(false);
                self.restart = true;
                self.quit = true
            }
        }
        if let Some(c) = done {
            let (scene, chat) = talk.as_ref().map_or((false, false), |t| (t.scene, t.chat));
            talk = None;
            self.focus.reset();
            if chat {
                self.w.chat_advance(c)
            }
            if scene {
                self.w.scene_advance(if c == usize::MAX { 0 } else { c })
            }
        }
        self.menu = menu;
        self.talk = talk;
        self.events();
        if self.menu.is_none() && self.talk.is_none() {
            if let Some(t) = self.queue.pop_front() {
                self.talk = Some(t);
                self.focus.reset()
            } else if let Some(m) = self.later.pop_front() {
                self.open(m)
            }
        }
    }
    /// Buttons that open a screen, and the row of slots along the bottom.
    fn shortcuts(&mut self, inp: &Input, ptr: Option<(i32, i32)>) {
        let open = if inp.hit(Act::Menu) {
            Some(Tab::Items)
        } else if inp.hit(Act::Map) {
            Some(Tab::Map)
        } else if inp.hit(Act::Journal) {
            Some(Tab::Journal)
        } else if inp.hit(Act::Craft) {
            Some(Tab::Craft)
        } else if inp.hit(Act::Back) && !inp.hit(Act::Jump) {
            Some(Tab::System)
        } else {
            None
        };
        if let Some(t) = open {
            if self.w.fishing.is_none() && self.w.p.act.is_none() {
                self.open(Menu::Bag(t));
                self.sounds.push("ui_ok")
            }
        } else {
            self.hotbar(inp, ptr)
        }
    }
    /// Run the simulation up to now in fixed steps. A press counts in the first of them only.
    fn advance(&mut self, dt: f32, c: Control) {
        self.acc = (self.acc + dt).min(0.25);
        let mut first = true;
        while self.acc >= STEP - 1e-4 {
            self.acc -= STEP;
            let mut c2 = c;
            if !first {
                c2.use_pressed = false;
                c2.interact = false;
                c2.jump = false;
                c2.spell = None
            }
            self.follow(&mut c2);
            self.was = self.movers().map(|m| (*m.0, *m.1)).collect();
            self.w.tick(STEP, &c2);
            first = false;
            self.events();
            if self.blocked() {
                self.acc = 0.0;
                break;
            }
        }
        if first {
            self.carry(&c)
        }
    }
    /// Everything that walks, in an order that only changes when somebody comes or goes.
    fn movers(&mut self) -> impl Iterator<Item = (&mut f32, &mut f32)> {
        let w = &mut self.w;
        let mons = w.mine.iter_mut().flat_map(|m| m.mons.iter_mut());
        std::iter::once((&mut w.p.x, &mut w.p.y))
            .chain(w.npcs.iter_mut().map(|n| (&mut n.x, &mut n.y)))
            .chain(w.animals.iter_mut().map(|a| (&mut a.x, &mut a.y)))
            .chain(mons.map(|m| (&mut m.x, &mut m.y)))
    }
    /// The world moves sixty times a second, and not every display does. Between two steps, everybody is drawn a
    /// little further along the way they are going. Gives back where they really are.
    fn lean(&mut self) -> Vec<(f32, f32)> {
        let k = self.acc / STEP;
        let was = std::mem::take(&mut self.was);
        let mut real = vec![];
        if k > 0.02 && self.movers().count() == was.len() {
            for (m, b) in self.movers().zip(&was) {
                let (x, y) = (*m.0, *m.1);
                real.push((x, y));
                let d = (x - b.0, y - b.1);
                // further than anybody walks in a step: they were put there
                if d.0.abs() + d.1.abs() < 9.0 {
                    (*m.0, *m.1) = (x + d.0 * k, y + d.1 * k)
                }
            }
        }
        self.was = was;
        real
    }
    fn unlean(&mut self, real: Vec<(f32, f32)>) {
        for (m, r) in self.movers().zip(real) {
            (*m.0, *m.1) = r
        }
    }
    /// Age the messages along the edges of the screen.
    fn notices(&mut self, dt: f32) {
        if !matches!(self.menu, Some(Menu::Bag(_))) {
            for t in &mut self.toasts {
                t.t += dt
            }
        }
        self.toasts.retain(|t| t.t < 3.2 + t.text.len() as f32 * 0.03);
        for t in &mut self.gots {
            t.t += dt
        }
        self.gots.retain(|t| t.t < 2.6);
        // a finished job waits until there is somebody to look at it, and the journal says it all
        if matches!(self.menu, Some(Menu::Bag(Tab::Journal))) {
            self.cards.clear()
        } else if self.w.scene.is_none() && self.talk.is_none() && self.menu.is_none() {
            if let Some(c) = self.cards.front_mut() {
                c.t += dt;
                if c.t > hud::CARD {
                    self.cards.pop_front();
                }
            }
        }
        if let Some(b) = &mut self.banner {
            b.t += dt;
            if b.t > 3.0 {
                self.banner = None
            }
        }
        if self.banner.is_none() {
            self.banner = self.banners.pop_front()
        }
    }
    /// Put one scene on, in a world made up for it.
    pub fn watch(&mut self, id: &str) {
        self.w = sim::reel::stage(id);
        self.enter();
        self.reel = true
    }
    /// Try out one of the things in `sim::drill`.
    pub fn drill(&mut self, k: usize, kit: usize) {
        self.w = sim::drill::drill(k, kit, 7 + (self.clock * 1000.0) as u64 % 9973);
        self.enter();
        self.drill = true
    }
    fn stop_watching(&mut self) {
        self.reel = false;
        (self.talk, self.menu, self.banner) = (None, None, None);
        self.queue.clear();
        self.later.clear();
        self.toasts.clear();
        self.gots.clear();
        self.banners.clear();
        self.cards.clear();
        self.show_title();
        self.screen = Screen::Title(title::Page::Scenes)
    }
    fn show_title(&mut self) {
        self.drill = false;
        self.screen = Screen::Title(title::Page::Main);
        self.w = title::backdrop();
        self.view = self.view.fresh();
        self.fade = 1.0;
        self.title.refresh(self.store.as_ref());
        self.focus.reset()
    }
    pub fn open(&mut self, m: Menu) {
        self.menu = Some(m);
        self.mem = Mem::default();
        self.focus.reset();
        self.path.clear()
    }

    fn scene_line(&mut self) {
        if self.talk.is_some() {
            return;
        }
        let chat = self.w.chat.as_ref().and_then(|c| c.line.clone());
        let (chat, l) = match (chat, self.w.scene.as_ref().and_then(|s| s.line.clone())) {
            (Some(l), _) => (true, l),
            (_, Some(l)) => (false, l),
            _ => return,
        };
        self.talk = Some(Talk {
            who: l.who,
            mood: l.mood,
            text: l.text,
            choices: l.choices.into_iter().map(|c| c.0).collect(),
            scene: !chat,
            chat,
            ..Default::default()
        });
        self.focus.reset();
    }

    fn hotbar(&mut self, inp: &Input, _ptr: Option<(i32, i32)>) {
        if self.w.p.act.is_some() || self.w.fishing.is_some() {
            return;
        }
        let old = self.w.p.sel;
        for i in 0..HOTBAR {
            if inp.hit(Act::slot(i)) {
                self.w.p.sel = i
            }
        }
        let mut d = inp.hit(Act::HotNext) as i32 - inp.hit(Act::HotPrev) as i32;
        self.title.scroll += inp.scroll;
        if self.title.scroll.abs() >= 1.0 {
            d += self.title.scroll.trunc() as i32;
            self.title.scroll = self.title.scroll.fract()
        }
        self.w.p.sel = (self.w.p.sel as i32 + d).rem_euclid(HOTBAR as i32) as usize;
        if old != self.w.p.sel {
            self.sounds.push("ui_move");
            self.w.p.charge = 0.0;
            self.w.p.armed = false
        }
    }

    /// Translate this frame's input for the simulation.
    fn control(&mut self, inp: &Input, ptr: Option<(i32, i32)>, aim: Option<(f32, f32)>) -> Control {
        let v = inp.dir();
        if inp.hit(Act::Walk) && inp.device.pad() {
            self.walk_toggle ^= true
        }
        let over_hotbar = ptr.is_some_and(|p| p.1 > self.frame.uh - 28 && (p.0 - self.frame.uw / 2).abs() < 140);
        let left = inp.left_pressed && !over_hotbar;
        let mut c = Control {
            mx: v.0,
            my: v.1,
            walk: inp.is(Act::Walk) && !inp.device.pad() || self.walk_toggle,
            aim,
            ..Default::default()
        };
        c.interact = inp.hit(Act::Interact) || inp.right_pressed;
        c.jump = inp.hit(Act::Jump);
        c.use_pressed = inp.hit(Act::Use) || left;
        if left {
            self.held_use = true
        }
        if !inp.left_down {
            self.held_use = false;
            self.held_pick = false
        }
        c.use_held = inp.is(Act::Use) || self.held_use;
        c.interact_held = inp.is(Act::Interact) || inp.right_down;
        if inp.hit(Act::Spell) && !self.w.p.spells.is_empty() {
            if inp.is(Act::Walk) {
                self.spell = (self.spell + 1) % self.w.p.spells.len();
                // the stick was held down for this, not to change pace
                if inp.device.pad() {
                    self.walk_toggle ^= true
                }
            } else {
                c.spell = Some(self.spell.min(self.w.p.spells.len() - 1))
            }
        }
        if v != (0.0, 0.0) || c.interact || inp.hit(Act::Use) {
            self.path.clear();
            self.errand = None
        }
        if inp.hit(Act::Interact) && !inp.right_pressed {
            c.aim = self.near_aim(aim)
        }
        // One-button play: a plain click talks, opens and picks up when that is clearly what is under it. A little out
        // of reach, you go there first.
        let on = aim.map(tile);
        if inp.left_pressed || inp.right_pressed {
            self.pressed_at = on
        } else if self.pressed_at != on {
            self.pressed_at = None
        }
        c.quick = self.held_use && self.pressed_at.is_none();
        if let Some(t) = on.filter(|_| self.w.plan_in_hand().is_none() && self.w.fishing.is_none() && self.w.scene.is_none()) {
            let plain = |h: &String| h != "Shake" && h != "Search the Water";
            let fight = self.fighting();
            if left && self.plain(t) {
                self.held_pick = self.w.hint(t).is_some_and(|h| h.starts_with("Harvest"));
                self.held_use = false;
                (c.use_pressed, c.use_held, c.interact) = (false, false, true)
            } else if !self.beside(t) && v == (0.0, 0.0) {
                let who = self.w.npc_near(t);
                let gift = who.is_some() && self.w.p.held().is_some_and(|s| s.giftable());
                let talks = who.is_some() || self.w.hint(t).as_ref().is_some_and(plain);
                let within = self.w.placing() && self.w.place_tile(aim) == t;
                let job = if inp.right_pressed && talks || left && talks && !fight && !gift {
                    Some(Job::Talk)
                } else if left && (gift || !within && self.w.useful(t)) {
                    Some(Job::Use)
                } else if self.held_use && !within && self.w.useful(t) {
                    // the button is still down and the pointer has gone on
                    Some(Job::Use)
                } else if (self.held_pick || inp.right_down) && self.w.ripe_at(t) {
                    Some(Job::Talk)
                } else {
                    None
                };
                let same = self.errand.as_ref().is_some_and(|e| e.at == t);
                match job {
                    Some(job) if !same || left || inp.right_pressed => {
                        let far = if self.settings.click_walk { 999 } else { STROLL as usize + 3 };
                        self.route(t);
                        if self.path.is_empty() || self.path.len() > far {
                            self.path.clear();
                            self.errand = None
                        } else {
                            self.errand = Some(Errand { at: t, job, who })
                        }
                    }
                    None if left && self.settings.click_walk && !fight && !within => {
                        self.errand = None;
                        self.route(t)
                    }
                    _ => {}
                }
                if !self.path.is_empty() {
                    if left && self.errand.is_none() {
                        self.held_use = false
                    }
                    (c.use_pressed, c.use_held, c.interact) = (false, false, false)
                }
            } else if left {
                self.path.clear();
                self.errand = None
            }
        }
        c.interact_held |= self.held_pick;
        if !self.path.is_empty() {
            // on the way there
            (c.use_held, c.interact_held) = (false, false)
        }
        // presses that arrive between simulation steps wait for the next one
        let k = std::mem::take(&mut self.title.carry);
        c.use_pressed |= k.0;
        c.interact |= k.1;
        c.jump |= k.2;
        c
    }
    fn fighting(&self) -> bool {
        self.w.p.held().is_some_and(|s| sim::loot::is_weapon(s.id.key())) && self.w.p.map == MapId::Mine
    }
    /// How many tiles off that is.
    fn away(&self, t: (i32, i32)) -> i32 {
        let me = self.w.p.tile();
        (t.0 - me.0).abs().max((t.1 - me.1).abs())
    }
    /// Whether a click on that tile does something, from here or after a few steps.
    fn clickable(&self, t: (i32, i32)) -> bool {
        self.away(t) <= STROLL
            && !self.fighting()
            && (self.w.npc_near(t).is_some() || self.w.hint(t).is_some_and(|h| h != "Search the Water") || self.w.useful(t))
    }
    /// For the keys, the pointer only counts when it is on something within reach. Lying anywhere else, it is
    /// where you are looking that matters.
    fn near_aim(&self, aim: Option<(f32, f32)>) -> Option<(f32, f32)> {
        aim.filter(|a| {
            let t = tile(*a);
            self.beside(t) && (self.w.hint(t).is_some() || self.w.npc_near(t).is_some())
        })
    }
    fn beside(&self, t: (i32, i32)) -> bool {
        let me = self.w.p.tile();
        (t.0 - me.0).abs() <= 1 && (t.1 - me.1).abs() <= 1
    }
    /// Would a plain click here talk, open or pick up, rather than use what is in hand?
    fn plain(&self, t: (i32, i32)) -> bool {
        let held = |f: &dyn Fn(&sim::Stack) -> bool| self.w.p.held().is_some_and(f);
        let gift = held(&|s| s.giftable()) && self.w.npc_near(t).is_some();
        self.beside(t) && !gift && !self.fighting() && self.w.hint(t).is_some_and(|h| h != "Shake" && h != "Search the Water")
    }
    /// The button that does what the hint says. On a trackpad that is the fewest fingers that will.
    fn hint_button(&self, inp: &Input, aim: Option<(f32, f32)>, t: (i32, i32)) -> &'static str {
        match aim {
            _ if inp.device != Device::Touchpad => inp.icon(Act::Interact),
            None => "E",
            Some(a) if ((a.0 / 16.0).floor() as i32, (a.1 / 16.0).floor() as i32) == t && self.plain(t) => "tap",
            _ => "tap2",
        }
    }
    fn carry(&mut self, c: &Control) {
        self.title.carry = (c.use_pressed, c.interact, c.jump)
    }

    fn route(&mut self, t: (i32, i32)) {
        let m = self.w.map(self.w.p.map);
        let id = self.w.p.map;
        let w = &self.w;
        let block = |x: i32, y: i32| w.tile_blocked(id, x, y, false) || m.at(x, y) == G::Water;
        self.path = sim::npc::astar(m, &block, w.p.tile(), t).unwrap_or_default();
        let solid = block(t.0, t.1);
        if solid && !self.path.is_empty() && self.path.last() == Some(&t) {
            self.path.pop();
        }
    }
    /// Steer along a clicked route.
    fn follow(&mut self, c: &mut Control) {
        let Some(&(x, y)) = self.path.first() else { return };
        if let Some(e) = &mut self.errand {
            // people don't wait where they were clicked on
            if let Some(n) = e.who.and_then(|i| self.w.npcs.get(i)).filter(|n| n.map == self.w.p.map) {
                let now = tile((n.x, n.y - 6.0));
                if now != e.at {
                    e.at = now;
                    self.route(now);
                    return;
                }
            }
            let (at, job) = (e.at, e.job);
            if self.path.len() <= 2 && self.beside(at) {
                self.path.clear();
                self.errand = None;
                self.walking = false;
                c.aim = Some((at.0 as f32 * 16.0 + 8.0, at.1 as f32 * 16.0 + 8.0));
                match job {
                    Job::Talk => c.interact = true,
                    Job::Use => (c.use_pressed, c.use_held, c.quick) = (true, true, true),
                }
                return;
            }
        }
        let (dx, dy) = (x as f32 * 16.0 + 8.0 - self.w.p.x, y as f32 * 16.0 + 11.0 - self.w.p.y);
        if dx.abs() < 2.0 && dy.abs() < 2.5 {
            self.path.remove(0);
            if self.path.is_empty() {
                self.errand = None
            }
            return;
        }
        let l = (dx * dx + dy * dy).sqrt();
        c.mx = dx / l;
        c.my = dy / l;
        // stuck against something that wandered into the way
        if self.walking && !self.w.p.moving && self.w.p.act.is_none() {
            self.title.stuck += STEP;
            if self.title.stuck > 0.6 {
                self.path.clear();
                self.errand = None;
                self.title.stuck = 0.0
            }
        } else {
            self.title.stuck = 0.0
        }
        self.walking = true;
    }

    /// Takes what the simulation says has happened and turns it into sounds, sparks, news and menus.
    fn events(&mut self) {
        let season = self.w.season();
        // time to save, and whether a new day has begun
        let mut due = None;
        for e in std::mem::take(&mut self.w.ev) {
            match e {
                Ev::Sfx(s) => {
                    self.sounds.push(s);
                    if matches!(s, "hurt" | "rockbreak" | "treefall" | "hook" | "bite") && self.settings.rumble {
                        self.rumble = self.rumble.max(if s == "treefall" { 0.3 } else { 0.12 })
                    }
                }
                Ev::Toast(s) => self.toast(s),
                Ev::Finished(title, pay) => self.cards.push_back(hud::Card {
                    head: "Finished!",
                    title,
                    line: if pay { "Collect your reward" } else { "Read about it" },
                    who: None,
                    t: 0.0,
                }),
                Ev::Learned(i) => self.cards.push_back(hud::Card {
                    head: "You've found something out",
                    title: DATA.npcs[i].first.clone(),
                    line: "It's under Neighbours.",
                    who: Some(i),
                    t: 0.0,
                }),
                Ev::Got(s) => {
                    if let Some(g) = self.gots.iter_mut().find(|g| g.s.same(&s) && g.t < 1.8) {
                        g.s.n += s.n;
                        g.t = 0.15
                    } else {
                        self.gots.push(Got { s, t: 0.0 })
                    }
                }
                Ev::Level(s, l) => {
                    let new: Vec<String> = DATA
                        .recipes
                        .iter()
                        .filter(|r| matches!(r.unlock, sim::data::Unlock::Skill(a, b) if a == s && b == l))
                        .map(|r| r.out.def().name.clone())
                        .collect();
                    self.banners.push_back(Banner {
                        title: format!("{} level {l}!", sim::data::SKILLS[s]),
                        sub: if new.is_empty() {
                            "Your hands know a little more.".into()
                        } else {
                            format!("Learned: {}", new.join(", "))
                        },
                        t: 0.0,
                    })
                }
                Ev::Fx(k, m, x, y) => {
                    if m == self.w.p.map {
                        self.view.fx(k, x, y, season)
                    }
                }
                Ev::Bits(x, y, c, n) => self.view.crumbs(x, y, c, n),
                Ev::Arc(a, b) => self.view.arcs.push((a, b, 0.0)),
                Ev::Num(m, x, y, n, crit) => {
                    if m == self.w.p.map {
                        self.view.nums.push(view::Num {
                            x,
                            y,
                            t: 0.0,
                            text: if crit { format!("{n}!") } else { n.to_string() },
                            col: if n < 0 {
                                0xff6060
                            } else if crit {
                                0xffd840
                            } else {
                                0xffffff
                            },
                        })
                    }
                }
                Ev::Shake(v) => {
                    if self.settings.shake {
                        self.view.shake = v
                    }
                }
                Ev::Flash(v) => self.view.flash = v,
                Ev::Say { npc, mood, text } => {
                    self.queue.push_back(Talk { who: Some(DATA.npcs[npc].id.clone()), mood, text, ..Default::default() })
                }
                Ev::Guest(who, text) => self.queue.push_back(Talk { who: Some(who.into()), text, ..Default::default() }),
                // at the museum you read it there and then, and go back to the page
                Ev::Note(s) if matches!(self.menu, Some(Menu::Of(Ui::Museum(_)))) => {
                    let page = self.menu.replace(Menu::Note(s));
                    self.later.extend(page);
                    self.focus.reset()
                }
                Ev::Note(s) => {
                    let back = matches!(self.later.back(), Some(Menu::Of(Ui::Museum(_)))) as usize;
                    self.later.insert(self.later.len() - back, Menu::Note(s))
                }
                Ev::Open(u) => {
                    if u == Ui::DaySummary {
                        due = Some(true);
                        self.fade = 1.0;
                        self.view.reset()
                    }
                    self.later.push_back(Menu::Of(u))
                }
                Ev::Warp => {
                    self.fade = 1.0;
                    self.view.reset();
                    self.path.clear();
                    if self.last_map != Some(self.w.p.map)
                        && self.w.scene.is_none()
                        && self.w.p.map.outdoor()
                        && self.last_map.is_some_and(|m| m.outdoor())
                    {
                        self.toast(self.w.p.map.title().into())
                    }
                    self.last_map = Some(self.w.p.map);
                    // the screen is dark for a moment anyway
                    if self.since > 90.0 && due.is_none() {
                        due = Some(false)
                    }
                }
                Ev::Emote(i, c) => self.view.emotes.push((i, c, 1.4)),
            }
        }
        if let Some(dawn) = due {
            self.keep(dawn)
        }
    }
}
