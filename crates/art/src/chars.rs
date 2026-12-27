//! People: walking sprites (32x42) and three-quarter dialogue portraits (96x96).
//! Build, face shape, eye shape and signature garments all come from tags on `Look::acc`,
//! so each villager has their own silhouette rather than a recoloured template.
use crate::canvas::*;
use sim::data::Look;
use sim::Dir;

pub const CW: i32 = 32;
pub const CH: i32 = 42;
pub const PW: i32 = 96;
pub const PH: i32 = 96;

#[derive(Copy, Clone, PartialEq, Eq, Hash, Debug)]
pub enum Pose { Walk(u8), Swing(u8), Hold, Sit, Blink }

fn feminine(l: &Look) -> bool {
    matches!(l.hair.as_str(), "ponytail" | "long" | "bob" | "bun" | "braid" | "pigtails" | "afro" | "updo" | "messybun" | "crownbraid" | "wild" | "locs" | "flow") || l.top == "dress"
}

// ------------------------------------------------------------------ sprites

/// Sprite proportions for a build: (head start, torso height, half shoulder, half waist, half hip)
fn body(b: &str) -> (i32, i32, i32, i32, i32) {
    match b {
        "child" => (13, 7, 4, 4, 4), "elder" => (9, 9, 5, 4, 5), "tall" => (4, 10, 5, 4, 4), "lanky" => (4, 10, 4, 3, 4),
        "petite" => (8, 8, 4, 3, 4), "broad" => (5, 10, 7, 5, 5), "stout" => (7, 10, 6, 7, 6), "stocky" => (7, 9, 6, 5, 5), _ => (6, 9, 5, 4, 4),
    }
}

fn strands(im: &mut Img, col: u32, crown: (f32, f32), size: f32) {
    let r = ramp(col);
    let base = rgb(col);
    let s = im.clone();
    for y in 0..im.h { for x in 0..im.w {
        if s.get(x, y) != base { continue }
        let (dx, dy) = (x as f32 - crown.0, y as f32 - crown.1);
        let d = (dx * dx + dy * dy).sqrt() / size;
        let a = (dx.atan2(dy + size * 0.35) * size * 0.75) as i32;
        let st = hash(a, 0, col) % 6;
        let edge = !s.on(x, y + 1) || !s.on(x + 1, y);
        let c = if d > 0.42 && d < 0.72 && dx < size * 0.25 && dy < size * 0.3 { if st < 2 { r[4] } else { r[3] } }
            else if edge { r[1] } else if d > 1.35 { if st < 2 { r[0] } else if st < 4 { r[1] } else { base } }
            else if st == 0 { r[1] } else if dx > size * 0.7 { r[1] } else { base };
        im.set(x, y, c);
    } }
}

/// One character frame. `Dir::Left` is produced by mirroring `Dir::Right`.
pub fn sprite(l: &Look, dir: Dir, pose: Pose) -> Img {
    if dir == Dir::Left { return sprite(l, Dir::Right, pose).flip() }
    let mut im = Img::new(CW, CH);
    let has = |s: &str| l.has(s);
    let (h0, th, sh, wa, hip) = body(&l.build);
    let child = l.build == "child";
    let (side, back) = (dir == Dir::Right, dir == Dir::Up);
    let walking = matches!(pose, Pose::Walk(_));
    let f = if let Pose::Walk(f) = pose { f % 4 } else { 0 };
    let step = walking && f % 2 == 1;
    let bob = if step { -1 } else { 0 };
    let c = 16;
    let hy = h0 + bob; // crown of the skull
    let hh = if child { 11 } else { 11 };
    let ny = hy + hh; // neck
    let ty = ny + if child { 1 } else { 2 }; // shoulders
    let gy = CH - 3;
    let ly = ty + th;
    let lean = (l.build == "elder" && side) as i32;
    let (skin, top, bot, und) = (ramp(l.skin), ramp(l.topcol), ramp(l.bottom), ramp(l.under));
    let shoe = ramp(if has("tallboots") { 0x7a4a2c } else if l.bottom == 0x2a2a34 { 0x6a4a34 } else { 0x54382c });
    let accent = ramp(0xd84c48);
    let robe = l.top == "robe" || l.top == "dress";
    let hs = l.hair.as_str();

    // ---- behind the body: capes, long hair, wings, lute ----
    let cape = has("cape");
    let cc = ramp(if child { 0xd84c48 } else if hs == "wild" { 0x5a5468 } else { 0x38405a });
    if has("wings") && !back { wings(&mut im, ty, side) }
    if cape && !back { let w = sh + 1; for y in ty..ty + th + 5 { let k = (y - ty) / 5; let (a, b) = if side { (c - 5 - k - step as i32, c) } else { (c - w - k, c + w + k) }; for x in a..b { im.set(x, y, if (x + k) % 4 == 0 { cc[0] } else { cc[1] }) } } }
    if has("lute") && !back { im.thick(c as f32 - 7.0, ty as f32 + 9.0, c as f32 - 9.0, ty as f32 + 5.0, 2.5, ramp(0xc88848)[2]); if !side { im.line(c + 6, ty - 1, c + 9, ty - 6, ramp(0x7a4a30)[2]); im.rect(c + 8, ty - 8, 3, 2, ramp(0x7a4a30)[1]) } }
    let blen = match hs { "long" | "flow" => 21, "wild" => 19, "wavy" => 14, "locs" => 16, "bob" => 12, "curly" => 11, _ => 0 };
    let hair = rgb(l.haircol);
    if !back && blen > 11 {
        let mut h = Img::new(CW, CH);
        for y in 5..blen { let sp = match hs { "wild" => (y / 4) % 3, "flow" => (y - 5) / 6, "wavy" => (y / 3) % 2, _ => 0 }; if side { h.rect(c - 7 - sp - (step as i32 * (y > 13) as i32), hy + y, 6 + sp, 1, hair) } else { h.rect(c - 7 - sp, hy + y, 14 + sp * 2, 1, hair) } }
        let r = ramp(l.haircol);
        for y in 0..CH { for x in 0..CW { if h.on(x, y) { h.set(x, y, if x % 3 == 0 { r[0] } else { r[1] }) } } }
        im.blit(&h, 0, 0);
    }

    // ---- legs ----
    let boot = if has("tallboots") { 5 } else { 2 };
    let leg = |im: &mut Img, x: i32, off: i32, lift: i32, dark: bool, w: i32| {
        for y in ly..gy - lift { let t = (y - ly) as f32 / (gy - ly) as f32; let xx = x + (off as f32 * t).round() as i32; let sho = y >= gy - lift - boot; let r = if sho { &shoe } else { &bot }; for k in 0..w { im.set(xx + k, y, r[if dark { 1 - (k == w - 1) as usize } else if k == 0 && w > 3 { 3 } else if k == w - 1 { 1 } else { 2 }]) } }
        let xx = x + off; if side { im.rect(xx, gy - lift - 2, w + 1, 2, shoe[if dark { 1 } else { 2 }]) } im.rect(xx, gy - lift - 1, w + side as i32, 1, shoe[0]);
    };
    if side { let (a, b) = if walking { [(0, 0), (4, -4), (0, 0), (-4, 4)][f as usize] } else { (0, 0) }; leg(&mut im, c - 2, b, (b < 0) as i32, true, 4); leg(&mut im, c - 2, a, (a < 0) as i32, false, 4) }
    else { let w = if hip > 4 { 4 } else { 3 }; let (a, b) = if walking { [(0, 0), (2, 0), (0, 0), (0, 2)][f as usize] } else { (0, 0) }; leg(&mut im, c - 1 - w, 0, a, false, w); leg(&mut im, c + 1, 0, b, false, w); im.rect(c - 1, ly, 2, 2, bot[1]) }

    // ---- torso ----
    let main = match l.top.as_str() { "overalls" | "apron" => &und, _ => &top };
    let half = |y: i32| -> (i32, i32) { let t = y as f32 / th as f32; let v = if t < 0.55 { sh as f32 + (wa - sh) as f32 * t / 0.55 } else { wa as f32 + (hip - wa) as f32 * (t - 0.55) / 0.45 }; let v = v.round() as i32; if side { let d = (v * 2 / 3).max(3); (d + lean, d - (l.build == "stout" && t < 0.3) as i32) } else { (v, v) } };
    for y in 0..th { let (a, b) = half(y); let (a, b) = if y == 0 { (a - 1, b - 1) } else { (a, b) }; for x in -a..b { im.set(c + x, ty + y, if x >= b - 2 { main[1] } else if x == -a { main[3] } else if y == th - 1 { main[1] } else { main[2] }) } }
    let (wl, wr) = half(th - 1);
    if robe {
        let hem = gy - if l.top == "robe" { 1 } else { 4 };
        for y in ly - 2..hem { let k = (y - ly + 2) * 3 / 10; let sw = if step && y > hem - 5 { if f == 1 { 1 } else { -1 } } else { 0 }; let (a, b) = (c - wl - k, c + wr + k); for x in a..b { im.set(x + sw, y, if y == hem - 1 { und[2] } else if x > b - 3 { top[1] } else if (x - a) % 4 == 3 { top[1] } else if x == a { top[3] } else { top[2] }) } }
        if has("pattern") { for y in ly..hem - 1 { if (y - ly) % 4 == 1 { for x in 0..CW { if im.get(x, y) == top[2] && x % 3 != 0 { im.set(x, y, rgb(0xffe080)) } } } } }
    }
    let fc = if side { c + wr - 2 } else { c }; // front centre line
    if !back {
        match l.top.as_str() {
            "vest" => { let w = if side { 1 } else { 2 }; im.rect(fc - w, ty, w * 2, th, und[2]); im.rect(fc - w - 1, ty, 1, th, top[1]); if !side { im.rect(fc + w, ty, 1, th, top[0]); im.set(fc, ty + 4, und[0]); im.set(fc, ty + 7, und[0]) } }
            "coat" => { im.rect(fc - 1, ty, 2, th, und[2]); im.set(fc - 2, ty, top[4]); im.set(fc - 2, ty + 1, top[4]); im.set(fc - 2, ty + 2, top[3]); if !side { im.set(fc + 1, ty, top[3]); im.set(fc + 1, ty + 1, top[3]) } for y in 0..4 { im.rect(c - wl, ly + y, wl - 1, 1, top[2]); im.rect(c - wl, ly + y, 1, 1, top[3]); if !side { im.rect(c + 1, ly + y, wr - 1, 1, top[1]) } } }
            "overalls" => { let w = if side { 2 } else { sh - 1 }; im.rect(fc - w, ty + 3, w * 2, th - 3, top[2]); im.rect(fc + w - 2, ty + 3, 2, th - 3, top[1]); im.rect(c - wl, ty + 6, wl + wr, th - 6, top[2]); im.rect(c + wr - 2, ty + 6, 2, th - 6, top[1]); if !side { im.rect(fc - w, ty, 1, 4, top[3]); im.rect(fc + w - 1, ty, 1, 4, top[1]); im.set(fc - w, ty + 3, rgb(0xffd860)); im.set(fc + w - 1, ty + 3, rgb(0xffd860)); im.rect(fc - 1, ty + 5, 3, 1, top[0]) } }
            "apron" => { let w = if side { 2 } else { sh - 1 }; im.rect(fc - w, ty + 2, w * 2, th + 3, top[2]); im.rect(fc + w - 1, ty + 2, 1, th + 3, top[1]); if !side { im.set(fc - w, ty + 1, top[2]); im.set(fc + w - 1, ty + 1, top[2]); im.rect(fc - 2, ty + 7, 4, 1, top[0]) } im.rect(c - wl, ty + 6, wl + wr, 1, top[1]) }
            "sweater" => { for x in -wl..wr { let k = (x + 20) % 3; im.over(c + x, ty + 4 - (k == 1) as i32, top[4]); im.over(c + x, ty + 7 - (k == 0) as i32, top[4]) } im.rect(c - wl, ly - 1, wl + wr, 1, top[0]) }
            "robe" => { im.rect(fc, ty, 1, th + 5, und[2]); im.rect(c - wl, ly - 3, wl + wr, 1, und[2]); im.set(fc, ly - 3, rgb(0xffe080)) }
            "dress" => { im.rect(c - wl, ly - 3, wl + wr, 1, und[2]); if !side { im.rect(c - 3, ty, 6, 1, skin[2]); im.rect(c - 2, ty + 1, 4, 1, und[3]) } }
            _ => { im.set(fc - 1, ty, und[2]); im.set(fc, ty, und[2]); im.set(fc, ty + 3, top[0]); im.set(fc, ty + 6, top[0]) }
        }
    } else {
        match l.top.as_str() {
            "overalls" => { im.rect(c - wl, ty + 6, wl + wr, th - 6, top[2]); im.line(c - 3, ty, c + 1, ty + 6, top[1]); im.line(c + 2, ty, c - 2, ty + 6, top[2]) }
            "apron" => { im.rect(c - wl, ty + 6, wl + wr, 1, top[2]); im.rect(c - 2, ty + 7, 2, 3, top[2]); im.rect(c + 1, ty + 7, 2, 2, top[1]) }
            "coat" => { for y in 0..4 { im.rect(c - wl, ly + y, wl + wr, 1, top[2]); im.set(c, ly + y, top[0]) } im.rect(c - 2, ty + 5, 4, 1, top[0]) }
            _ => {}
        }
    }
    if has("plaid") { for y in 0..th { for x in -wl - 2..wr + 2 { let p = im.get(c + x, ty + y); if p == top[2] || p == top[1] { if y % 4 == 1 || (x + 20) % 4 == 1 { im.set(c + x, ty + y, rgb(if y % 4 == 1 && (x + 20) % 4 == 1 { 0xf0d8a8 } else { 0x7a2c30 })) } } } } }
    if has("suspenders") { let s = rgb(0x5a3c2c); if side { im.rect(c, ty, 1, th, s) } else { im.rect(c - 3, ty, 1, th, s); im.rect(c + 2, ty, 1, th, s) } }
    if has("belt") || has("toolbelt") || l.top == "vest" { im.rect(c - wl, ly - 1, wl + wr, 1, rgb(0x5a3828)); im.set(fc, ly - 1, rgb(0xf0c850)) }
    if has("toolbelt") { im.rect(c - wl - 1, ly, 3, 4, rgb(0x9a6438)); im.rect(c - wl, ly - 2, 1, 3, rgb(0xd8dce8)); if !side { im.rect(c + wr - 1, ly, 2, 3, rgb(0x7a4c2c)) } }
    if has("satchel") { im.line(c - 4, ty, c + 4, ly, rgb(0x6a4028)); im.rect(c + 3, ly - 2, 5, 5, rgb(0x9a5c34)); im.rect(c + 3, ly - 2, 5, 2, rgb(0xc07c48)); im.set(c + 5, ly, rgb(0xf0c850)) }
    if has("rope") { for k in 0..th + 1 { let x = c + 4 - k; im.set(x, ty + k, rgb(if k % 2 == 0 { 0xe8d0a0 } else { 0xb89868 })); im.set(x - 1, ty + k, rgb(0xd8bc88)) } }
    if has("patches") { im.rect(c - 3, ly + 1, 2, 2, rgb(0xb89060)); im.rect(c + 1, ty + 4, 2, 2, rgb(0x9a7a50)) }
    if (has("yarn")) && !back { im.ball(c as f32 - wl as f32, ly as f32 + 1.0, 2.4, 2.4, 0x60b0c8) }
    if cape && back { for y in ty..ty + th + 6 { let k = (y - ty) / 5; let sw = if step && y > ty + 8 { if f == 1 { 1 } else { -1 } } else { 0 }; for x in c - sh - k..c + sh + k { im.set(x + sw, y, if (x + k) % 4 == 0 { cc[1] } else if x > c + 2 { cc[1] } else { cc[2] }) } } }
    if has("wings") && back { wings(&mut im, ty, false) }

    // ---- arms ----
    let bare = has("bareforearms");
    let cut = if bare { 0.3 } else if has("rolled") { 0.5 } else { 0.76 };
    let wide = matches!(l.build.as_str(), "broad" | "stout" | "stocky") as i32;
    let slv = match l.top.as_str() { "vest" | "overalls" | "apron" => &und, _ => &top };
    let arm = |im: &mut Img, x0: f32, y0: f32, x1: f32, y1: f32, dark: bool| {
        for i in 0..=9 { let t = i as f32 / 9.0; let (x, y) = ((x0 + (x1 - x0) * t).round() as i32, (y0 + (y1 - y0) * t).round() as i32); let r = if t > cut { &skin } else { slv }; let k = 2 - dark as usize; let w = 2 + (wide > 0 && t < 0.75) as i32; im.rect(x, y, w, 2, r[k]); im.rect(x + w - 1, y, 1, 2, r[k - 1]); if cut < 0.7 && (t - cut).abs() < 0.08 { im.rect(x, y, w, 1, slv[3]) } }
    };
    let ya = ty as f32 + 1.0;
    let len = if child { 5.0 } else { th as f32 - 2.0 };
    let (xl, xr) = ((c - sh - 1 - wide) as f32, (c + sh - 1) as f32);
    match pose {
        Pose::Swing(k) => if side { let (x, y) = [(c as f32 - 5.0, -6.0), (c as f32 + 7.0, 0.0), (c as f32 + 6.0, 6.0)][k.min(2) as usize]; arm(&mut im, c as f32 - 1.0, ya, x, ya + y, false) }
            else { let y = [-8.0, 1.0, 6.0][k.min(2) as usize]; let i = if k == 0 { 0.0 } else { 3.0 }; arm(&mut im, xl, ya, xl + i, ya + y, false); arm(&mut im, xr, ya, xr - i, ya + y, true) },
        Pose::Hold => if side { arm(&mut im, c as f32 - 1.0, ya, c as f32 + 1.0, ya - 10.0, false) } else { arm(&mut im, xl, ya, xl - 1.0, ya - 9.0, false); arm(&mut im, xr, ya, xr + 1.0, ya - 9.0, true) },
        _ => { let s = if walking { [0.0, 1.0, 0.0, -1.0][f as usize] } else { 0.0 }; if side { arm(&mut im, c as f32 - 1.5, ya, c as f32 - 1.5 - s * 3.5, ya + len - s.abs(), false) } else { arm(&mut im, xl, ya, xl, ya + len - s, false); arm(&mut im, xr, ya, xr, ya + len + s, true) } }
    }
    if has("book") && !matches!(pose, Pose::Swing(_) | Pose::Hold) && !back { let x = if side { c } else { c - sh - 2 }; im.rect(x, ty + 5, 5, 5, rgb(0x4a78a8)); im.rect(x + 1, ty + 9, 4, 1, rgb(0xfff4e0)) }
    if has("magnifier") && !matches!(pose, Pose::Swing(_) | Pose::Hold) && !back { let x = if side { c + 2 } else { c + sh }; im.ell(x as f32 + 1.0, ty as f32 + 3.0, 2.4, 2.4, rgb(0xf0c850)); im.ell(x as f32 + 1.0, ty as f32 + 3.0, 1.3, 1.3, rgb(0xc8f0ff)) }

    // ---- neck, collars ----
    let hx = c + lean * 2 + side as i32;
    im.rect(hx - 2, ny - 1, 4, ty - ny + 2, skin[1]);
    im.rect(hx - 2, ny - 1, 1, ty - ny + 2, skin[2]);
    if !back && !matches!(l.top.as_str(), "sweater") { im.set(hx - 1, ty, skin[2]); im.set(hx, ty, skin[2]) }
    if l.top == "sweater" { im.rect(c - 3, ty - 1, 6, 2, top[3]); im.rect(c + 1, ty - 1, 2, 2, top[1]) }
    if has("neckerchief") { let r = ramp(match l.topcol { 0x2f6f8f => 0xe8a838, 0x4a6aa0 => 0xc84838, _ => 0x4a90a8 }); im.rect(c - 3, ty - 1, 6, 2, r[2]); im.rect(c + 1, ty - 1, 2, 2, r[1]); if !back { im.rect(fc - 1, ty + 1, 2, 2, r[3]) } }
    if has("scarf") { im.rect(c - 4, ty - 2, 8, 3, accent[2]); im.rect(c + 1, ty - 2, 3, 3, accent[1]); im.rect(c - 4, ty - 2, 5, 1, accent[3]); let x = if side { c - 5 - step as i32 } else { c - 4 }; im.rect(x, ty + 1, 2, 6, accent[2]); im.set(x, ty + 6, accent[4]) }
    if has("shawl") || has("capelet") { let r = if has("shawl") { ramp(0xd8c8e8) } else { ramp(if l.top == "robe" { 0x32285c } else { 0x4a2a6a }) }; for y in 0..5 { let w = sh - 1 + y * 2 / 3 + (y > 0) as i32; let w2 = if side { 4 } else { w }; for x in -w2..w2 { im.set(c + x, ty + y, if x > w2 - 3 { r[1] } else if y == 4 { if x % 2 == 0 { r[3] } else { 0 } } else { r[2] }) } } if !back { im.set(fc, ty + 1, rgb(0xffe080)) } }
    if !back {
        if has("stethoscope") { im.set(c - 2, ty + 1, rgb(0x3a4050)); im.set(c - 2, ty + 2, rgb(0x3a4050)); im.set(c - 1, ty + 3, rgb(0x3a4050)); im.rect(c - 1, ty + 4, 2, 2, rgb(0xe8f0f8)) }
        if has("bowtie") { im.rect(fc - 2, ty, 4, 2, accent[2]); im.set(fc, ty, accent[0]) }
        if has("medal") { im.rect(c - 3, ty + 3, 1, 1, accent[2]); im.rect(c - 3, ty + 4, 2, 2, rgb(0xffd850)) }
        if has("moon") || has("lanternpin") { im.rect(fc - 1, ty + 2, 2, 2, rgb(0xffe890)) }
        if has("beads") { for x in [-2, 0, 2] { im.set(c + x, ty + 1 + (x == 0) as i32, rgb(if x == 0 { 0xe05048 } else { 0x50b8b0 })) } }
        if has("pearls") { for x in -2..2 { im.set(c + x, ty, rgb(if x % 2 == 0 { 0xffffff } else { 0xe0d8e8 })) } }
        if has("badge") { im.rect(c - 4, ty + 3, 2, 2, accent[2]) }
    }
    if has("epaulettes") && !side { for x in [c - sh - 1, c + sh - 2] { im.rect(x, ty, 3, 2, rgb(0xf0c850)); im.rect(x, ty + 1, 3, 1, rgb(0xb88828)) } }

    // ---- head ----
    let mut hd = Img::new(CW, CH);
    let fw = if has("round") || l.build == "stout" || child { 6 } else { 6 };
    let slim = has("sharp") || has("long");
    for y in 0..hh {
        let i = match y { 0 => 3, 1 => 1, 2..=7 => 0, 8 => slim as i32, 9 => if has("square") { 1 } else { 1 + slim as i32 }, _ => if has("square") || has("round") { 2 } else { 3 } };
        for x in -fw + i..fw - i { let col = if y == hh - 1 || x >= fw - i - 1 { skin[1] } else if x < -fw + i + 2 && y < 8 { skin[3] } else { skin[2] }; hd.set(hx + x, hy + y, col) }
    }
    if !back {
        let ey = hy + 5;
        let ink = rgb(0x2a1830);
        let blush = mix(skin[2], rgb(0xf05868), if has("rosy") || has("sunburn") { 0.6 } else { 0.35 });
        let sleepy = has("sleepy") || has("droop"); let keen = has("keen");
        let eye = |hd: &mut Img, x: i32, outer: i32| {
            if pose == Pose::Blink { hd.rect(x, ey + 2, 2, 1, ink); return }
            let t = ey + (sleepy || keen) as i32;
            hd.rect(x, t, 2, 1, ink);
            hd.rect(x, t + 1, 2, ey + 3 - t - 1, tone(rgb(l.eye), -0.6)); hd.rect(x, ey + 2, 2, 1, tone(rgb(l.eye), 1.0));
            hd.set(if outer < 0 { x } else { x }, t + 1, rgb(0xffffff));
            if keen { hd.set(x + if outer < 0 { -1 } else { 2 }, t - 1 + 1, ink) }
            if has("roundeyes") { hd.set(x + if outer < 0 { -1 } else { 2 }, ey + 1, rgb(0xffffff)) }
            if feminine(l) && !keen { hd.set(x + if outer < 0 { -1 } else { 2 }, t, ink) }
        };
        let brow = if hs == "bald" { rgb(0xa8a0a0) } else { ramp(l.haircol)[1] };
        if side { eye(&mut hd, hx + 3, 1); hd.set(hx + 6, hy + 6, skin[2]); hd.set(hx + 6, hy + 7, skin[2]); if has("bignose") { hd.set(hx + 7, hy + 7, skin[2]); hd.set(hx + 6, hy + 8, skin[1]) } hd.rect(hx + 1, hy + 8, 2, 1, blush); hd.set(hx + 5, hy + 9, tone(skin[1], -1.4)); if has("thickbrow") { hd.rect(hx + 3, ey - 2, 3, 1, brow) } }
        else {
            eye(&mut hd, hx - 4, -1); eye(&mut hd, hx + 2, 1);
            hd.rect(hx - 5, hy + 8, 2, 1, blush); hd.rect(hx + 3, hy + 8, 2, 1, blush);
            hd.set(hx, hy + 7, skin[1]); if has("bignose") { hd.rect(hx - 1, hy + 7, 2, 1, skin[1]); hd.set(hx - 1, hy + 7, tone(skin[2], 0.8)) }
            hd.rect(hx - 1, hy + 9, 2, 1, mix(skin[0], rgb(0xb04048), 0.55)); if has("gaptooth") { hd.set(hx, hy + 9, rgb(0xffffff)) }
            if has("thickbrow") { hd.rect(hx - 5, ey - 2, 3, 1, brow); hd.rect(hx + 2, ey - 2, 3, 1, brow) }
            if has("freckles") { for x in [-3, 2] { hd.set(hx + x, hy + 8, skin[1]) } }
        }
        if has("scar") { hd.set(hx + 3, hy + 3, rgb(0xf0b8a8)); hd.set(hx + 4, hy + 8, rgb(0xf0b8a8)) }
        if has("bandaid") { hd.rect(hx + 1, hy + 7, 3, 1, rgb(0xf8e0b8)) }
        if has("tattoo") { hd.set(hx + 5, hy + 7, rgb(0x3a6078)); hd.set(hx + 4, hy + 9, rgb(0x3a6078)) }
        if has("glasses") { let g = rgb(0x4a2c30); for x in if side { vec![hx + 2] } else { vec![hx - 5, hx + 1] } { hd.rect(x, ey - 1, 4, 1, g); hd.rect(x, ey + 3, 4, 1, g); hd.rect(x, ey, 1, 3, g); hd.rect(x + 3, ey, 1, 3, g) } if side { hd.rect(hx - 3, ey, 5, 1, g) } }
        if has("monocle") { let x = hx + 1; for (a, b) in [(1, -1), (2, -1), (1, 3), (2, 3), (0, 0), (0, 1), (0, 2), (3, 0), (3, 1), (3, 2)] { hd.set(x + a, ey + b, rgb(0xf0c850)) } hd.set(x + 4, ey + 4, rgb(0xf0c850)) }
        if has("eyepatch") { hd.rect(hx + 1, ey - 1, 4, 4, ink); hd.line(hx - 6, ey - 3, hx + 5, ey - 1, ink) }
        let r = ramp(l.haircol);
        if has("beard") || has("longbeard") {
            // a rounded jaw-hugging shape: sideburns, bare cheeks, lit from the left
            let rows: &[(i32, i32)] = if has("longbeard") { &[(-6, 6), (-6, 6), (-5, 5), (-5, 5), (-4, 4), (-4, 4), (-3, 3), (-2, 2)] } else { &[(-6, 6), (-5, 5), (-4, 4)] };
            let shade = |x: i32, y: i32, last: bool| if last || x > hx + 3 { r[1] } else if x < hx - 2 && y < 2 { mix(r[2], r[3], 0.6) } else { r[2] };
            for (y, (a, b)) in rows.iter().enumerate() { let (a, b) = if side { (hx + (a / 3), hx + b.min(&5) + 1) } else { (hx + a, hx + b) }; for x in a..b { hd.set(x, hy + 9 + y as i32, shade(x, y as i32, y + 1 == rows.len())) } }
            if side { for x in 2..6 { hd.set(hx + x, hy + 8, r[2]) } for y in 6..9 { hd.set(hx - 1, hy + y, r[2]) } hd.rect(hx + 4, hy + 9, 2, 1, tone(skin[1], -1.2)) }
            else { for x in -2..2 { hd.set(hx + x, hy + 8, r[2]) } for y in 6..9 { hd.set(hx - 6, hy + y, r[2]); hd.set(hx + 5, hy + y, r[1]) } hd.set(hx - 5, hy + 8, r[2]); hd.set(hx + 4, hy + 8, r[1]); hd.rect(hx - 1, hy + 9, 2, 1, tone(skin[1], -1.2)) }
        }
        if has("stubble") || has("soot") { for x in -4..5 { if x % 2 == 0 { hd.over(hx + x, hy + 9, tone(skin[1], -0.6)) } } }
        if has("mustache") { let r = if hs == "balding" { ramp(0xf0f0f4) } else { r }; if side { hd.rect(hx + 3, hy + 8, 4, 1, r[2]) } else { hd.rect(hx - 4, hy + 8, 8, 1, r[2]); hd.set(hx - 5, hy + 7, r[3]); hd.set(hx + 4, hy + 7, r[2]) } }
        if has("wheat") { hd.line(hx + 1, hy + 9, hx + 5, hy + 8, rgb(0xe8c858)); hd.set(hx + 6, hy + 7, rgb(0xffe890)) }
        if has("pipe") { hd.line(hx + 1, hy + 9, hx + 5, hy + 10, rgb(0x6a4030)); hd.rect(hx + 5, hy + 8, 2, 3, rgb(0x8a5438)) }
        if has("earrings") { hd.rect(hx - if side { 2 } else { 6 }, hy + 8, 1, 2, rgb(0xffd860)); if !side { hd.rect(hx + 5, hy + 8, 1, 2, rgb(0xffd860)) } }
        if has("flour") { hd.set(hx - 4, hy + 7, rgb(0xffffff)); hd.set(hx + 4, hy + 4, rgb(0xffffff)) }
    }

    // ---- hair ----
    let mut h = Img::new(CW, CH);
    let hatted = l.acc.iter().any(|a| a.starts_with("hat_")) || has("turban") || has("kerchief");
    let r = ramp(l.haircol);
    let vol = match hs { "curly" | "wild" | "wavy" | "spiky" | "swept" | "flow" => 1, "afro" => 3, _ => 0 };
    if !matches!(hs, "bald" | "balding" | "mohawk") {
        // cap
        for y in -1 - vol.min(2)..4 { let i = match y + vol.min(2) { -1 => 4, 0 => 2, 1 => 1, _ => 0 }; let w = fw + (hs != "crew" && y > 0) as i32; h.rect(hx - w - vol / 2 + i, hy + y, (w + vol / 2 - i) * 2, 1, hair) }
        if hs == "crew" { h.rect(hx - 5, hy - 1, 10, 1, hair) }
        if back { let e = match hs { "short" | "crew" | "swept" | "spiky" | "sidecut" | "updo" | "messybun" | "crownbraid" | "bun" | "pigtails" | "braid" | "ponytail" => 9, _ => blen.max(9) }; for y in 3..e { let sp = if y < 10 { 0 } else { match hs { "wild" => (y / 4) % 3, "flow" => (y - 5) / 6, "wavy" => (y / 3) % 2, _ => 0 } }; let i = if y == e - 1 { 2 } else if y > 7 && e < 11 { 1 } else { 0 }; h.rect(hx - 7 - sp + i, hy + y, 14 + (sp - i) * 2, 1, hair) } }
        else if side {
            let e = match hs { "crew" => 6, "sidecut" => 5, "short" | "swept" | "spiky" => 8, _ => 9 };
            h.rect(hx - 7, hy + 3, 6, e - 3, hair); h.rect(hx - 6, hy + e, 4, 1, hair); h.rect(hx - 2, hy + 3, 2, 3, hair);
            match hs { "bob" => { h.rect(hx - 1, hy + 3, 7, 2, hair); h.rect(hx - 7, hy + 9, 6, 3, hair) } "short" | "ponytail" => { h.rect(hx, hy + 2, 6, 2, hair); h.rect(hx + 4, hy + 4, 2, 1, hair) } "crew" => {} "curly" | "afro" => { for x in 0..3 { h.rect(hx + x * 2, hy + 3 + x % 2, 2, 1, hair) } } "swept" | "spiky" => { h.rect(hx, hy + 2, 6, 1, hair); h.set(hx + 5, hy + 3, hair); h.set(hx + 2, hy + 3, hair) } _ => h.rect(hx, hy + 2, 5, 1, hair) }
        } else {
            let e = match hs { "crew" => 4, "short" | "swept" | "spiky" | "updo" | "messybun" | "bun" | "crownbraid" | "locs" | "braid" => 7, "sidecut" => 5, _ => 10 };
            h.rect(hx - 7, hy + 3, 1, e - 3, hair); h.rect(hx + 6, hy + 3, 1, e - 3, hair); h.rect(hx - 6, hy + 3, 1, (e - 4).max(1), hair); h.rect(hx + 5, hy + 3, 1, (e - 4).max(1), hair);
            match hs {
                "bob" => { h.rect(hx - 5, hy + 3, 10, 1, hair); h.rect(hx - 4, hy + 4, 3, 1, hair); h.rect(hx + 1, hy + 4, 3, 1, hair); h.rect(hx - 7, hy + 9, 3, 3, hair); h.rect(hx + 4, hy + 9, 3, 3, hair) }
                "short" | "ponytail" | "sidecut" => { h.rect(hx - 5, hy + 3, 7, 1, hair); h.rect(hx - 5, hy + 4, 4, 1, hair) }
                "curly" | "afro" | "wavy" => { for x in [-5, -4, -1, 0, 3, 4] { h.set(hx + x, hy + 3 + (x & 1), hair) } h.rect(hx - 5, hy + 3, 10, 1, hair) }
                "spiky" | "swept" => { for x in [-4, -1, 2] { h.rect(hx + x, hy + 3, 2, 1, hair); h.set(hx + x + (hs == "swept") as i32, hy + 4, hair) } }
                "crew" => {}
                "wild" => { h.rect(hx - 5, hy + 3, 4, 2, hair); h.set(hx + 3, hy + 3, hair); h.set(hx + 4, hy + 4, hair) }
                _ => { h.rect(hx - 5, hy + 3, 4, 1, hair); h.rect(hx + 2, hy + 3, 3, 1, hair); h.set(hx - 5, hy + 4, hair); h.set(hx + 4, hy + 4, hair) }
            }
        }
        let (bx, by) = if side { (hx - 5, hy - 2) } else { (hx, hy - 3) };
        let sw = step as i32 * if f == 1 { 1 } else { -1 };
        match hs {
            "bun" | "messybun" => { h.ell(bx as f32, by as f32 - 0.5, 3.6, 3.0, hair); if hs == "messybun" { h.set(bx - 4, by - 2, hair); h.set(bx + 3, by - 4, hair); h.line(bx - 4, by - 4, bx + 3, by + 1, rgb(0xe8c050)) } }
            "updo" => { h.ell(bx as f32, by as f32, 5.0, 3.4, hair); for x in [-3, 0, 3] { h.set(bx + x, by - 3, hair) } }
            "ponytail" => { if side { for k in 0..11 { h.rect(hx - 9 - k / 5 - (k > 5) as i32 * sw, hy + 2 + k, 3 - (k > 8) as i32, 1, hair) } } else if back { for k in 0..14 { h.rect(hx - 2 + (k > 7) as i32 * sw, hy + 3 + k, 4 - (k > 11) as i32, 1, hair) } } else { h.rect(hx + 7, hy + 3, 3, 9, hair); h.rect(hx + 8, hy + 12, 2, 3, hair) } }
            "braid" => { let (x, y) = if back { (hx - 1, hy + 8) } else if side { (hx - 7, hy + 9) } else { (hx + 5, hy + 9) }; for k in 0..4 { h.rect(x, y + k * 3, 3, 2, hair); h.set(x + 1, y + k * 3 + 2, r[0]) } h.rect(x, y + 12, 3, 1, accent[2]) }
            "pigtails" => { for s in if side { vec![-8] } else { vec![-9, 8] } { h.ell((hx + s) as f32 + 0.5, hy as f32 + 8.0, 2.6, 4.4, hair); h.rect(hx + s, hy + 4, 1, 1, accent[3]) } }
            "crownbraid" => { for k in 0..6 { let a = k as f32 / 5.0 * 3.14; h.ell(hx as f32 - a.cos() * 6.5, hy as f32 + 1.5 - a.sin() * 3.0, 1.8, 1.6, if k % 2 == 0 { r[2] } else { r[3] }) } }
            "spiky" | "swept" => for (i, x) in [-6, -3, 0, 3].iter().enumerate() { let up = [2, 4, 4, 2][i]; for k in 0..up { h.rect(hx + x + if hs == "swept" { k } else { 0 }, hy - 1 - vol - k, 3 - k.min(2), 1, hair) } },
            "curly" | "wild" => for i in 0..9 { let a = 3.14 * (0.98 + i as f32 / 8.0 * 1.04); h.ell(hx as f32 + a.cos() * 7.0, hy as f32 + 3.0 + a.sin() * 5.0, 1.8, 1.8, hair) },
            "afro" => { for i in 0..14 { let a = 6.28 * i as f32 / 14.0; if !back && a.sin() > 0.55 || side && a.cos() > 0.3 && a.sin() > -0.4 { continue } h.ell(hx as f32 + a.cos() * 8.0, hy as f32 + 3.5 + a.sin() * 6.5, 3.2, 3.2, hair) } }
            "locs" => { if !side { for x in [-8, 6] { for k in 0..3 { h.rect(hx + x + k % 2, hy + 6 + k * 3, 2, 2, hair); h.set(hx + x + k % 2, hy + 8 + k * 3, rgb(0xf0c850)) } } } h.ell(bx as f32, by as f32 + 0.5, 4.2, 2.6, hair) }
            _ => {}
        }
    } else if hs == "balding" { if side { h.rect(hx - 7, hy + 3, 5, 5, hair) } else { h.rect(hx - 7, hy + 4, 2, 4, hair); h.rect(hx + 5, hy + 4, 2, 4, hair) } if back { h.rect(hx - 6, hy + 4, 12, 5, hair) } }
    else if hs == "mohawk" { if side { h.rect(hx - 6, hy - 2, 10, 4, hair); h.rect(hx - 7, hy, 3, 7, hair) } else { h.rect(hx - 2, hy - 3, 4, if back { 11 } else { 6 }, hair) } for y in 1..5 { for x in -6..6 { if hd.on(hx + x, hy + y) && !h.on(hx + x, hy + y) && (back || y < 3 || x < -4 || x > 3) && (!side || x < 0) { hd.set(hx + x, hy + y, mix(skin[1], hair, 0.5)) } } } }
    if hatted { for y in 0..hy + 1 { for x in 0..CW { h.set(x, y, 0) } } }
    strands(&mut h, l.haircol, (hx as f32 - 1.0, hy as f32), 8.0);
    if has("streak") { for y in 0..CH { for x in [hx + 3, hx + 4] { if h.on(x, y) && y < hy + 12 { h.set(x, y, rgb(if l.haircol == 0x3a2a5e { 0xb8a0f0 } else { 0xf4ecec })) } } } }
    if !back { for y in hy + 2..hy + 6 { for x in hx - 5..hx + 6 { if h.on(x, y) && !h.on(x, y + 1) { let q = hd.get(x, y + 1); if q == skin[2] || q == skin[3] { hd.set(x, y + 1, skin[1]) } } } } }
    hd.blit(&h, 0, 0);

    // ---- headwear ----
    let brimmed = |hd: &mut Img, col: u32, brim: i32, tall: i32, w: i32, band: u32| {
        let r = ramp(col);
        for y in 0..tall { let i = (y == 0) as i32; for x in -w + i..w - i { hd.set(hx + x, hy + 1 - tall + y, if x > w - 3 { r[1] } else if x < -w + 2 + i { r[3] } else { r[2] }) } }
        hd.rect(hx - w, hy, w * 2, 1, rgb(band)); hd.rect(hx - brim, hy + 1, brim * 2, 1, r[3]); hd.rect(hx - brim, hy + 2, brim * 2, 1, r[1]);
    };
    if has("hat_straw") { brimmed(&mut hd, 0xe8c468, 10, 5, 6, 0xc05040); for x in (hx - 9..hx + 10).step_by(3) { hd.set(x, hy + 2, rgb(0xb08838)) } }
    if has("veil") { for y in hy + 3..hy + 13 { for x in hx - 8..hx + 8 { if (x < hx - 6 || x > hx + 5 || back) && (!back || x % 3 == 0) && !(y < hy + 10 && (hx - 5..hx + 6).contains(&x) && !back) { hd.set(x, y, rgb(if x % 2 == 0 { 0xf4ecd8 } else { 0xd8ccac })) } } } }
    if has("hat_top") { brimmed(&mut hd, 0x3a3048, 8, 7, 5, 0xc04858) }
    if has("hat_captain") { let r = ramp(0xf4f4f8); hd.rect(hx - 7, hy - 3, 14, 3, r[2]); hd.rect(hx - 6, hy - 4, 12, 1, r[3]); hd.rect(hx + 4, hy - 3, 3, 3, r[1]); hd.rect(hx - 6, hy, 12, 2, rgb(0x2f4a6f)); if !back { hd.rect(hx - 5, hy + 2, 11, 1, rgb(0x1e2438)); hd.rect(hx - 1, hy - 2, 2, 3, rgb(0xffd050)) } }
    if has("hat_chef") { let r = ramp(0xf8f8fc); hd.ell(hx as f32, hy as f32 - 4.0, 8.0, 4.0, r[2]); hd.ell(hx as f32 + 4.0, hy as f32 - 3.5, 4.0, 3.0, r[1]); hd.rect(hx - 6, hy - 2, 12, 4, r[2]); for x in [-4, -1, 2] { hd.rect(hx + x, hy - 2, 1, 3, r[1]) } }
    if has("hat_wizard") { let r = ramp(0x43347a); for y in 0..10 { let w = 1 + y * 6 / 10; let o = ((9 - y) * (9 - y)) / 14; for x in -w..w { hd.set(hx + x + if side { -o } else { o }, hy - 8 + y, if x > w - 2 { r[1] } else { r[2] }) } } hd.rect(hx - 6, hy + 1, 12, 1, rgb(0xe0b040)); hd.rect(hx - 10, hy + 2, 20, 1, r[3]); hd.rect(hx - 9, hy + 3, 18, 1, r[1]); hd.set(hx - 2, hy - 1, rgb(0xffe080)); hd.set(hx + 2, hy - 3, rgb(0xffe080)) }
    if has("hat_detective") { let r = ramp(0xa87848); for y in -2..3 { let i = (y == -2) as i32 * 2; for x in -7 + i..7 - i { hd.set(hx + x, hy + y, if (x + y + 20) % 4 == 0 { r[0] } else if x > 3 { r[1] } else { r[2] }) } } hd.rect(hx - 1, hy - 3, 2, 1, r[3]); if !back { hd.rect(hx - 6, hy + 3, 13, 1, r[1]) } hd.rect(hx - 8, hy + 1, 2, 4, r[2]); hd.rect(hx + 6, hy + 1, 2, 4, r[1]) }
    if has("turban") { let r = ramp(0xb03a70); for y in -5..3 { let i = match y { -5 => 3, -4 => 1, _ => 0 }; for x in -7 + i..7 - i { hd.set(hx + x, hy + y, if (x + y * 2 + 40) % 5 == 0 { r[1] } else if x < -2 { r[3] } else { r[2] }) } } if !back { hd.rect(hx - 1, hy - 1, 2, 3, rgb(0xffd850)); hd.set(hx, hy, rgb(0x60e0d0)) } }
    if has("kerchief") { let r = ramp(0xe8a840); for y in -1..3 { let i = if y == -1 { 2 } else { 0 }; for x in -7 + i..7 - i { hd.set(hx + x, hy + y, if (x * 3 + y * 5 + 60) % 7 == 0 { rgb(0xfff4d8) } else if x > 3 { r[1] } else { r[2] }) } } hd.rect(hx + if side { -9 } else { 6 }, hy + 1, 3, 2, r[2]); if back { hd.poly(&[(hx as f32 - 6.0, hy as f32 + 3.0), (hx as f32 + 6.0, hy as f32 + 3.0), (hx as f32, hy as f32 + 8.0)], r[1]) } }
    if has("headband") { hd.rect(hx - 7, hy + 2, 14, 1, accent[3]); hd.rect(hx - 7, hy + 3, 14, 1, accent[1]); if side { hd.rect(hx - 9, hy + 3, 2, 3, accent[2]) } }
    if has("goggles") { hd.rect(hx - 6, hy + 2, 12, 1, rgb(0x4a3028)); for x in if side { vec![hx + 2] } else if back { vec![] } else { vec![hx - 4, hx + 1] } { hd.rect(x, hy + 1, 3, 3, rgb(0xc89048)); hd.set(x + 1, hy + 2, rgb(0x90e0f0)) } }
    if has("feather") { hd.line(hx - 6, hy + 3, hx - 9, hy - 4, rgb(0x50c0a8)); hd.line(hx - 7, hy + 3, hx - 10, hy - 3, rgb(0x308078)) }
    if has("pencil") && !back { hd.line(hx + if side { -1 } else { 4 }, hy + 4, hx + if side { -5 } else { 8 }, hy + 2, rgb(0xffd040)) }
    if has("needle") { hd.line(hx - 7, hy - 3, hx + 5, hy, rgb(0xe8e0f0)); hd.set(hx - 8, hy - 3, accent[2]) }
    if has("flower") { let (x, y) = if side { (hx - 3, hy + 2) } else { (hx + 4, hy + 2) }; for (dx, dy) in [(0, -1), (-1, 0), (1, 0), (0, 1)] { hd.set(x + dx, y + dy, rgb(0xff88b0)) } hd.set(x, y, rgb(0xffe070)) }
    if has("antennae") { for s in [-1, 1] { hd.line(hx + s * 2, hy - 2, hx + s * 6, hy - 6, rgb(0xfff0c0)); hd.rect(hx + s * 6 - (s < 0) as i32, hy - 7, 2, 2, rgb(0xffc040)) } }
    im.blit(&hd, 0, 0);
    im.outline();
    im
}

fn wings(im: &mut Img, ty: i32, side: bool) {
    let c = [rgb(0xf8f0ff), rgb(0xd8c4f8), rgb(0xffd878)];
    let y = ty as f32;
    for s in if side { vec![-1.0f32] } else { vec![-1.0, 1.0] } {
        im.blob(&[(16.0 + s * 2.0, y + 3.0), (16.0 + s * 9.0, y - 7.0), (16.0 + s * 15.0, y - 5.0), (16.0 + s * 13.0, y + 5.0)], c[0]);
        im.blob(&[(16.0 + s * 2.0, y + 4.0), (16.0 + s * 12.0, y + 6.0), (16.0 + s * 10.0, y + 15.0), (16.0 + s * 5.0, y + 12.0)], c[1]);
        im.ell(16.0 + s * 11.0, y - 1.5, 1.8, 1.8, c[2]); im.ell(16.0 + s * 8.0, y + 9.0, 1.3, 1.3, c[2]);
    }
}

pub fn heart(im: &mut Img, x: i32, y: i32, c: u32) {
    let r = ramp(c);
    for (j, row) in [".##.##.", "#######", "#######", ".#####.", "..###..", "...#..."].iter().enumerate() {
        for (i, k) in row.chars().enumerate() { if k == '#' { im.set(x + i as i32, y + j as i32, if i > 4 || j > 3 { r[1] } else { r[2] }) } }
    }
    im.set(x + 1, y + 1, r[4]);
}
pub use crate::portrait::portrait;
