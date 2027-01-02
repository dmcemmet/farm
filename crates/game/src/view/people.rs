//! People, what they are doing, and what they carry.
use super::*;

impl View {
    /// Only his eyes, shining over everything, and a streak of them behind him when he's quick.
    pub(super) fn cats_eyes(c: &mut Dc, l: &Look, (x, y, z): (f32, f32, f32), dir: Dir, pose: Pose, to: (f32, f32)) {
        if dir == Dir::Up || l.eye != LIT[0] {
            return;
        }
        // whatever changes with the colour of them is an eye
        let n = if let Pose::Walk(f) = pose { f as u32 } else { 90 + matches!(pose, Pose::Swing(_)) as u32 };
        let mut dull = l.clone();
        dull.eye = LIT[1];
        let sp = c.get("glint", &[hash_look(l), dir as u32, n], || {
            let (a, b) = (art::chars::sprite(l, dir, pose), art::chars::sprite(&dull, dir, pose));
            let mut o = Img::new(a.w, a.h);
            for y in 0..a.h {
                for x in 0..a.w {
                    if a.get(x, y) != b.get(x, y) {
                        for (dx, dy) in [(-1, 0), (1, 0), (0, -1), (0, 1)] {
                            if a.get(x + dx, y + dy) == b.get(x + dx, y + dy) {
                                o.set(x + dx, y + dy, 0x6040e868)
                            }
                        }
                        o.set(x, y, 0xffb8ffb0)
                    }
                }
            }
            o
        });
        let (px, py) = (x.round() as i32 - 16 + art::chars::set_back(dir, pose), y.round() as i32 - 45 - z as i32);
        c.push(y as i32 + 1, quad(sp, px, py));
        let far = (to.0 * to.0 + to.1 * to.1).sqrt();
        if far > 1.0 {
            for k in 1..9 {
                let b = k as f32 * 4.0;
                let at = (px - (to.0 / far * b) as i32, py - (to.1 / far * b) as i32);
                c.push(y as i32 + 1, quad(sp, at.0, at.1).flat((200 - k as u32 * 22) << 24 | 0x50f078))
            }
        }
        let side = match dir {
            Dir::Left => -5,
            Dir::Right => 5,
            _ => 0,
        };
        c.light(x as i32 + side, y as i32 - 29 - z as i32, 11, 0x48ff70, 70)
    }

    /// Somebody standing at a point, with their shadow, in a pose.
    pub(super) fn person(
        c: &mut Dc,
        l: &Look,
        lh: u32,
        x: f32,
        y: f32,
        z: f32,
        dir: Dir,
        pose: Pose,
        swim: bool,
        tint: Option<u32>,
        near: Option<i32>,
    ) {
        c.someone(x as i32, y as i32, 26);
        let (xi, yi) = (x.round() as i32, y.round() as i32);
        if !c.near(xi - 16, yi - 52, 32, 56) {
            return;
        }
        let pk = match pose {
            Pose::Walk(f) => f as u32,
            Pose::Stride(f, a, b, c, d) => {
                3 << 30 | (f as u32 % 4) << 24 | [a, b, c, d].iter().fold(0, |k, v| k << 6 | (*v as i32 + 32) as u32)
            }
            Pose::Swing(f) => 10 + f as u32,
            Pose::Hold => 20,
            Pose::Sit => 21,
            Pose::Blink | Pose::Bust => 22,
            Pose::Reach(s, a, b, c, d) => {
                1 << 30 | (s as u32) << 28 | [a, b, c, d].iter().fold(0, |k, v| k << 6 | (*v as i32 + 32) as u32)
            }
            Pose::Work(n, a, b, c, d) => {
                1 << 31 | ((n + 1) as u32) << 24 | [a, b, c, d].iter().fold(0, |k, v| k << 6 | (*v as i32 + 32) as u32)
            }
        };
        let sp = c.get("char", &[lh, dir as u32, pk], || art::chars::sprite(l, dir, pose));
        let left = xi - 16 + art::chars::set_back(dir, pose);
        let mut q = quad(sp, left, yi - 45 - z as i32);
        if swim {
            // wading: up to the thighs
            q.sh = 39;
            q.h = 39;
            q.y += 6
        } else {
            if c.deep {
                c.pool(xi, yi + 1, 12)
            } else {
                c.shadow(xi, yi - 1, 16)
            }
            c.cast(sp, left, yi - 1, false)
        }
        let yz = near.unwrap_or(yi);
        c.push(yz, q);
        if let Some(k) = tint {
            c.push(yz, q.flat(k))
        }
        if swim {
            let s = c.get("wake", &[], || {
                let mut im = Img::new(22, 5);
                im.ell(10.5, 2.0, 11.0, 2.4, 0x90e8fcff);
                im
            });
            c.push(yi + 1, quad(s, xi - 11, yi - 3))
        }
    }
    /// Somebody busy: the body, what they hold, and what comes off it.
    pub(super) fn act(c: &mut Dc, l: &Look, x: f32, y: f32, a: &art::life::Act, dir: Dir) {
        use art::life::Bit;
        let (xi, yi) = (x.round() as i32, y.round() as i32);
        Self::person(c, l, hash_look(l), x, y, a.lift as f32, a.dir, a.pose, false, None, None);
        let sit = matches!(a.pose, Pose::Sit | Pose::Reach(true, ..));
        let (m, top) = (if dir == Dir::Left { -1 } else { 1 }, yi - art::life::shoulder(l, sit) - a.lift);
        for it in &a.items {
            let sp = c.get("held", &[key(it.kind, &[]) as u32, it.f as u32], || art::life::tool(it.kind, it.f));
            let (w, h) = (sp.w as i32, sp.h as i32);
            c.push(yi + it.z, quad(sp, xi + it.x * m - w / 2, top + it.y - h / 2).flip(m < 0));
        }
        for p in &a.puffs {
            let wh = c.a.white;
            let k = p.k.fract();
            let (px, py) = (xi + p.x * m, top + p.y);
            let z = yi + 3;
            let fade = (((1.0 - k) * 230.0) as u32) << 24;
            match p.kind {
                Bit::Note => {
                    let sp = c.get("note", &[], || {
                        let mut im = Img::text(&["..###", "..#.#", "..#.#", "###.#", "###.."], &[('#', 0xf4e4b8)]);
                        im.outline();
                        im
                    });
                    c.push(17000, quad(sp, px + ((k * 9.0).sin() * 3.0) as i32, py - (k * 18.0) as i32).tint(fade | 0xffffff))
                }
                Bit::Steam => {
                    let s = 2 + (k * 3.0) as i32;
                    c.push(
                        z,
                        quad(wh, px + ((k * 7.0).sin() * 2.0) as i32, py - (k * 14.0) as i32)
                            .size(s, s)
                            .flat((((1.0 - k) * 110.0) as u32 * 0x1000000) | 0xf4f0ec),
                    )
                }
                Bit::Spark => {
                    let o = (k * 7.0) as i32;
                    c.push(z, quad(wh, px + o * m, py - o / 2).size(1, 1).flat(0xffffe090));
                    c.push(z, quad(wh, px - o * m / 2, py - o).size(1, 1).flat(0xfff0a040))
                }
                Bit::Drop => {
                    c.push(z, quad(wh, px + (k * 3.0) as i32 * m, py + (k * k * 13.0) as i32).size(1, 2).flat(fade | 0x90c8e0))
                }
                Bit::Chip => c.push(
                    z,
                    quad(wh, px + (k * 6.0) as i32 * m, py - 4 + ((k - 0.4) * (k - 0.4) * 24.0) as i32)
                        .size(2, 1)
                        .flat(fade | 0xd8b078),
                ),
                Bit::Ball => {
                    let q = if k < 0.5 { k * 2.0 } else { 2.0 - k * 2.0 };
                    if m > 0 {
                        c.push(
                            z + 8,
                            quad(wh, px + (q * 24.0) as i32, py - (q * (1.0 - q) * 44.0) as i32).size(4, 4).flat(0xffc85848),
                        );
                        c.push(
                            z + 9,
                            quad(wh, px + 1 + (q * 24.0) as i32, py - (q * (1.0 - q) * 44.0) as i32).size(1, 1).flat(0xfff0b0a0),
                        )
                    }
                }
                Bit::Crumb => {
                    c.push(z, quad(wh, px + (k * 5.0) as i32 * m, py + (k * k * 15.0) as i32).size(1, 1).flat(0xffe8d0a0))
                }
                Bit::Dust => {
                    let s = 2 + (k * 2.0) as i32;
                    c.push(
                        z,
                        quad(wh, px + (k * 5.0) as i32 * m, py - (k * 5.0) as i32)
                            .size(s, s - 1)
                            .flat((((1.0 - k) * 120.0) as u32 * 0x1000000) | 0xd8c8a8),
                    )
                }
            }
        }
    }
    /// An umbrella for the walk home.
    pub(super) fn brolly(c: &mut Dc, i: usize, x: f32, y: f32, l: &Look) {
        let sp = c.get("held", &[key("umbrella", &[]) as u32, i as u32 % 4], || art::life::tool("umbrella", i as u8 % 4));
        c.push(y as i32 + 2, quad(sp, x as i32 - 7, y as i32 - art::life::shoulder(l, false) - 26));
    }
    /// Somebody's plate and cup, on the table in front of them.
    pub(super) fn supper(c: &mut Dc, w: &World, i: usize, tx: i32, ty: i32, dir: Dir, drinking: bool) {
        let near = |x: i32, y: i32| {
            w.map(MapId::Inn).props.iter().any(|p| matches!(p.kind.as_str(), "table" | "counter") && p.covers(x, y))
        };
        let (v, (dx, dy)) = (
            dir.v(),
            match dir {
                Dir::Down => (3, 13),
                Dir::Up => (3, -9),
                Dir::Right => (12, 0),
                Dir::Left => (-6, 0),
            },
        );
        if !near(tx + v.0, ty + v.1) {
            return;
        }
        let (x, y) = (tx * 16 + dx, ty * 16 + dy);
        let z = (ty + v.1) * 16 + 15;
        let food = (w.day as usize + i) % 4;
        let sp = c.get("held", &[key("plate", &[]) as u32, food as u32], || art::life::tool("plate", food as u8));
        c.push(z, quad(sp, x, y));
        if !drinking {
            let m = c.get("held", &[key("mug", &[]) as u32, 0], || art::life::tool("mug", 0));
            c.push(
                z,
                quad(
                    m,
                    if matches!(dir, Dir::Down | Dir::Up) { x + 9 } else { x + 2 },
                    y - if matches!(dir, Dir::Down | Dir::Up) { 1 } else { 5 },
                ),
            )
        }
    }
    /// Friday at the Lantern Rest: paper lanterns, flags, and a good deal of light.
    pub(super) fn party(&self, w: &World, c: &mut Dc, t: f32) {
        let wh = c.a.white;
        let cols = [0xc85848u32, 0xe0b048, 0x5c9080, 0xe8dcc0];
        for (n, (ax, bx, y)) in
            [(16, 256, 34), (256, 592, 34), (16, 136, 88), (136, 344, 88), (344, 592, 88)].into_iter().enumerate()
        {
            let steps = (bx - ax) / 3;
            for i in 0..=steps {
                let q = i as f32 / steps as f32;
                let (x, yy) =
                    (ax + i * 3, y + (36.0 * q * (1.0 - q)) as i32 + ((t * 1.1 + q * 6.0 + n as f32).sin() * 0.7).round() as i32);
                c.push(16000, quad(wh, x, yy).size(3, 1).flat(0xff5a4038));
                if i % 4 == 2 {
                    let col = rgb(cols[(i as usize / 4 + n) % 4]);
                    for k in 0..4 {
                        c.push(16001, quad(wh, x - 1 + k / 2, yy + 1 + k).size(5 - k / 2 * 2 - k % 2, 1).flat(col))
                    }
                }
            }
        }
        for (i, x) in [72, 190, 300, 410, 520].into_iter().enumerate() {
            let y = 52 + (i as i32 % 2) * 8 + ((t * 1.3 + i as f32).sin() * 0.8).round() as i32;
            let sp = c.get("plamp", &[i as u32 % 3], || {
                let k = ramp([0xe07848, 0xe8b850, 0xc85858][i % 3]);
                let mut im = Img::new(13, 18);
                im.rect(6, 0, 1, 3, rgb(0x5a4038));
                im.ell(6.5, 9.0, 5.5, 6.0, k[2]);
                im.ell(6.0, 8.5, 3.6, 5.0, k[4]);
                im.ell(6.0, 9.0, 1.8, 3.4, rgb(0xfff4c8));
                im.rect(4, 2, 5, 2, k[0]);
                im.rect(4, 14, 5, 2, k[0]);
                im.rect(6, 16, 1, 2, rgb(0xe8c860));
                im
            });
            c.push(16002, quad(sp, x - 6, y));
            c.light(x, y + 22, 74, 0xffc078, 210);
        }
        // confetti when the glasses go up
        if w.cheer > 0.0 {
            let k = (2.4 - w.cheer) / 2.4;
            for i in 0..80 {
                let (x, y) = (20 + (hash(i, 3, 91) % 560) as i32, 40 + (hash(i, 5, 91) % 130) as i32);
                c.push(
                    16500,
                    quad(wh, x + ((t * 4.0 + i as f32).sin() * 3.0) as i32, y + (k * 90.0) as i32)
                        .size(2, 1 + (i + (t * 8.0) as i32) % 2)
                        .flat(rgb(cols[i as usize % 4])),
                )
            }
        }
    }
    /// Scenery, floods and fireworks belonging to a story scene.
    pub(super) fn staging(&mut self, w: &World, s: &sim::event::Scene, c: &mut Dc, season: usize, t: f32) {
        let wh = c.a.white;
        let fr = (t * 5.0) as u32 % 2;
        self.horror(c, s, t);
        for e in &s.extras {
            let k = key(&e.kind, &[]) as u32;
            if e.kind == "handlamp" {
                let sp = c.get("handlamp", &[], art::props::handlamp);
                let (x, y) = (e.x as i32, e.y as i32);
                c.push(y - 4, quad(sp, x - sp.w as i32 / 2, y - sp.h as i32));
                c.light(x, y - 6, 34, 0xffc870, 190);
                continue;
            }
            if e.kind == "goat" {
                let chew = (t * 2.0) as u32 % 2 == 1;
                let sp = c.get("bailiff", &[chew as u32], || art::props::bailiff(chew));
                c.shadow(e.x as i32, e.y as i32, 20);
                c.push(e.y as i32, quad(sp, e.x as i32 - 12, e.y as i32 - 21));
                continue;
            }
            let sp = c.get("prop", &[k, 0, season as u32, fr, 1, 0], || art::props::prop(&e.kind, 0, season, fr as u8, true, ""));
            let bob = if matches!(e.kind.as_str(), "boat" | "rowboat" | "ship") && !w.frozen(w.p.map) {
                ((t * 1.3).sin() * 1.4).round() as i32
            } else {
                0
            };
            // somebody may be sitting on it
            let back = if e.kind == "bench" { 12 } else { -2 };
            c.push(e.y as i32 - back, quad(sp, e.x as i32 - sp.w as i32 / 2, e.y as i32 + 3 - sp.h as i32 + bob));
            if e.kind == "mare" {
                c.shadow(e.x as i32 - 2, e.y as i32, 44)
            }
            if matches!(e.kind.as_str(), "campfire" | "brewpot") {
                c.light(e.x as i32, e.y as i32 - 10, 70, 0xffa050, 220)
            }
        }
        if let Some((y, _)) = s.flood {
            self.stir = true;
            let wf = (t * 2.6) as u32 % 8;
            let m = w.map(w.p.map);
            for tx in (c.cx.div_euclid(16)).max(0)..=((c.cx + c.w) / 16).min(m.w - 1) {
                let edge = y + (tx as f32 * 0.9).sin() * 5.0 + (tx as f32 * 0.37 + t * 0.9).sin() * 3.0;
                let mut yy = edge as i32;
                let sp = c.get("liq", &[0, wf], || art::terrain::liquid(0, wf as u8));
                c.push(-20000, quad(wh, tx * 16, yy - 2).size(16, 2).flat(0x90f0f4ec));
                while yy < c.cy + c.h {
                    let h = 16 - yy.rem_euclid(16);
                    let part = Sp {
                        x: sp.x + (tx % 4) as i16 * 16,
                        y: sp.y + (yy.div_euclid(16) % 4) as i16 * 16 + yy.rem_euclid(16) as i16,
                        w: 16,
                        h: h as u16 as _,
                    };
                    c.push(-20000, quad(part, tx * 16, yy));
                    yy += h;
                }
            }
        }
        if s.confetti {
            self.stir = true;
            let cols = [0xc85848u32, 0xe0b048, 0x5c9080, 0xe8dcc0];
            for i in 0..90 {
                let x =
                    c.cx + ((hash(i, 3, 91) % 2000) as i32 + ((t * 2.0 + i as f32).sin() * 6.0) as i32 - c.cx).rem_euclid(c.w);
                let y =
                    c.cy + ((hash(i, 5, 91) % 2000) as i32 + (t * (24.0 + (i % 5) as f32 * 5.0)) as i32 - c.cy).rem_euclid(c.h);
                let f = (t * 6.0) as u32 + i as u32;
                c.push(16500, quad(wh, x, y).size(1 + (f % 2) as i32, 2 - (f % 2) as i32).flat(rgb(cols[i as usize % 4])));
            }
        }
        if s.fireworks {
            self.stir = true;
            for b in 0..4i32 {
                let q = t * 0.42 + b as f32 * 0.27;
                let (n, k) = (q as i32, q.fract());
                let x = c.cx + 40 + (hash(b, n, 61) % (c.w as u32 - 80)) as i32;
                let y = c.cy + 26 + (hash(b, n, 62) % (c.h as u32 / 3)) as i32;
                let col = [0xf0c060u32, 0xe07858, 0x90c8a8, 0xf4e8c8][((n + b) % 4) as usize];
                if k < 0.25 {
                    let r = k / 0.25;
                    c.push(16600, quad(wh, x, c.cy + c.h - ((c.cy + c.h - y) as f32 * r) as i32).size(1, 4).flat(0xffffe8b0));
                    continue;
                }
                let r = (k - 0.25) / 0.75;
                let fade = ((1.0 - r) * 255.0) as u32;
                for ring in 0..2 {
                    for i in 0..18 {
                        let a = i as f32 * 0.349 + ring as f32 * 0.17;
                        let d = (1.0 - (1.0 - r).powi(3)) * (62.0 - ring as f32 * 24.0);
                        let sz = if r < 0.55 { 3 } else { 2 };
                        c.push(
                            16600,
                            quad(wh, x + (a.cos() * d) as i32, y + (a.sin() * d * 0.9 + r * r * 16.0) as i32)
                                .size(sz, sz)
                                .flat(fade << 24 | col),
                        );
                    }
                }
                c.light(x, y, 120, mix(rgb(col), 0xffffffff, 0.4) & 0xffffff, ((1.0 - r) * 420.0).min(255.0) as i32);
            }
        }
    }
    /// Everybody in sight: neighbours, guests and you, or the actors if a scene is on.
    pub(super) fn people(&mut self, w: &World, c: &mut Dc, t: f32) {
        if w.p.map == MapId::Inn && w.inn_party() && w.scene.is_none() {
            self.party(w, c, t);
            if w.cheer > 0.0 {
                self.stir = true
            }
        }
        let id = w.p.map;
        let step = |walk: f32| ((walk / 9.0) as u32 % 4) as u8;
        let blink = |i: u32| ((t * 4.0) as u32 + i * 7) % 17 == 0;
        if let Some(s) = &w.scene {
            for (i, a) in s.actors.iter().enumerate() {
                let l = look_of(w, &a.id);
                if self.duellist(c, s, a, &l) {
                    continue;
                }
                let pose = if a.moving {
                    Pose::Walk(step(a.walk))
                } else if blink(i as u32) && a.dir == Dir::Down {
                    Pose::Blink
                } else {
                    Pose::Walk(0)
                };
                if let (Some((d, to)), false) = (a.act, a.moving) {
                    self.stir = true;
                    let at = ((a.x / 16.0) as i32, (a.y / 16.0) as i32);
                    let sit = w.seat_at(id, at.0, at.1).is_some() || s.seat_at(at);
                    let me = if d == sim::life::Doing::Light {
                        w.lamps.climb
                    } else if matches!(d, sim::life::Doing::Dance | sim::life::Doing::Cheer) {
                        t
                    } else {
                        t + i as f32 * 2.37
                    };
                    Self::act(c, &l, a.x, a.y, &art::life::act(d, to, sit, me), to);
                } else {
                    Self::person(c, &l, hash_look(&l), a.x, a.y, 0.0, a.dir, pose, false, None, None)
                }
                // one each, out of Mrs Pell's trunk
                if s.id == "late_umbrellas" && w.flag("umbrellas_out") && a.id != "isolde" {
                    Self::brolly(c, i, a.x, a.y, &l)
                }
                // the town, coming over the ice with a lamp each, or up the hill on the night of the frost
                if s.id == "fen_lamps" && !matches!(a.id.as_str(), "hobb" | "liss")
                    || s.id == "hill_frost" && w.flag("frost_lamps") && s.night
                {
                    let sp = c.get("handlamp", &[], art::props::handlamp);
                    let (x, y) = (a.x as i32, a.y as i32);
                    let dx = match a.dir {
                        Dir::Left => -4,
                        Dir::Right => 4,
                        _ => 8,
                    };
                    c.push(y + 1, quad(sp, x + dx - 3, y - 17 + (a.moving && step(a.walk) % 2 == 1) as i32));
                    c.light(x + dx, y - 12, 48, 0xffc870, 200)
                }
                if let Some((ch, _)) = a.emote {
                    emote(c, ch, a.x as i32, a.y as i32 - 52)
                }
            }
        } else {
            let living = [(w.lodger(), sim::hunter::HUNTER), (w.ward(), sim::stay::WARD)];
            for (k, (n, who)) in living.into_iter().enumerate() {
                let Some(n) = n.filter(|n| n.map == id) else { continue };
                let l = look_of(w, who);
                self.stir |= n.moving;
                let pose = match n.moving {
                    true => Pose::Walk(step(n.walk)),
                    _ if blink(3 + k as u32 * 4) && n.dir == Dir::Down => Pose::Blink,
                    _ => Pose::Walk(0),
                };
                if sim::stay::seated(n) {
                    self.stir = true;
                    let doing = art::life::act(sim::life::Doing::Eat, n.dir, true, t + k as f32 * 1.7);
                    Self::act(c, &l, n.x, n.y, &doing, n.dir)
                } else {
                    Self::person(c, &l, hash_look(&l), n.x, n.y, 0.0, n.dir, pose, false, None, None)
                }
            }
            if id == MapId::School {
                for (k, who, (x, y)) in w.pupils() {
                    let l = look_of(w, who);
                    self.stir = true;
                    let doing = art::life::act(sim::life::Doing::Learn, Dir::Up, true, t + k as f32 * 2.1);
                    Self::act(c, &l, x as f32 * 16.0 + 8.0, y as f32 * 16.0 + 13.0, &doing, Dir::Up)
                }
            }
            if w.lodger().is_some() {
            } else if let Some((_, at, dir)) = w.guest().filter(|g| g.0 == id) {
                let l = look_of(w, sim::hunter::HUNTER);
                let near = (w.p.x - at.0 as f32 * 16.0 - 8.0, w.p.y - at.1 as f32 * 16.0 - 12.0);
                let dir = match near {
                    (x, y) if x * x + y * y > 48.0 * 48.0 => dir,
                    (x, y) if x.abs() > y.abs() => {
                        if x > 0.0 {
                            Dir::Right
                        } else {
                            Dir::Left
                        }
                    }
                    (_, y) => {
                        if y > 0.0 {
                            Dir::Down
                        } else {
                            Dir::Up
                        }
                    }
                };
                let pose = if blink(3) && dir == Dir::Down { Pose::Blink } else { Pose::Walk(0) };
                Self::person(
                    c,
                    &l,
                    hash_look(&l),
                    at.0 as f32 * 16.0 + 8.0,
                    at.1 as f32 * 16.0 + 12.0,
                    0.0,
                    dir,
                    pose,
                    false,
                    None,
                    None,
                )
            }
            if let Some(f) = w.mine.as_ref().filter(|_| id == MapId::Mine).and_then(|m| m.friend.as_ref()) {
                self.stir = true;
                let l = look_of(w, sim::hunter::HUNTER);
                let pose = if f.swing > 0.0 {
                    Pose::Swing(((0.3 - f.swing) * 10.0) as u8 % 3)
                } else if f.moving {
                    Pose::Walk(step(f.walk))
                } else if f.out > 0.0 {
                    Pose::Work(0, 3, 4, 7, 2)
                } else {
                    Pose::Walk(0)
                };
                Self::person(c, &l, hash_look(&l), f.x, f.y, 0.0, f.dir, pose, false, None, None);
                Self::cats_eyes(c, &l, (f.x, f.y, 0.0), f.dir, pose, (0.0, 0.0));
                if f.out > 0.0 {
                    let held = super::duel::Held {
                        at: (f.x, f.y, 0.0),
                        dir: f.dir,
                        left: f.swing / 0.3,
                        spin: false,
                        down: false,
                        ready: true,
                    };
                    self.silver(c, held)
                }
            }
            for (i, n) in w.npcs.iter().enumerate() {
                if n.map != id || w.npc_hidden(i) || w.private(i) {
                    continue;
                }
                if w.asleep(i) {
                    // tucked in, with only a head to show for it
                    let (x, y) = (n.tile().0 * 16, n.tile().1 * 16);
                    let lk = &w.look(i);
                    let sp = c.get("abed", &[hash_look(lk)], || {
                        let mut im = art::chars::sprite(lk, Dir::Down, Pose::Blink);
                        let top = 45 - art::life::shoulder(lk, false) - 14;
                        im = im.crop(5, top.max(0), 22, 17);
                        im
                    });
                    c.push((y + 32) + 1, quad(sp, x - 3, y - 11));
                    let k = (t * 0.6 + i as f32 * 0.4) % 1.0;
                    if k < 0.7 {
                        if let Some(g) = art::font::GLYPHS.get(&'z') {
                            let s = c.get("g", &['z' as u32], || g.clone());
                            c.push(17001, quad(s, x + 12 + (k * 5.0) as i32, y - 10 - (k * 12.0) as i32).flat(0xd0f4ecdc))
                        }
                    }
                    continue;
                }
                if !c.near(n.x as i32 - 24, n.y as i32 - 60, 48, 70) {
                    continue;
                }
                let l = &w.look(i);
                let (tx, ty) = n.tile();
                let me = t + i as f32 * 2.37; // nobody keeps time with anybody else
                let wet = id.outdoor() && w.raining();
                if let Some((d, dir)) = w.doing(i) {
                    let sit = w.seat_at(id, tx, ty).is_some();
                    // partners, and a toast, are the exceptions
                    let me = if matches!(d, sim::life::Doing::Dance | sim::life::Doing::Cheer) {
                        t + (tx / 2) as f32 * 0.0
                    } else {
                        me
                    };
                    let turned = n.dir != dir && d.idle(); // somebody has their attention
                    let mut a = art::life::act(d, if n.pause > 0.0 || turned { n.dir } else { dir }, sit, me);
                    if n.pause > 0.0 {
                        a.items.clear();
                        a.puffs.clear();
                        a.lift = 0;
                        a.pose = if sit { Pose::Sit } else { Pose::Walk(0) }
                    }
                    if a.pose == Pose::Walk(0) && a.dir == Dir::Down && blink(i as u32) {
                        a.pose = Pose::Blink
                    }
                    Self::act(c, l, n.x, n.y, &a, dir);
                    if wet && !sit && !matches!(d, sim::life::Doing::Fish) {
                        Self::brolly(c, i, n.x, n.y, l)
                    }
                    if sit && w.inn_evening() && id == MapId::Inn {
                        Self::supper(c, w, i, tx, ty, dir, a.items.iter().any(|q| q.kind == "mug"))
                    }
                    // the odd word reaches you
                    if d == sim::life::Doing::Chat && n.pause <= 0.0 && me % 9.0 < 1.6 {
                        emote(c, if id == MapId::Inn && i % 3 == 0 { '♥' } else { '~' }, n.x as i32, n.y as i32 - 52)
                    }
                } else {
                    if n.moving {
                        self.stir = true
                    }
                    let pose = if n.moving {
                        Pose::Walk(step(n.walk))
                    } else if blink(i as u32) && n.dir == Dir::Down {
                        Pose::Blink
                    } else {
                        Pose::Walk(0)
                    };
                    Self::person(c, l, hash_look(l), n.x, n.y, 0.0, n.dir, pose, false, None, None);
                    if wet {
                        Self::brolly(c, i, n.x, n.y, l)
                    }
                }
                // somebody with something on their mind
                let sign = if w.bubbles.iter().any(|b| b.npc == i) {
                    None
                } else if w.errand_with(i).is_some() {
                    Some(c.get("errand", &[], || {
                        sign(
                            &[".cccccc.", "cwwwwwwc", "cwllllwc", "cwwwwwwc", "cwlllwwc", "cwwwwwwc", ".cccccc."],
                            &[('c', 0xc89858), ('w', 0xf8ecd0), ('l', 0x8a6040)],
                        )
                    }))
                } else if w.ready_tale(i).is_some() {
                    Some(c.get("mind", &[], || {
                        sign(
                            &[".yyyyyyy.", "yyyyyyyyy", "yy#yy#y#y", "yyyyyyyyy", ".yyyyyyy.", "...yyy...", "....y...."],
                            &[('y', 0xf0c860), ('#', 0x5a3828)],
                        )
                    }))
                } else {
                    None
                };
                if let Some(sp) = sign {
                    c.push(17002, quad(sp, n.x as i32 - 5, n.y as i32 - 58 + ((t * 2.0).sin() * 1.5) as i32))
                }
                if let Some(e) = self.emotes.iter().find(|e| e.0 == i) {
                    emote(c, e.1, n.x as i32, n.y as i32 - 52)
                } else if w.dom() == DATA.npcs[i].birthday.1 && w.season() == DATA.npcs[i].birthday.0 && n.met && !n.gifted {
                    emote(c, '★', n.x as i32, n.y as i32 - 52)
                }
                if DATA.npcs[i].id == "vesper" {
                    c.light(n.x as i32, n.y as i32 - 18, 60, 0xc8b0ff, 170)
                }
            }
        }
        if self.hide_player || w.scene.as_ref().is_some_and(|s| s.absent) {
            return self.pets(w, c, t);
        }
        // the player
        let p = &w.p;
        let l = p.avatar.look();
        let lh = hash_look(&l);
        // tools and raised hands go with the shoulders
        let high = art::life::shoulder(&l, false) - 20;
        let mut pose = if p.moving {
            Pose::Walk(step(p.walk))
        } else if blink(3) && p.dir == Dir::Down {
            Pose::Blink
        } else {
            Pose::Walk(0)
        };
        if p.z > 0.0 {
            pose = Pose::Walk(1)
        }
        if p.seat.is_some() && p.act.is_none() {
            Self::act(
                c,
                &l,
                p.x,
                p.y,
                &art::life::act(
                    if w.cheer > 0.0 && id == MapId::Inn { sim::life::Doing::Cheer } else { sim::life::Doing::Idle },
                    p.dir,
                    true,
                    t,
                ),
                p.dir,
            );
            return self.pets(w, c, t);
        }
        if p.dance > 0.0 && p.act.is_none() {
            self.stir = true;
            Self::act(c, &l, p.x, p.y, &art::life::act(sim::life::Doing::Dance, Dir::Right, false, t), Dir::Right);
            return self.pets(w, c, t);
        }
        let mut lean = (0.0, 0.0);
        let mut held: Option<(Sp, i32, i32, bool, i32)> = None;
        if let Some(a) = &p.act {
            let k = (a.t / a.dur).clamp(0.0, 0.999);
            match &a.kind {
                ActKind::Eat(i) | ActKind::Hold(i) => {
                    let sp = c.get("item", &[i.0 as u32], || art::items::icon(*i));
                    if matches!(a.kind, ActKind::Hold(_)) {
                        pose = Pose::Hold;
                        held = Some((sp, -8, -54 - high, false, 2))
                    } else {
                        // up to the mouth, two bites and a swallow
                        let bites = [0, 1, 2, 3][(k * 4.0) as usize % 4];
                        let up = [0, 6, 5, 6][bites];
                        let (q, x, y) = carry(p.dir, None, up);
                        pose = q;
                        let left = Sp { h: (sp.h as i32 - bites as i32 * 4).max(4) as _, y: sp.y + (bites * 4) as i16, ..sp };
                        if bites < 3 {
                            held = Some((left, x, y - high + bites as i32 * 4, false, if p.dir == Dir::Up { -1 } else { 2 }))
                        } else {
                            pose = if p.dir == Dir::Down { Pose::Blink } else { Pose::Walk(0) }
                        }
                        if bites > 0 && p.dir != Dir::Up {
                            self.stir = true;
                            let wh = c.a.white;
                            let m = if p.dir == Dir::Down { 0 } else { p.dir.v().0 * 6 };
                            for n in 0..3 {
                                let q = (k * 4.0 + n as f32 * 0.33).fract();
                                let (cx, cy) = (p.x as i32 + m + (n - 1) * 3, p.y as i32 - 26 - high + (q * 14.0) as i32);
                                c.push(p.y as i32 + 3, quad(wh, cx, cy).size(1, 1).flat(0xffe8d0a0))
                            }
                        }
                    }
                }
                ActKind::Strike(..) | ActKind::Swing(_) => {}
                ActKind::Spell => pose = Pose::Hold,
                ActKind::Pet => pose = Pose::Swing(2),
                ActKind::Sleep => pose = Pose::Blink,
            }
        } else if let Some(fi) = &w.fishing {
            pose = if fi.phase == Phase::Caught {
                Pose::Hold
            } else {
                let (a, b, _) = super::angling::grip(p.dir, fi.phase);
                Pose::Reach(false, a.0, a.1, b.0, b.1)
            };
            if let (Phase::Caught, Some(s)) = (&fi.phase, &fi.got) {
                let sp = c.get("item", &[s.id.0 as u32], || art::items::icon(s.id));
                held = Some((sp, -8, -54 - high, false, 2))
            }
        } else if let Some(h) = p.held().filter(|_| p.charge <= 0.0) {
            if h.id.def().cat != Cat::Tool && !p.swim && w.scene.is_none() && !(p.z > 0.0) && h.giftable() {
                let sp = c.get("item", &[h.id.0 as u32], || art::items::icon(h.id));
                // in both hands, in front of you
                let (q, x, y) = carry(p.dir, p.moving.then(|| step(p.walk)), 0);
                pose = q;
                let bob = (p.moving && step(p.walk) % 2 == 1) as i32;
                held = Some((sp, x, y - high - bob, false, if p.dir == Dir::Up { -1 } else { 1 }))
            }
        }
        // down to a plant and up again, or a hand held out over the furrow
        if p.stoop > 0.0 && p.act.is_none() && p.charge <= 0.0 && !p.swim && p.z <= 0.0 {
            let k = 1.0 - p.stoop / sim::world::STOOP;
            let deep = p.stoop_at.1.is_some();
            let low = if k < 0.65 { 2 } else { 1 };
            if deep || k < 0.7 {
                let y = if deep { 4 + low * 2 } else { 5 };
                pose = match p.dir {
                    // on the move the legs go on walking
                    Dir::Left | Dir::Right if p.moving => Pose::Stride(step(p.walk), 7, y, 9, y + 1),
                    _ if p.moving => Pose::Stride(step(p.walk), -3, y, 4, y + 1),
                    Dir::Left | Dir::Right => Pose::Work(if deep { low } else { 1 }, 8, y, 6, y),
                    _ if deep => Pose::Work(low, -2, y, 3, y),
                    _ => Pose::Work(1, -4, 6, 3, 8),
                };
                held = None
            }
        }
        if w.scene.is_none() && !p.swim {
            if let Some(q) = fight::wield(c, w, &l, t) {
                pose = q
            }
            if let Some((q, x, y)) = tools::work(c, w, &l, t) {
                (pose, lean) = (q, (x as f32, y as f32))
            }
        }
        let hurt = p.hurt > 0.0 && (p.hurt * 12.0) as i32 % 2 == 0;
        let (px, py) = (p.x.round() as i32, p.y.round() as i32);
        if let Some((sp, dx, dy, fl, z)) = held {
            if z < 0 {
                c.push(py - 1, quad(sp, px + dx, py + dy - p.z as i32).flip(fl))
            }
        }
        Self::person(
            c,
            &l,
            lh,
            p.x + lean.0,
            p.y + lean.1,
            p.z,
            p.dir,
            pose,
            p.swim && p.z <= 0.0,
            if hurt { Some(0xa0ff6060) } else { None },
            // chopping sideways, in front of the leaves rather than up among them
            matches!((pose, p.dir), (Pose::Work(..), Dir::Left | Dir::Right)).then(|| tools::beside(p.y)),
        );
        if let Some((sp, dx, dy, fl, z)) = held {
            if z >= 0 {
                c.push(py + 1, quad(sp, px + dx, py + dy - p.z as i32).flip(fl))
            }
        }
        if p.charge >= 1.0 {
            for (x, y) in sim::player::charge_area(p.charge as u8, w.target_tile(None), p.dir) {
                let sp = c.get("charge", &[], || {
                    let mut im = Img::new(16, 16);
                    im.rect(1, 1, 14, 14, 0x50fff0a0);
                    im
                });
                c.push(-28500, quad(sp, x * 16, y * 16))
            }
        }
        self.pets(w, c, t)
    }
}

/// Something held in both hands before the chest, `up` pixels higher on its way to the mouth: the pose, and where its
/// picture goes from the feet of somebody of middling height.
fn carry(dir: Dir, step: Option<u8>, up: i32) -> (Pose, i32, i32) {
    let y = (8 - up) as i8;
    let (l, r, x) = match dir {
        Dir::Left | Dir::Right => ((6, y), (7, y), if dir == Dir::Right { -1 } else { -15 }),
        _ => ((-4, y), (5, y), -8),
    };
    let pose = match step {
        Some(f) => Pose::Stride(f, l.0, l.1, r.0, r.1),
        None => Pose::Reach(false, l.0, l.1, r.0, r.1),
    };
    (pose, x, -23 - up)
}

pub(super) fn hash_look(l: &Look) -> u32 {
    let k = key(&format!("{l:?}"), &[]);
    (k ^ k >> 32) as u32
}

/// What is in the little black bottle turns his eyes green, and they shine.
const LIT: [u32; 2] = [0x3cff6c, 0xe0a428];

/// What somebody looks like today, in the coat they'd wear and with the sword where it is.
pub fn look_of(w: &World, id: &str) -> Look {
    if id == sim::hunter::HUNTER {
        let mut l = sim::data::parse_look(sim::event::stranger(id).unwrap().2);
        if w.hunting() {
            l.eye = LIT[0]
        }
        // one sword or the other is in his hand or on his back, never both
        if w.sword_out() {
            for a in l.acc.iter_mut().filter(|a| *a == "twoswords") {
                *a = "onesword".into()
            }
        }
        return w.stranger_look(l);
    }
    if id == "player" {
        return w.p.avatar.look();
    }
    sim::data::npc_ix(id)
        .map(|i| w.look(i))
        .or_else(|| sim::event::stranger(id).map(|s| w.stranger_look(sim::data::parse_look(s.2))))
        .unwrap_or_else(|| w.p.avatar.look())
}

/// The empty bubble for a sign over somebody's head.
pub(super) fn bubble(w: i32, h: i32) -> Img {
    let mut im = Img::new(w, h);
    im.rect(1, 1, w - 2, h - 6, rgb(0xfffaf0));
    im.rect(w / 2 - 3, h - 5, 6, 2, rgb(0xfffaf0));
    im.rect(w / 2 - 1, h - 3, 2, 1, rgb(0xfffaf0));
    im.outline();
    im
}

/// A sign over somebody's head.
pub(super) fn emote(c: &mut Dc, ch: char, x: i32, y: i32) {
    let b = c.get("emo", &[], || bubble(16, 18));
    c.push(17000, quad(b, x - 8, y));
    let col = match ch {
        '!' => 0xffd84040,
        '♥' => 0xfff05070,
        '★' => 0xfff0b020,
        _ => 0xff4a3040,
    };
    if let Some(g) = art::font::GLYPHS.get(&ch) {
        let s = c.get("g", &[ch as u32], || g.clone());
        c.push(17001, quad(s, x - s.w as i32 / 2, y + 3).flat(col))
    }
}

/// A small outlined picture that hovers over somebody's head.
fn sign(rows: &[&str], cols: &[(char, u32)]) -> Img {
    let mut m = Img::text(rows, cols);
    m.outline();
    m
}
