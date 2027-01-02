//! Everything that stands on the ground: props, trees, crops, and what the player set down.
use super::*;

thread_local! { static BLIGHTS: std::cell::RefCell<HashMap<u64, Vec<(i32, i32)>>> = Default::default(); }

impl View {
    /// Everything that is part of a map: houses, furniture, lamps and fences.
    pub(super) fn props(&mut self, w: &World, c: &mut Dc, season: usize, lit: bool, dusk: bool, t: f32) {
        let id = w.p.map;
        if matches!(id, MapId::Town | MapId::Fen) {
            if let Some(s) = if id == MapId::Fen { w.reed_work() } else { w.current_work() } {
                let (x, y) = s.sign;
                let sp = c.get("notice", &[], art::ruin::notice);
                c.shadow(x * 16 + 8, y * 16 + 13, 14);
                c.cast(sp, x * 16 - 3, y * 16 - 18 + sp.h as i32, false);
                c.push(y * 16 + 12, quad(sp, x * 16 - 3, y * 16 - 17))
            }
        }
        let m = w.map(id);
        let fr = (t * 5.0) as u32 % 4;
        let slow = (t * 1.6) as u32 % 8;
        // she came with the hill
        if let Some((gx, gy)) = w.goat(id) {
            let chew = (t * 2.0) as u32 % 2 == 1;
            let left = (gx + gy) % 2 == 0;
            let s = c.get("bailiff", &[chew as u32], || art::props::bailiff(chew));
            let (x, y) = (gx * 16 + 8, gy * 16 + 14);
            c.shadow(x, y, 20);
            c.cast(s, x - 12, y + 2, left);
            c.push(y, quad(s, x - 12, y - 21).flip(left))
        }
        for p in m.props.iter().chain(w.pegged_out(id)) {
            if p.kind == "plaza" {
                let sp = c.get("plaza", &[season as u32], || art::props::prop("plaza", 0, season, 0, false, ""));
                c.stand(sp, p.x, p.y, p.w, p.h, -31000, 0xffff_ffff);
                continue;
            }
            if !c.near(p.x * 16 - 40, (p.y + p.h) * 16 - 250, p.w * 16 + 80, 260) {
                continue;
            }
            if id == MapId::Farm && w.cleared.contains(&(p.x, p.y)) {
                continue;
            }
            let z = (p.y + p.h) * 16 - if p.h > 1 { 2 } else { 4 };
            let k = p.kind.as_str();
            if p.soft()
                && (w.obj(id, p.x, p.y).is_some()
                    || id == MapId::Farm && (w.soil.contains_key(&(p.x, p.y)) || w.tile_blocked(id, p.x, p.y, false)))
            {
                continue;
            }
            if k == "rail" {
                c.fence_run(p.var as u8, p.x, p.y, z, 0xc8a078)
            }
            match k {
                "oaktree" | "birchtree" | "mapletree" | "bigtree" | "pinetree" | "ancienttree" => {
                    let kind = match k {
                        "pinetree" => 1,
                        "oaktree" => 0,
                        "birchtree" => 2,
                        "mapletree" => 3,
                        _ => sim::farm::wild_tree(m, p.x, p.y, p.var),
                    };
                    self.tree(w, c, p.x + (p.w - 1) / 2, p.y + p.h - 1, kind, 0, season, t);
                    continue;
                }
                // the old orchard: in blossom, in leaf, and then hung with apples
                "appletree" => {
                    self.tree(w, c, p.x, p.y, 10, if season == 2 { 3 } else { 0 }, season, t);
                    continue;
                }
                // the pair on the town pond, who go somewhere warmer in winter
                "duckling" => {
                    if season == 3 {
                        continue;
                    }
                    let u = t * 0.16 + p.var as f32 * 2.4;
                    let left = u.cos() < 0.0;
                    let s = c.get("afloat", &[], || {
                        let mut im = art::critters::animal("duck", 0, false, Dir::Right, 0);
                        let foot = (0..im.h).rev().find(|y| (0..im.w).any(|x| im.on(x, *y))).unwrap_or(0);
                        for y in foot - 3..=foot {
                            for x in 0..im.w {
                                im.set(x, y, 0)
                            }
                        }
                        im
                    });
                    let (x, y) =
                        (p.x * 16 + 8 + (u.sin() * 9.0) as i32, p.y * 16 + 14 + ((t * 1.3 + p.var as f32).sin() * 0.8) as i32);
                    let wake = c.get("wake", &[], || {
                        let mut im = Img::new(18, 5);
                        im.ell(9.0, 2.5, 8.5, 2.2, 0x50ffffff);
                        im
                    });
                    c.push(-27000, quad(wake, x - 9, y - 4));
                    c.push(z, quad(s, x - s.w as i32 / 2, y - s.h as i32 + 4).flip(left));
                    continue;
                }
                "vines" => {
                    let i = p.var as usize % 11;
                    let (stage, kept) = w.row_look(i);
                    let wide = p.w;
                    let sp = c.get("vines", &[wide as u32, stage, kept as u32, season as u32], || {
                        art::props::vines(wide, stage, kept, season)
                    });
                    c.stand(sp, p.x, p.y, p.w, p.h, z, 0xffff_ffff);
                    // the night of the late frost, with a lamp at the foot of every other vine
                    if stage > 1 && w.scene.as_ref().is_some_and(|s| s.id == "hill_frost") && w.flag("frost_lamps") {
                        for k in (0..p.w).step_by(3) {
                            let sp = c.get("handlamp", &[], art::props::handlamp);
                            let (x, y) = ((p.x + k) * 16 + 4, p.y * 16 + 13);
                            c.push(z + 8, quad(sp, x, y));
                            c.light(x + 4, y + 3, 48 + ((t * 3.0) as i32 + k * 5 + p.y) % 4, 0xffb860, 240)
                        }
                    }
                    continue;
                }
                "pasture_animal" => {
                    let kinds = ["cow", "sheep", "goat", "alpaca"];
                    let kd = kinds[p.var as usize % 4];
                    let f = if (slow + p.var) % 8 < 4 { 4 } else { 0 };
                    let left = p.var % 2 == 0;
                    let s =
                        c.get("animal", &[p.var % 4, 0, 0, 2, f], || art::critters::animal(kd, 0, false, Dir::Right, f as u8));
                    let (x, y) = (p.x * 16 + 8, p.y * 16 + 14);
                    c.shadow(x, y, 20);
                    c.cast(s, x - 16, y - 27 + s.h as i32, left);
                    c.push(z, quad(s, x - 16, y - 26).flip(left));
                    continue;
                }
                _ => {}
            }
            let var = match k {
                "farmhouse" => sim::home::house_look(w.p.house, w.home.outside),
                "table" => (p.w * 100 + p.h) as u32 + if id == MapId::Inn && p.var == 1 { 0 } else { p.var % 4 * 10000 },
                "rug" => (p.w * 100 + p.h) as u32,
                "terrace" => p.w as u32,
                "yearrack" => w.hill.wine.len().min(12) as u32,
                "lastrack" => w.flag("hill_shared") as u32,
                "counter" | "doorway" => p.w as u32,
                "hearth" => (p.y > 1) as u32,
                "lantern_tower" => w.flag("lantern_lit") as u32,
                "lodge" => w.flag("vault_done") as u32,
                "tent" | "camp_fire" | "camp_seat" | "camp_line" => w.camp() as u32,
                "bellshrine" => w.bell_taken() as u32,
                "mine_gate" => w.flag("mine_open") as u32,
                "flame_shrine" => ["flame_root", "flame_tide", "flame_ember", "flame_frost"]
                    .iter()
                    .enumerate()
                    .map(|(i, f)| (w.flag(f) as u32) << i)
                    .sum(),
                "exhibit" => p.var | w.on_show(p.var as usize) << 8,
                "trough" => (w.hay > 0) as u32,
                "flowerbed" => p.w as u32 * 1000 + p.var % 7,
                "cavelight" => m.biome,
                "hedge" | "chair" | "armchair" | "grave" | "searock" | "anchor" | "rail" => p.var,
                "bench" => 1,
                "privy" | "washtub" => w.occupied(id, p.x, p.y) as u32,
                _ => p.var % 12,
            };
            if k == "quietbell" && !w.flag("quiet_bell") {
                continue;
            }
            let kh = key(k, &[]) as u32;
            // what has not been mended yet
            let (kept, burning) = if k == "lamppost" && id == MapId::Town { w.street_lamp(p.x, p.y) } else { (false, true) };
            let stage = if kept && k == "lamppost" { 2 } else { w.prop_stage(id, k) as u8 };
            if k == "bandstand" {
                let on = lit && stage == 2;
                let sp = c.get("band", &[stage as u32, season as u32, on as u32], || art::ruin::bandstand(stage, season, on));
                c.stand(sp, p.x, p.y, p.w, p.h, if stage == 0 { -26000 } else { z }, 0xffff_ffff);
                if on {
                    let (x, y) = (p.x * 16 + 40, (p.y + p.h) * 16);
                    for dx in [-17, 19] {
                        c.light(x + dx, y - 51, 58, 0xffc870, 200)
                    }
                }
                continue;
            }
            if stage < 2 && k == "fountain" {
                let sp = c.get("dry", &[stage as u32], || art::ruin::dry(stage));
                c.stand(sp, p.x, p.y, p.w, p.h, z, 0xffff_ffff);
                continue;
            }
            if id == MapId::Farm
                && matches!(k, "flowerbed" | "planter" | "hydrangea")
                && (30..52).contains(&p.x)
                && (12..24).contains(&p.y)
                && w.stage("roof") != sim::works::Stage::Done
            {
                let sp = c.get("withered", &[kh, var, season as u32], || art::ruin::withered(k, var, season));
                c.stand(sp, p.x, p.y, p.w, p.h, z, 0xffff_ffff);
                continue;
            }
            if stage < 2 && matches!(k, "window" | "hearth") {
                let sp = c.get("shabby", &[kh, stage as u32, p.x as u32], || {
                    if k == "window" {
                        art::ruin::boarded(stage, p.x as u32 / 3)
                    } else {
                        art::ruin::cold_hearth(stage)
                    }
                });
                c.stand(sp, p.x, p.y, p.w, p.h, if k == "window" { (p.y + 1) * 16 - 20 } else { z }, 0xffff_ffff);
                continue;
            }
            if stage < 2 && art::build::height(k).is_some() {
                self.unmended(w, c, id, k, var, (p.x, p.y, p.w, p.h), season, lit, dusk);
                continue;
            }
            let lit = if id == MapId::Mine && k == "keeper" { w.flag("quiet_bell") } else { lit && stage == 2 && burning }; // broken lamps stay dark, and so do those nobody has got round to
            if let Some(h) = art::build::height(k) {
                let on = lit && !matches!(k, "coop" | "barn" | "hulk" | "crypt");
                let sp =
                    c.get("bld", &[kh, var, season as u32, on as u32], || art::build::building(k, var, season, on).unwrap().0);
                c.stand(sp, p.x, p.y, p.w, p.h, z, 0xffff_ffff);
                if on {
                    let lights = c.a_lights(k, var, season);
                    let (ox, oy) = (p.x * 16 - 8, (p.y + p.h) * 16 - h);
                    for (lx, ly) in lights {
                        c.light(ox + lx, oy + ly, 30, 0xffc060, if dusk { 150 } else { 50 })
                    }
                }
                continue;
            }
            if w.unseen(k, p.var) {
                continue;
            }
            if k == "lilypad" && w.frozen(id) {
                continue;
            }
            if k == "board_chest" && w.rank() <= w.rank_claimed && p.var % 2 > 5 {
                continue;
            }
            let anim = matches!(
                k,
                "hearth"
                    | "forge"
                    | "cauldron"
                    | "flame_shrine"
                    | "searock"
                    | "kelp"
                    | "lantern_tower"
                    | "boat"
                    | "rowboat"
                    | "ship"
                    | "fountain"
                    | "laundry"
                    | "campfire"
                    | "hunterfire"
                    | "camp_fire"
                    | "camp_line"
                    | "inncat"
                    | "waterfall"
            );
            let fr = if k == "inncat" { slow / 2 } else { fr };
            // things that only move indoors move a little better
            let fr = if anim { fr % 2 } else { 0 };
            let fr = match k {
                "hearth" | "bigforge" | "breadoven" | "bellows" | "cauldron" => (t * 6.0) as u32 % 4,
                "mailbox" => (w.unread() > 0) as u32,
                "wallclock" | "gclock" => (t * 2.0) as u32 % 4,
                "stove" | "candles" | "frogtank" | "fishtank" | "catbasket" | "quench" => slow % 4,
                "spinwheel" => 0,
                "mare" => (t * 0.22) as u32 % 2,
                "waterfall" => (t * 8.0) as u32 % 4,
                "headframe" => (t * 1.5) as u32 % 4,
                _ => fr,
            };
            let glare = k == "mast" && w.flag("varley_lit");
            let plit = glare
                || k == "hurdle" && w.flag("fen_open")
                || k == "namepost" && lit && w.flag("fen_lit")
                || lit
                    && matches!(
                        k,
                        "lamppost"
                            | "mine_gate"
                            | "lychgate"
                            | "keeper"
                            | "grave"
                            | "window"
                            | "lamp"
                            | "stablelamp"
                            | "lantern_tower"
                            | "stall"
                            | "reedhouse"
                    )
                || matches!(k, "lamp")
                || k == "sluicegate" && w.flag("sluice_shut")
                || k == "culvert" && w.flag("sluice_open")
                || lit && (matches!(k, "campfire" | "hunterfire") || k == "camp_fire" && w.camp())
                || k == "treadtub" && w.season() == 2 && w.dom() >= sim::hill::RIPE && w.rows_planted() > 0
                || lit && k == "stonehut" && w.season() != 3 && w.flag("hill_begun")
                || k == "buffet" && w.inn_party()
                || k == "table" && id == MapId::Inn && p.var == 1;
            // a piece of your own furniture is drawn in the manner of its set
            let style = if p.suite > 0 { sim::home::SUITES[p.suite as usize].id } else { m.style.as_str() };
            let st = key(style, &[]) as u32;
            let sp = c.get("prop", &[kh, var, season as u32, fr, plit as u32, st], || {
                art::props::prop(k, var, season, fr as u8, plit, style)
            });
            let bob = if matches!(k, "boat" | "rowboat" | "ship" | "lilypad" | "buoy") { (slow / 2 % 2) as i32 } else { 0 };
            let z = match k {
                "chair" | "armchair" | "sofa" => p.y * 16 + 2,
                "rug" => -26800,
                "lilypad" | "kelp" | "waterfall" => -27000,
                "ladder" => -26000,
                "puddle" | "rothole" | "chartpapers" => -26500,
                "stairs" | "stairup" | "stairdown" | "mushring" | "toadstool" | "seaweed" | "mat" | "sill" | "tramway" => -26000,
                "rocker" => p.y * 16 + 2,
                "logs" | "basket" => p.y * 16 + 6,
                _ if wall_prop(k) => (p.y + 1) * 16 - 20,
                _ => z,
            };
            // a mirrored chair on the far side of a table faces it
            // you can see yourself through the tower when you walk behind it
            let behind = k == "lantern_tower"
                && w.scene.is_none()
                && (w.p.x - (p.x * 16 + p.w * 8) as f32).abs() < 36.0
                && w.p.y < (p.y * 16 + 8) as f32
                && w.p.y > (p.y * 16 - 170) as f32;
            if c.deep {
                c.pool(p.x * 16 + p.w * 8, (p.y + p.h) * 16, sp.w as i32)
            }
            if glare {
                // far too much of it, and in the wrong place
                let (x, y) = (p.x * 16 + 8, p.y * 16 - 84);
                c.light(x, y, 420, 0xfff0c8, 235);
                c.light(x, y, 150, 0xfff8e0, 255);
                c.light(x - 40, y + 90, 260, 0xfff0c8, 220)
            }
            let drawn = c.stand(sp, p.x, p.y, p.w, p.h, z, if behind { 0x90ff_ffff } else { 0xffff_ffff });
            if !id.outdoor() && z > -20000 && !wall_prop(k) && k != "doorway" {
                c.contact(p.x, p.y, p.w, p.h)
            }
            if matches!(k, "window" | "breach") && !id.outdoor() && !lit && !w.raining() {
                // the sun comes in, and crosses the floor while the day goes by
                let hour = w.hour();
                let s = Sun::at(hour, w.sky(), w.sun());
                if s.dark > 20 {
                    let len = 18 + (s.len * 30.0) as i32;
                    let n = (s.lean * 16.0) as i32;
                    let sp = c.get("sunbeam", &[], || {
                        let mut im = Img::new(14, 24);
                        for y in 0..24 {
                            for x in 0..14 {
                                if x != 6 && x != 7 && y != 11 && y != 12 {
                                    im.set(x, y, 0xff000000 | 0xffffff)
                                }
                            }
                        }
                        im
                    });
                    let hue = if hour < 9.0 {
                        0xffe0a8
                    } else if hour > 16.0 {
                        0xffc888
                    } else {
                        0xfff4d0
                    };
                    let hue = (s.dark * 3 / 4) << 24 | hue;
                    // it lies on the boards, and stops where a wall begins
                    let (from, top) = (p.x * 16 + 8, (p.y + 1) * 16);
                    let wall = |x: i32, y: i32| m.at(x.div_euclid(16), y.div_euclid(16)) == G::Wall;
                    let row = |r: i32| {
                        let x = p.x * 16 + 1 - n + n * (len - r) / len;
                        let hid = |x: i32| (x.min(from)..=x.max(from)).any(|x| wall(x, top + r));
                        let a = (0..14).find(|k| !hid(x + k)).unwrap_or(14);
                        let b = (a..14).find(|k| hid(x + k)).unwrap_or(14);
                        (x, a, b - a)
                    };
                    if (0..len).all(|r| row(r).2 == 14) {
                        c.push(-27000, quad(sp, p.x * 16 + 1 - n, top).size(14, len).flat(hue).lean(n))
                    } else {
                        for r in 0..len {
                            let (x, a, wide) = row(r);
                            if wide > 0 {
                                let mut q = quad(sp, x + a, top + r).size(wide, 1).flat(hue);
                                (q.sx, q.sy) = (q.sx + a as i16, q.sy + (r * 24 / len) as i16);
                                (q.sw, q.sh) = (wide as i16, 1);
                                c.push(-27000, q)
                            }
                        }
                    }
                }
            }
            // what is just out of sight isn't drawn, and then the last thing in the list is somebody else
            if let Some(q) = c.items.last_mut().filter(|_| drawn) {
                q.1.y += bob as i16
            }
            if drawn && matches!(k, "tallgrass" | "beachgrass" | "fern" | "wildflowers") {
                // brushing through it, and the odd breeze
                let near = (w.p.x - p.x as f32 * 16.0 - 8.0).abs() < 13.0
                    && (w.p.y - p.y as f32 * 16.0 - 12.0).abs() < 9.0
                    && w.p.moving;
                let puff = (slow + (p.x * 2 + p.y) as u32 / 3) % 8 < if w.sky() == Weather::Wind { 4 } else { 1 };
                if let Some(q) = c.items.last_mut() {
                    q.1.x += if near { (t * 8.0) as i16 % 2 * 2 - 1 } else { puff as i16 };
                    if p.var % 2 == 0 {
                        q.1.flags |= 2
                    }
                }
            }
            if drawn && matches!(k, "bush" | "hydrangea" | "rocks" | "log" | "driftwood") && p.var % 2 == 0 {
                if let Some(q) = c.items.last_mut() {
                    q.1.flags |= 2
                }
            }
            if drawn && matches!(k, "bush" | "hydrangea" | "topiary" | "reeds") {
                c.leaves(6, 30)
            }
            // people wade through these, but what lies among them should be seen
            if drawn && matches!(k, "tallgrass" | "beachgrass" | "fern" | "wildflowers") {
                c.leaves(3, 200)
            }
            let (x, y) = (p.x * 16 + p.w * 8, (p.y + p.h) * 16);
            match k {
                "namepost" if lit && w.flag("fen_lit") => c.light(x + 4, y - 11, 46, 0xffc870, 220),
                "reedhouse" if lit => {
                    c.light(x - 24, y - 28, 34, 0xffc060, 150);
                    c.light(x + 24, y - 28, 34, 0xffc060, 150)
                }
                "lamppost" if lit => c.light(x, y - 38, 62, 0xffc870, 230),
                "hearth" => {
                    let f = [0, 3, 1, 2][fr as usize];
                    c.light(x, y - 12, 62 + f, 0xff9848, 200);
                    c.light(x, y + 14, 46 + f, 0xff8838, 90)
                }
                "bigforge" | "breadoven" => {
                    let f = [0, 3, 1, 2][fr as usize];
                    c.light(x - if k == "breadoven" { 13 } else { 0 }, y - 20, 74 + f, 0xff8c3c, 215);
                    c.light(x, y + 16, 60 + f, 0xff8838, 110)
                }
                "radio" if dusk => c.light(x, y - 18, 22, 0xffd890, 110),
                "nightstand" | "sconce" if dusk || id == MapId::Cellar => c.light(x, y - 26, 48, 0xffd890, 180),
                "candles" => c.light(x, y - 14, 34, 0xffc870, 150),
                "greathearth" => {
                    self.stir = true;
                    let k = (t * 12.0) as u32 % 12;
                    let sp = c.get("flames", &[k], || art::props::flames(k));
                    c.push(y, quad(sp, x - 25, y - 32));
                    // it never burns twice at the same height
                    let f = ((t * 7.0).sin() * 3.0 + (t * 11.3).sin() * 2.0) as i32;
                    c.light(x, y - 16, 112 + f, 0xffa050, 225);
                    c.light(x, y + 24, 84 + f, 0xff8838, 120);
                    // embers go up the chimney, not into the room
                    for i in 0..4 {
                        let q = t * 0.6 + i as f32 * 0.26;
                        let (n, q) = (q as i32, q.fract());
                        let ex = x - 12 + (hash(i, n, 5) % 24) as i32;
                        c.push(
                            y + 1,
                            quad(c.a.white, ex + ((q * 9.0 + i as f32).sin() * 2.0) as i32, y - 14 - (q * 14.0) as i32)
                                .size(1, 1)
                                .flat((((1.0 - q) * 255.0) as u32) << 24 | 0xffd080),
                        )
                    }
                }
                "innpost" => c.light(x, y - 38, 70, 0xffc880, 170),
                "bottles" if dusk => c.light(x, y + 2, 34, 0xffc880, 90),
                "stablelamp" => c.light(x, y - 6, 52, 0xffd080, 170),
                "lamp" => c.light(x, y - 24, 58, 0xffd890, 190),
                "stove" | "kitchen" => c.light(x, y - 14, 26, 0xff9848, 70),
                "cauldron" => c.light(x, y - 18, 40, 0x70e070, 120),
                "altar" | "vesper_shrine" => c.light(x, y - 30, 44, 0xb8a0ff, 120),
                "lantern_tower" if var == 1 => c.light(x, y - 198, 230, 0xffd070, 256),
                "flame_shrine" => {
                    for i in 0..4 {
                        if var >> i & 1 == 1 {
                            c.light(
                                x + [-20, -8, 8, 20][i as usize],
                                y - [22, 16, 16, 22][i as usize],
                                44,
                                [0x80f090, 0x70c0ff, 0xffa050, 0xd8d8ff][i as usize],
                                130,
                            )
                        }
                    }
                }
                "cavelight" => {
                    c.light(x, y - 8, 52, [0xffb84a, 0x60e0f8, 0xa0f070, 0xff7838, 0xf0d898][m.biome.min(4) as usize], 190)
                }
                "drainlamp" => c.light(x, y - 10, 92, 0xffc078, 230),
                "mineexit" => c.light(x, y - 8, 60, 0xd8ecff, 200),
                "stairup" => c.light(x + 8, y, 64, 0xffc898, 110),
                "window" if !dusk => c.light(x, y + 4, 34, 0xfff0d0, 60),
                "bellshrine" => c.light(x, y - 26, 70, 0xffd890, 150),
                "keeper" if lit => c.light(x, y - 28, 40, 0xffc468, 190),
                "lychgate" if lit => c.light(x, y - 27, 64, 0xffc468, 200),
                "grave" if lit && p.var % 3 == 1 => c.light(x + 6, y - 9, 22, 0xf88850, 170),
                "mine_gate" if lit => {
                    for dx in [-26, 27] {
                        c.light(x + dx, y - 42, 50, 0xffc060, 190)
                    }
                }
                "campfire" | "hunterfire" | "camp_fire" if plit => c.light(x, y - 8, 64 + fr as i32 * 2, 0xff9848, 210),
                "stall" if lit => c.light(x, y - 24, 40, 0xffc870, 120),
                _ => {}
            }
        }
        if id == MapId::FarmHouse {
            self.shabby(w, c, t)
        }
        if id == MapId::Farm {
            let (x, y, bw, bh) = sim::player::CELLAR_PLOT;
            let digging = w.build_queue.as_ref().is_some_and(|q| q.0 == "cellar");
            if w.cellar || digging {
                let sp = c.get("hatch", &[w.cellar as u32, season as u32], || art::build::hatch(w.cellar, season));
                c.stand(sp, x, y, bw, bh, (y + bh) * 16 - 2, 0xffff_ffff);
                if lit && w.cellar {
                    c.light(x * 16 + 16, (y + bh) * 16 - 12, 30, 0xffc060, 120)
                }
            }
            self.lots(w, c, season, lit, dusk, t);
            for (k, lv, x, y, bw, bh) in [("coop", w.coop, 55, 13, 6, 4), ("barn", w.barn, 63, 12, 8, 5)] {
                if w.prop_stage(id, k) != sim::works::Stage::Done {
                    self.unmended(w, c, id, k, lv as u32, (x, y, bw, bh), season, lit, dusk);
                    continue;
                }
                let sp = c.get("bld", &[key(k, &[]) as u32, lv as u32, season as u32, lit as u32], || {
                    art::build::building(k, lv as u32, season, lit).unwrap().0
                });
                c.stand(sp, x, y, bw, bh, (y + bh) * 16 - 2, 0xffff_ffff);
                if lit {
                    c.light(x * 16 + bw * 8, (y + bh) * 16 - 20, 40, 0xffc060, 120)
                }
            }
        }
    }
    /// The farmhouse before anybody has been kind to it: a hole in the floor, cobwebs, and a bucket under the drip.
    pub(super) fn shabby(&mut self, w: &World, c: &mut Dc, t: f32) {
        use sim::works::Stage;
        let st = w.stage("floor");
        if st != Stage::Done {
            let k = st as u8;
            let sp = c.get("floorhole", &[k as u32], || art::ruin::floor_hole(k));
            c.push(-26000, quad(sp, 8 * 16 - 1, 6 * 16 - 1))
        }
        if w.stage("hearth") != Stage::Done {
            for (n, x) in [(0u32, 16), (1, 15 * 16 - 15)] {
                let sp = c.get("cobweb", &[n], || art::ruin::cobweb(n == 0));
                c.push(2 * 16, quad(sp, x, if n == 0 { 12 } else { 14 }))
            }
        }
        if w.stage("roof") != Stage::Done {
            let (x, y) = (4 * 16 + 1, 7 * 16 + 1);
            let sp = c.get("bucket", &[], art::ruin::bucket);
            c.shadow(x + 7, y + 12, 12);
            c.push(y + 12, quad(sp, x, y));
            // drip
            if w.raining() || w.min < 660.0 {
                let q = (t * 0.7).fract();
                let h = (1.0 - q * q * 1.6) * 60.0;
                if h > 0.0 {
                    c.push(y + 13, quad(c.a.white, x + 7, y + 3 - h as i32).size(1, 3).flat(0xd0b8dcec))
                }
            }
        }
    }
    /// A ruin, a bare plot, a leaking house, or any of them with the builders in.
    pub(super) fn unmended(
        &mut self,
        w: &World,
        c: &mut Dc,
        id: MapId,
        k: &str,
        var: u32,
        p: (i32, i32, i32, i32),
        season: usize,
        lit: bool,
        dusk: bool,
    ) {
        let s = sim::works::site_of(id, k);
        let old = s.is_some_and(|s| w.stage(s.id) != sim::works::Stage::Done);
        let raising = w.prop_stage(id, k) == sim::works::Stage::Raising;
        let (fresh, ruin) = (old && s.unwrap().fresh, old && s.unwrap().ruin());
        // people live in the leaking ones, and light their lamps
        let on = lit && !ruin && !fresh && !matches!(k, "coop" | "barn");
        let sp = c.get(
            "ruin",
            &[key(k, &[]) as u32, var, season as u32, raising as u32 | (old as u32) << 1 | (on as u32) << 2],
            || {
                if raising {
                    art::ruin::raising(k, var, season, on, old).unwrap()
                } else if fresh {
                    art::ruin::plot(p.2, p.3, season)
                } else {
                    art::ruin::ruined(k, var, season, on, ruin).unwrap()
                }
            },
        );
        let foot = (p.1 + p.3) * 16;
        c.stand(sp, p.0, p.1, p.2, p.3, if fresh && !raising { -26000 } else { foot - 2 }, 0xffff_ffff);
        if on {
            if let Some(h) = art::build::height(k) {
                for (lx, ly) in c.a_lights(k, var, season) {
                    c.light(p.0 * 16 - 8 + lx, foot - h + ly, 30, 0xffc060, if dusk { 150 } else { 50 })
                }
            }
        }
    }
    /// Leaves let go one at a time, rock their way down and lie for a while where they land.
    fn shed(c: &mut Dc, x: i32, y: i32, (tx, ty): (i32, i32), t: f32) {
        for i in 0..3 {
            let s = hash(tx, ty, 300 + i);
            let long = 8.0 + hf(tx, ty, 310 + i) * 6.0;
            let turn = t / long + hf(tx, ty, 320 + i);
            let (k, u) = (turn.floor() as i32, turn.fract() * long);
            let h = hash(k, s as i32 & 0xffff, 330);
            // from somewhere in the crown to somewhere round the foot
            let (from, to) = (30 + (h % 28) as i32, (h / 28 % 22) as i32 - 6);
            let left = (h / 616 % 48) as i32 - 24;
            let down = (from + to) as f32;
            let fall = down / 17.0;
            let go = (u / fall).min(1.0);
            let swing = (u * 2.1).sin() * (1.0 - go * go);
            let rest = u - fall;
            let fade = if rest > 3.0 { ((4.0 - rest) * 255.0).clamp(0.0, 255.0) as u32 } else { 255 };
            if fade == 0 {
                continue;
            }
            let f = if rest > 0.0 { h % 2 * 2 } else { (swing * 1.99 + 2.0) as u32 % 4 };
            let sp = weather::leaf(c.a, 0, h / 7 % 5, f);
            let at = quad(sp, x + left + (swing * 9.0 + go * 6.0) as i32, y - from + (down * go - swing.abs() * 3.0) as i32);
            c.push(if rest > 0.0 { -24000 } else { y + to.max(0) + 4 }, at.tint(fade << 24 | 0xffffff))
        }
    }
    /// A tree, which fades when somebody is behind it.
    pub(super) fn tree(&mut self, w: &World, c: &mut Dc, tx: i32, ty: i32, kind: u8, fruit: u8, season: usize, t: f32) {
        let slow = (t * 1.6) as u32 % 8;
        let (x, y) = (tx * 16 + 8, ty * 16 + 16);
        if !c.near(x - 40, y - 108, 80, 112) {
            return;
        }
        c.shadow(x, y - 3, 34);
        let bare = season == 3 && !sim::farm::evergreen(kind);
        let shape = hash(tx, ty, 62) % if kind >= 10 { 8 } else { 3 };
        // hide-and-seek: the whole tree fades when somebody is behind it, or something that has come loose
        let behind = |px: f32, py: f32| (px - x as f32).abs() < 24.0 && py < y as f32 - 6.0 && py > y as f32 - 66.0;
        let fade =
            w.scene.is_none() && (behind(w.p.x, w.p.y) || w.drops.iter().any(|d| d.map == w.p.map && behind(d.x, d.y - 2.0)));
        let veil = if fade { 0x7800_0000u32 } else { 0xff00_0000 };
        let sp = c.get("trunk", &[kind as u32], || art::props::tree_trunk(kind));
        if !bare {
            c.push(y - 4, quad(sp, x - 14, y - 30).tint(veil | 0xffffff))
        }
        let sp = c.get("top", &[kind as u32, season as u32, fruit.min(3) as u32, shape], || {
            art::props::tree_top(kind, season, fruit, shape)
        });
        let v = hash(tx, ty, 61);
        let tint = [0xffffffu32, 0xf4fcf0, 0xfff8ec, 0xecf4ec, 0xffffff][v as usize % 5];
        let sway = if !bare
            && (slow + (tx * 3 + ty) as u32) % 8 < if w.sky() == Weather::Wind || w.sky() == Weather::Storm { 4 } else { 1 }
        {
            1
        } else {
            0
        };
        if season == 2 && !sim::farm::evergreen(kind) && !w.raining() {
            Self::shed(c, x, y, (tx, ty), self.even(t))
        }
        let hit = tools::jolt(w, (tx, ty));
        if c.sun.dark > 0 {
            let up = if bare {
                0
            } else if kind == 4 {
                6
            } else {
                20
            };
            let (len, lean) = (((sp.h as i32 + up) as f32 * c.sun.len) as i32, ((sp.h as i32 + up) as f32 * c.sun.lean) as i32);
            if up > 0 {
                let k = up as f32;
                let (l, n) = ((k * c.sun.len) as i32 + 2, (k * c.sun.lean) as i32);
                let wh = c.a.white;
                c.push(-29000, quad(wh, x - 3, y - 3 - l).size(6, l).flat(c.sun.dark << 24 | 0x1c2820).lean(n))
            }
            let (dx, dy) = ((up as f32 * c.sun.lean) as i32, (up as f32 * c.sun.len) as i32 + 2);
            let h = (len - dy).max(6);
            c.push(
                -29000,
                quad(sp, x - sp.w as i32 / 2 + dx, y - 3 - dy - h)
                    .size(sp.w as i32, h)
                    .flip(v / 5 % 2 == 0)
                    .flat(c.sun.dark << 24 | 0x1c2820)
                    .lean(lean - dx),
            );
        }
        c.push(
            y - 3,
            quad(
                sp,
                x - sp.w as i32 / 2 + sway + hit,
                y - sp.h as i32
                    - if bare {
                        0
                    } else if kind == 4 {
                        6
                    } else {
                        20
                    },
            )
            .flip(v / 5 % 2 == 0)
            .tint(veil | tint),
        );
        if let Some(&n) = w.dents.get(&(w.p.map, tx, ty)) {
            // the notch is on whichever side you stand
            let left = w.p.x < x as f32;
            let sp = c.get("notch", &[n.min(4) as u32], || art::tools::notch(n.min(4)));
            c.push(y - 3, quad(sp, if left { x - 5 } else { x - 5 }, y - 13).flip(!left))
        }
    }
    /// What has come loose and waits to be picked up.
    pub(super) fn drops(&mut self, w: &World, c: &mut Dc) {
        for d in w.drops.iter().filter(|d| d.map == w.p.map) {
            let (x, y, up) = d.at();
            let (x, y) = (x as i32, y as i32);
            if !c.seen(x - 8, y - 30, 16, 32) {
                continue;
            }
            if d.t < sim::world::HOP || d.pull > 0.0 {
                self.busy = true
            }
            let sp = c.get("bit", &[d.what.id.0 as u32], || art::items::small(d.what.id));
            c.shadow(x, y, 8);
            c.cast(sp, x - sp.w as i32 / 2, y, false);
            // on its way to you it leaves the ground
            let up = up as i32 + if d.pull > 0.0 { 5 } else { 0 };
            c.push(y + 1, quad(sp, x - sp.w as i32 / 2, y + 1 - sp.h as i32 - up));
            c.worth()
        }
    }
    /// Everything on a tile that can be got rid of: what grows wild, and what you have put down.
    pub(super) fn objects(&mut self, w: &World, c: &mut Dc, season: usize, lit: bool, t: f32) {
        let id = w.p.map;
        let Some(objs) = w.objs.get(&id) else { return };
        let biome = w.map(id).biome;
        let fr = (t * 5.0) as u32 % 2;
        let slow = (t * 1.6) as u32 % 8;
        // the mine floor is strewn with rubble, bones, pools and lost tools
        if id == MapId::Mine {
            let m = w.map(id);
            let swept =
                w.mine.as_ref().is_some_and(|m| matches!(m.kind, sim::mine::FloorKind::Under | sim::mine::FloorKind::Sluice));
            for y in c.cy / 16 - 1..(c.cy + c.h) / 16 + 2 {
                for x in c.cx / 16 - 1..(c.cx + c.w) / 16 + 2 {
                    let v = hash(x, y, 91 + m.biome);
                    if v % 7 != 0 || m.is_solid(x, y) || m.at(x, y) == sim::map::G::Water || objs.contains_key(&(x, y)) || swept {
                        continue;
                    }
                    let k = [0, 1, 2, 0, 1, 2, 3, 4, 4, 5, 6, 7, 8, 2][(v / 7 % 14) as usize];
                    let sp = c.get("litter", &[m.biome, k], || art::props::litter(m.biome, k));
                    let (px, py) = (x * 16 - 2 + (v / 101 % 5) as i32 - 2, y * 16 - 3);
                    c.push(if k == 6 { -30001 } else { y * 16 + 8 }, quad(sp, px, py).flip(v / 997 % 2 == 0));
                    if matches!(k, 4 | 8) {
                        c.pool(px + 10, py + 16, 11);
                        c.light(
                            px + 10,
                            py + 8,
                            20,
                            [0xffc870, 0x80e8f8, 0xb8f088, 0xff9058, 0xf4dc98][m.biome.min(4) as usize],
                            70,
                        )
                    }
                }
            }
        }
        for (&(x, y), o) in objs {
            if !c.near(x * 16 - 48, y * 16 - 110, 112, 138) {
                continue;
            }
            let z = y * 16 + 12;
            let (mx, my) = (x * 16 + 8, y * 16 + 16);
            let hit = tools::jolt(w, (x, y));
            let dent = w.dents.get(&(w.p.map, x, y)).copied().unwrap_or(0);
            let go = |c: &mut Dc, k: &str, on: bool| {
                let sp =
                    c.get("gobj", &[key(k, &[]) as u32, biome, on as u32, fr], || art::props::ground_obj(k, biome, on, fr as u8));
                c.stand(sp, x, y, 1, 1, z, 0xffff_ffff);
            };
            if w.p.map == MapId::Mine {
                let wide = match o {
                    Obj::Fountain(_) => 27,
                    Obj::Cache(..) | Obj::Lift => 23,
                    Obj::Rock { .. } | Obj::Treasure(_) | Obj::Machine { .. } => 20,
                    Obj::Crate(_) | Obj::Chest(_) | Obj::Lever(_) => 18,
                    _ => 0,
                };
                if wide > 0 {
                    c.pool(mx, my, wide)
                }
            }
            match o {
                Obj::Tree { kind, stage: 4, fruit, .. } => self.tree(w, c, x, y, *kind, *fruit, season, t),
                Obj::Tree { kind, stage, .. } => {
                    let sp = c
                        .get("sap", &[*kind as u32, *stage as u32, season as u32], || art::props::sapling(*kind, *stage, season));
                    c.stand(sp, x, y, 1, 1, z, 0xffff_ffff);
                }
                Obj::Stump { .. } => go(c, "stump", false),
                Obj::BigStump { .. } => go(c, "bigstump", false),
                Obj::Rock { kind, .. } => {
                    let v = hash(x, y, 77);
                    let sp = c.get("rock", &[*kind as u32, biome, v % 8], || art::props::rock(*kind, biome, v % 8));
                    let drawn = c.stand(sp, x, y, 1, 1, z, 0xffff_ffff);
                    if let Some(q) = c.items.last_mut().filter(|_| drawn) {
                        if v / 8 % 2 == 0 {
                            q.1.flags |= 2
                        }
                        q.1.x += hit as i16
                    }
                    if dent > 0 && drawn {
                        let n = dent.min(3);
                        let sp = c.get("cracks", &[n as u32], || art::tools::cracks(n));
                        c.push(z, quad(sp, x * 16 + hit, y * 16 - if *kind == 9 { 6 } else { 0 }))
                    }
                    if *kind == 6 {
                        c.light(mx, my - 8, 26, [0xff90b0, 0x90c0ff, 0x90f0a8, 0xd0a8ff][v as usize % 4], 80)
                    }
                    if *kind == 5 {
                        c.light(mx, my - 8, 24, 0x70ffe8, 70)
                    }
                }
                Obj::Weed(v) => {
                    let sp = c.get("weed", &[*v as u32 % 4, season as u32], || art::props::weed(*v % 4, season));
                    if c.stand(sp, x, y, 1, 1, z, 0xffff_ffff) {
                        c.leaves(6, 200)
                    }
                }
                Obj::Grass(v) => {
                    let sp = c.get("grass", &[*v as u32 % 4, season as u32], || art::props::grass(*v % 4, season));
                    if c.stand(sp, x, y, 1, 1, z, 0xffff_ffff) {
                        c.leaves(3, 200);
                        if (slow + x as u32) % 6 == 0 {
                            if let Some(q) = c.items.last_mut() {
                                q.1.x += 1
                            }
                        }
                    }
                }
                Obj::Twig => {
                    let sp = c.get("twig", &[], || art::props::ground_obj("twig", 0, false, 0));
                    // some lie the other way round
                    c.push(z - 1, quad(sp, x * 16 - 2, y * 16 - 8).flip(hash(x, y, 78) % 2 == 0));
                    c.worth()
                }
                Obj::Forage(i) => {
                    let look = hash(x, y, 79) % 3;
                    if art::props::grows(&i.def().shape) {
                        let sp = c.get("gathered", &[i.0 as u32, look], || {
                            art::props::gathered(i.def(), look).unwrap_or_else(|| art::items::icon(*i))
                        });
                        if c.stand(sp, x, y, 1, 1, z, 0xffff_ffff) {
                            c.worth();
                            c.leaves(30, 30)
                        }
                        continue;
                    }
                    let sp = c.get("item", &[i.0 as u32], || art::items::icon(*i));
                    c.shadow(mx, my - 3, 12);
                    c.cast(sp, x * 16, my - 4, false);
                    c.push(z, quad(sp, x * 16, y * 16 - 2));
                    c.worth()
                }
                Obj::Dig => go(c, "dig", false),
                Obj::Crate(_) => go(c, "crate", false),
                Obj::Ladder => {
                    go(c, "ladder", false);
                    c.light(mx, my - 8, 34, 0xc8d8ff, 110)
                }
                Obj::Lever(on) => go(c, "lever", *on),
                Obj::Cache(k, open) => {
                    go(c, ["cache0", "cache1", "cache2"][*k as usize % 3], *open);
                    if !open && *k == 1 {
                        c.light(mx, my - 8, 26, 0xffd890, 90)
                    }
                }
                Obj::Treasure(_) => {
                    go(c, "treasure", false);
                    c.light(mx, my - 8, 34, 0xffd870, 130)
                }
                Obj::Fountain(used) => {
                    go(c, "fountain", *used);
                    if !used {
                        c.light(mx, my - 14, 46, 0x80e8ff, 170)
                    }
                }
                Obj::Lift => {
                    go(c, "lift", false);
                    c.light(mx, my - 20, 44, 0xffc870, 160)
                }
                Obj::Chest(_) => {
                    let sp = c.get("mach", &[it("chest").0 as u32, 0, 0], || art::props::machine("chest", 0, false));
                    c.stand(sp, x, y, 1, 1, z, 0xffff_ffff);
                }
                Obj::Deco(i) => {
                    let k = i.key();
                    if let "fence" | "white_fence" = k {
                        let paint = if k == "fence" { 0xb8804c } else { art::props::WHITE_FENCE };
                        let ties =
                            art::props::fence_ties(|a, b| matches!(objs.get(&(x + a, y + b)), Some(Obj::Deco(j)) if j == i));
                        c.fence_run(ties, x, y, z, paint);
                        let sp = c.get("fence", &[ties as u32, paint], || art::props::fence(ties, paint));
                        c.stand(sp, x, y, 1, 1, z, 0xffff_ffff);
                        continue;
                    }
                    if k == "box_hedge" {
                        // clipped into one piece with its neighbours
                        let ties =
                            art::props::fence_ties(|a, b| matches!(objs.get(&(x + a, y + b)), Some(Obj::Deco(j)) if j == i));
                        let look = ties as u32 | (hash(x, y, 83) % 4) << 4;
                        let sp =
                            c.get("boxhedge", &[look, season as u32], || art::props::prop("hedge", look, season, 0, false, ""));
                        c.stand(sp, x, y, 1, 1, z, 0xffff_ffff);
                        continue;
                    }
                    if k == "stone_path" {
                        // cobbles run on from tile to tile, and thin out where the paving ends
                        let on = |a: i32, b: i32| matches!(objs.get(&(x + a, y + b)), Some(Obj::Deco(j)) if j.key().ends_with("_path"));
                        let open =
                            [(0, -1), (1, 0), (0, 1), (-1, 0)].iter().enumerate().map(|(n, d)| (!on(d.0, d.1) as u32) << n).sum();
                        let (tx, ty) = (x.rem_euclid(4), y.rem_euclid(4));
                        let sp = c.get("cobbles", &[open, tx as u32, ty as u32], || art::props::cobbles(open, tx, ty));
                        c.push(-30500, quad(sp, x * 16, y * 16));
                        continue;
                    }
                    // what stands in a garden goes with the season
                    let fr = match k {
                        "pinwheel" => season as u32 + 4 * ((t * if w.raining() { 16.0 } else { 7.0 } + x as f32) as u32 % 4),
                        "garden_fountain" if season != 3 => season as u32 + 4 * ((t * 6.0) as u32 % 4),
                        _ if i.def().shape == "garden" || k == "flower_pot" => season as u32,
                        _ => fr,
                    };
                    let sp = c.get("mach", &[i.0 as u32, fr, lit as u32], || art::props::machine(k, fr as u8, lit));
                    if k.ends_with("_path") {
                        c.push(-30500, quad(sp, x * 16, y * 16));
                        continue;
                    }
                    // whoever stands in an arch is under it
                    let z = if k == "rose_arch" { z + 10 } else { z };
                    c.stand(sp, x, y, 1, 1, z, 0xffff_ffff);
                    if k == "torch" {
                        c.light(mx, my - 16, 48 + fr as i32, 0xffa850, 190)
                    }
                    if k == "lamp_post" && lit {
                        c.light(mx, my - 38, 60, 0xffc870, 220)
                    }
                    if k == "garden_lantern" && lit {
                        c.light(mx, my - 14, 44, 0xffc060, 180)
                    }
                    if k == "moth_statue" && lit {
                        c.light(mx, my - 24, 30, 0xb8a0ff, 90)
                    }
                }
                Obj::Machine { id: i, input, out, left } => {
                    // sprinklers run for the first hour and a half of the day
                    let spray = i.key().starts_with("sprinkler") && w.hour() < 7.5 && !w.raining();
                    let on = spray || input.is_some() && *left > 0.0 || i.key() == "cask" && input.is_some();
                    // a cask has its age on its label
                    let fr = if i.key() == "cask" { out.as_ref().map_or(0, |s| s.q as u32) } else { fr };
                    let sp = c.get("mach", &[i.0 as u32, if on { fr } else { 0 }, on as u32], || {
                        art::props::machine(i.key(), if on { fr as u8 } else { 0 }, on)
                    });
                    c.stand(sp, x, y, 1, 1, z, 0xffff_ffff);
                    if spray {
                        for (k, (tx, ty)) in sim::farm::sprinkled(i.key(), (x, y)).into_iter().enumerate() {
                            let n = ((t * 6.0) as usize + k * 3) % 4;
                            let sp = c.get("spray", &[n as u32], || {
                                let mut im = Img::new(14, 12);
                                for q in 0..4 {
                                    let (a, b) = ((q * 4 + n * 3) % 13, (q * 5 + n * 4) % 11);
                                    im.set(a as i32, b as i32, rgb(0xd8f0f4));
                                    im.set(a as i32, b as i32 + 1, rgb(0x9cd0e0))
                                }
                                im
                            });
                            c.push(ty * 16 + 14, quad(sp, tx * 16 + 1, ty * 16));
                        }
                    }
                    if on && i.key() == "furnace" {
                        c.light(mx, my - 8, 38, 0xff9040, 150)
                    }
                    if let (Some(s), true) = (out, *left <= 0.0) {
                        // a little speech bubble with what's ready
                        let b = c.get("bubble", &[], || bubble(20, 22));
                        let sp = c.get("item", &[s.id.0 as u32], || art::items::icon(s.id));
                        let up = (slow / 2 % 2) as i32;
                        c.push(z + 60, quad(b, x * 16 - 2, y * 16 - 30 - up));
                        c.push(z + 60, quad(sp, x * 16, y * 16 - 29 - up));
                    }
                }
            }
        }
        if let Some(fe) = &w.fest {
            // garlands strung between poles around the gathering
            let d = &DATA.fests[fe.def];
            let ring: Vec<(i32, i32)> = (0..24)
                .filter_map(|i| sim::map::resolve_spot(&format!("{}.f{i}", d.map)))
                .filter(|s| s.0 == id)
                .map(|s| (s.1, s.2))
                .collect();
            // no lamps on the night that everybody has come to see the dark
            if !ring.is_empty() && d.kind != "stars" {
                let (lx, hx) = (ring.iter().map(|p| p.0).min().unwrap(), ring.iter().map(|p| p.0).max().unwrap());
                let (ly, hy) = (ring.iter().map(|p| p.1).min().unwrap(), ring.iter().map(|p| p.1).max().unwrap());
                let glow = d.from >= 1800 || d.id == "starfeast";
                let cols: [u32; 4] = match d.id.as_str() {
                    "blossom" => [0xf8a8c8, 0xffffff, 0xf07898, 0xffe0a0],
                    "fair" => [0xe08030, 0xf0c040, 0xb04830, 0x809040],
                    "hollow" => [0xe87828, 0x7848a0, 0x50a060, 0xd8d0e0],
                    "derby" | "starfeast" => [0xd83848, 0xf8f8ff, 0x3a9058, 0xf0c850],
                    "sprig" => [0x68b848, 0xf0e060, 0xf08090, 0xffffff],
                    _ => [0x48a0d8, 0xf0d060, 0xf07858, 0xffffff],
                };
                let poles: Vec<(i32, i32)> = [
                    (lx - 1, hy - 1),
                    (lx - 1, ly),
                    ((lx + hx) / 2 - 3, ly - 2),
                    ((lx + hx) / 2 + 3, ly - 2),
                    (hx + 1, ly),
                    (hx + 1, hy - 1),
                ]
                .iter()
                .map(|p| (p.0 * 16 + 8, p.1 * 16 + 14))
                .collect();
                let post = c.get("festpole", &[season as u32], || {
                    let mut im = Img::new(10, 46);
                    im.rect(4, 4, 2, 41, rgb(0xb07c4c));
                    im.rect(5, 4, 1, 41, rgb(0x885838));
                    for y in 0..10 {
                        im.rect(4, 8 + y * 4, 2, 1, rgb(0xf4ece0))
                    }
                    im.ball(5.0, 3.0, 2.6, 2.6, 0xf0c040);
                    im.outline();
                    im
                });
                for p in &poles {
                    c.push(p.1, quad(post, p.0 - 5, p.1 - 45))
                }
                for (n, k) in poles.windows(2).enumerate() {
                    let ((ax, ay), (bx, by)) = (k[0], k[1]);
                    let len = (((bx - ax).pow(2) + (by - ay).pow(2)) as f32).sqrt();
                    let z = ay.max(by) + 2;
                    let steps = (len / 3.0) as i32;
                    let wh = c.a.white;
                    for i in 0..=steps {
                        let q = i as f32 / steps as f32;
                        let sag = 14.0 * 4.0 * q * (1.0 - q) + (t * 1.2 + n as f32 + q * 5.0).sin().round() * 0.8;
                        let (x, y) = (ax + ((bx - ax) as f32 * q) as i32, ay - 40 + ((by - ay) as f32 * q + sag) as i32);
                        if !c.seen(x - 40, y - 40, 80, 80) {
                            continue;
                        }
                        c.push(z, quad(wh, x, y).size(3, 1).flat(0xff5a4050));
                        if i % 3 == 1 {
                            let col = cols[(i / 3 + n as i32) as usize % 4];
                            if glow {
                                let s = c.get("lampion", &[col], || {
                                    let mut im = Img::new(9, 11);
                                    im.rect(3, 0, 3, 2, rgb(0x503848));
                                    im.ball(4.5, 5.8, 3.8, 4.2, col);
                                    im.rect(3, 4, 3, 3, mix(rgb(col), rgb(0xfffbe0), 0.7));
                                    im.outline();
                                    im
                                });
                                c.push(z + 1, quad(s, x - 4, y));
                                if lit && i % 6 == 1 {
                                    c.light(x, y + 5, 40, mix(rgb(col), rgb(0xffe0a0), 0.5) & 0xffffff, 130)
                                }
                            } else {
                                let s = c.get("flag", &[col], || {
                                    let mut im = Img::new(8, 9);
                                    im.poly(&[(1.0, 1.0), (7.0, 1.0), (4.0, 8.0)], rgb(col));
                                    im.rect(1, 1, 6, 1, tone(rgb(col), 1.2));
                                    im.outline();
                                    im
                                });
                                c.push(z + 1, quad(s, x - 4, y))
                            }
                        }
                    }
                }
            }
            for ((x, y), s) in &fe.stars {
                let (x, y) = (x * 16 + 8, y * 16 + 10);
                if *s < 0.0 {
                    // coming down out of the top right corner, with its tail behind it
                    let far = -s / sim::festival::STAR.0;
                    let at = (x + (far * 190.0) as i32, y - (far * 300.0) as i32);
                    weather::streak(c, at, (38.0, -60.0), 1.0);
                    // and where it's going to land
                    c.light(x, y, 12 + ((1.0 - far) * 16.0) as i32, 0xffe8a0, 90)
                } else {
                    let left = 1.0 - s / sim::festival::STAR.1;
                    let sp = c.get("item", &[it("star_stone").0 as u32], || art::items::icon(it("star_stone")));
                    c.push(y + 2, quad(sp, x - 8, y - 12));
                    // four rays, that shrink as it cools
                    let (wh, ray) = (c.a.white, 3 + (left * 7.0) as i32);
                    c.push(y + 3, quad(wh, x - ray, y - 5).size(ray * 2, 1).flat(0xd0fff8dc));
                    c.push(y + 3, quad(wh, x - 1, y - 5 - ray).size(1, ray * 2).flat(0xd0fff8dc));
                    c.light(x, y - 4, 20 + (left * 22.0) as i32, 0xffe8a0, 90 + (left * 130.0) as i32)
                }
            }
            for (x, y) in &fe.items {
                let doll = DATA.fests[fe.def].kind == "hunt";
                let sp = c.get("festitem", &[doll as u32], || {
                    if doll {
                        let mut im = art::props::machine("scarecrow", 0, false);
                        im = im.crop(4, 0, 22, 30);
                        im
                    } else {
                        art::items::icon(it("moth_dust"))
                    }
                });
                c.stand(sp, *x, *y, 1, 1, y * 16 + 12, 0xffff_ffff);
                if fr == 0 {
                    let wh = c.a.white;
                    c.push(y * 16 + 40, quad(wh, x * 16 + 12, y * 16 - 6).size(2, 2).flat(0xffffffc0))
                }
                c.light(x * 16 + 8, y * 16 + 8, 30, 0xffe8a0, 120);
            }
        }
    }
}

impl Dc<'_> {
    pub(super) fn a_lights(&self, k: &str, var: u32, season: usize) -> Vec<(i32, i32)> {
        BLIGHTS.with(|b| {
            b.borrow_mut().entry(key(k, &[var])).or_insert_with(|| art::build::building(k, var, season, true).unwrap().1).clone()
        })
    }
}

/// Does it hang on a wall? Then it is drawn behind whoever stands in front of it, and has no shadow.
pub(super) fn wall_prop(k: &str) -> bool {
    art::room::hung(k)
        || matches!(
            k,
            "window"
                | "painting"
                | "wallshelf"
                | "cavelight"
                | "mineexit"
                | "bottles"
                | "drainwheel"
                | "drainlever"
                | "waterstaff"
                | "drainmark"
                | "paddle"
                | "sluicegate"
                | "yearrack"
                | "lastrack"
                | "dartboard"
                | "bigfish"
        )
}
