//! Farm animals, cave monsters and small ambient creatures.
use crate::canvas::*;
use sim::farm::animal_kind;
use sim::mine::MONSTERS;
use sim::Dir;

/// 32x28 frame, facing right. `f` 0..3 walk, 4 eating, 5 lying down.
pub fn animal(kind: &str, coat: u8, baby: bool, dir: Dir, f: u8) -> Img {
    if dir == Dir::Left { return animal(kind, coat, baby, Dir::Right, f).flip() }
    let k = animal_kind(kind);
    let (a, b) = k.coats[coat as usize % k.coats.len()];
    let (ra, rb) = (ramp(a), ramp(b));
    let mut im = Img::new(32, 28);
    let dark = rgb(0x2a1c30);
    let gy = 26;
    let st = if f == 1 { 1 } else if f == 3 { -1 } else { 0 };
    let eat = f == 4;
    let front = dir == Dir::Down;
    let back = dir == Dir::Up;
    let orange = ramp(0xf0a030);
    match kind {
        "chicken" | "duck" => {
            let s = if baby { 0.62 } else { 1.0 };
            let col = if baby { 0xffe070 } else { a };
            let rc = ramp(col);
            let (bx, by) = (15.0, gy as f32 - 3.0 - 5.0 * s);
            im.rect(13 + st, gy - 3, 1, 3, orange[1]); im.rect(17 - st, gy - 3, 1, 3, orange[2]);
            im.rect(12 + st, gy - 1, 3, 1, orange[1]); im.rect(16 - st, gy - 1, 3, 1, orange[2]);
            let (hx, hy) = if eat { (bx + 7.0 * s, by + 4.0 * s) } else if front || back { (bx, by - 6.0 * s) } else { (bx + 5.0 * s, by - 6.0 * s) };
            if !front && !back { im.poly(&[(bx - 8.0 * s, by - 6.0 * s), (bx - 2.0, by - 2.0), (bx - 4.0 * s, by + 3.0)], if baby { rc[2] } else { rb[2] }) }
            im.ball(bx, by, 6.5 * s, 5.2 * s, col);
            im.ball(hx, hy, 3.6 * s, 3.6 * s, col);
            if !eat { im.ball((bx + hx) / 2.0 + 0.5, (by + hy) / 2.0, 3.2 * s, 3.4 * s, col) }
            if !baby { im.ell(bx - 1.0, by + 0.5, 3.8, 2.8, rb[2]); im.ell(bx - 1.0, by - 0.4, 3.6, 2.2, rc[3 - (coat == 2) as usize]); }
            if kind == "chicken" && !baby { im.rect(hx as i32 - 1, hy as i32 - 5, 3, 2, rgb(0xe03c40)); im.set(hx as i32 + 1, hy as i32 - 6, rgb(0xf06060)); if !back { im.rect(hx as i32 + if front { 0 } else { 2 }, hy as i32 + 2, 1, 2, rgb(0xe03c40)) } }
            if kind == "duck" && !baby && coat == 2 { im.rect(hx as i32 - 2, hy as i32 + 2, 5, 1, rgb(0xffffff)) }
            if !back {
                let bw = if kind == "duck" { 4 } else { 2 };
                if front { im.rect(hx as i32 - 1, hy as i32 + 1, 3, 2, orange[2]); im.set(hx as i32 - 3, hy as i32 - 1, dark); im.set(hx as i32 + 2, hy as i32 - 1, dark) }
                else { im.rect((hx + 3.0 * s) as i32, hy as i32, bw, 1, orange[3]); im.rect((hx + 3.0 * s) as i32, hy as i32 + 1, bw, 1, orange[1]); im.rect(hx as i32 + 1, hy as i32 - 1, 1, 2, dark) }
            }
        }
        "rabbit" => {
            let s = if baby { 0.7 } else { 1.0 };
            let hop = if f % 2 == 1 { -2.0 } else { 0.0 };
            let by = gy as f32 - 5.0 * s + hop;
            im.ball(14.0, by, 6.5 * s, 5.0 * s, a);
            im.ball(14.0 - 6.5 * s, by - 1.0, 2.2, 2.2, 0xffffff);
            let (hx, hy) = if front || back { (14.0, by - 5.0 * s) } else { (14.0 + 5.5 * s, by - 4.0 * s + if eat { 3.0 } else { 0.0 }) };
            for d in [-1.5, 1.5] { im.ell(hx + d - 1.0, hy - 6.0 * s, 1.5, 4.2 * s, ra[2]); im.line((hx + d - 1.0) as i32, (hy - 8.0 * s) as i32, (hx + d - 1.0) as i32, (hy - 5.0 * s) as i32, rgb(0xf0a8b0)) }
            im.ball(hx, hy, 4.0 * s, 3.6 * s, a);
            im.rect(12, gy - 2, 4, 2, ra[3]); im.rect(17, gy - 2, 3, 2, ra[2]);
            if front { im.set(hx as i32 - 2, hy as i32, dark); im.set(hx as i32 + 2, hy as i32, dark); im.set(hx as i32, hy as i32 + 1, rgb(0xf08090)) } else if !back { im.rect(hx as i32 + 1, hy as i32 - 1, 1, 2, dark); im.set((hx + 3.5 * s) as i32, hy as i32, rgb(0xf08090)) }
        }
        _ => {
            let s = if baby { 0.66 } else { 1.0 };
            let woolly = matches!(kind, "sheep" | "alpaca");
            let (len, hgt, leg) = match kind { "pig" => (9.0, 5.8, 4.0), "goat" => (7.5, 4.8, 6.0), "alpaca" => (7.0, 5.0, 7.0), "sheep" => (8.0, 6.0, 5.0), _ => (9.5, 6.2, 5.5) };
            let (len, hgt, leg) = (len * s, hgt * s, leg * s);
            let by = gy as f32 - leg - hgt * 0.8;
            let skin = if woolly { rb } else { ra };
            let hoof = rgb(0x4a3438);
            let lw = if s < 1.0 { 2 } else { 3 };
            if front || back {
                for x in [-1.0f32, 1.0] { let up = if (x > 0.0) == (st > 0) && st != 0 { 1 } else { 0 }; im.rect((15.5 + x * hgt * 0.55) as i32 - 1, (gy as f32 - leg) as i32 - 1, lw, leg as i32 + 1 - up, skin[1]); im.rect((15.5 + x * hgt * 0.55) as i32 - 1, gy - 2 - up, lw, 2, hoof) }
                im.ball(16.0, by, hgt * 1.12, hgt * 1.1, a);
            } else {
                for (i, x) in [-0.72f32, -0.34, 0.42, 0.78].iter().enumerate() { let o = if i % 2 == 0 { st } else { -st }; let c = if i % 2 == 0 { skin[1] } else { skin[2] }; im.rect((15.0 + x * len) as i32 + o - 1, (gy as f32 - leg) as i32 - 2, lw, leg as i32 + 2, c); im.rect((15.0 + x * len) as i32 + o - 1, gy - 2, lw, 2, hoof) }
                if woolly { for i in 0..9 { let t = i as f32 / 9.0 * 6.283; im.ball(15.0 + t.cos() * len * 0.8, by + t.sin() * hgt * 0.62, hgt * 0.52, hgt * 0.5, a) } im.ell(15.0, by, len * 0.8, hgt * 0.62, ra[2]); for i in 0..7 { let (x, y) = (15.0 + (hf(i, 1, 5) - 0.5) * len * 1.5, by + (hf(i, 2, 5) - 0.6) * hgt); im.over(x as i32, y as i32, ra[1]); im.over(x as i32 + 1, y as i32 - 1, ra[4]) } }
                else { im.ball(15.0, by, len, hgt, a); im.ell(15.0, by + hgt * 0.72, len * 0.72, hgt * 0.25, ra[1]) }
                // tail
                match kind { "pig" => { im.set((15.0 - len) as i32 - 1, by as i32 - 2, ra[1]); im.set((15.0 - len) as i32 - 2, by as i32 - 3, ra[1]); im.set((15.0 - len) as i32 - 1, by as i32 - 4, ra[1]) } "cow" => { im.line((15.0 - len) as i32, by as i32 - 3, (13.0 - len) as i32, by as i32 + 3, ra[1]); im.rect((12.0 - len) as i32, by as i32 + 3, 2, 3, rb[1]) } _ => im.ball(15.0 - len, by - 2.0, 2.0, 2.0, a) }
            }
            // markings
            if kind == "cow" && !front { for (x, y, r) in [(-4.0, -2.0, 3.0), (3.0, 1.0, 2.6), (-1.0, 3.0, 1.8)] { let r = r * s; im.ell_with(15.0 + x * s, by + y * s, r * 1.2, r, |_, _, _, _| rb[2]); } let m = im.clone(); for y in 0..28 { for x in 0..32 { if m.get(x, y) == rb[2] && ((x as f32 - 15.0) / len).powi(2) + ((y as f32 - by) / hgt).powi(2) > 1.0 { im.set(x, y, 0) } } } }
            if kind == "cow" && !baby && !front && !back { im.ell(11.0, by + hgt - 0.5, 2.4, 1.6, rgb(0xf4b0b0)) }
            // neck and head
            let (hx, hy) = if front { (16.0, by - hgt * 0.35) } else if back { (16.0, by - hgt * 0.8) } else { (15.0 + len + 0.5, by - hgt * 0.45 + if eat { hgt * 1.3 } else { 0.0 }) };
            let tall = if kind == "alpaca" { 8.0 * s } else { 0.0 };
            if kind == "alpaca" && !eat { im.thick(if front || back { 16.0 } else { 14.0 + len * 0.8 }, by - 1.0, hx - 1.0, hy - tall, 2.6 * s, ra[2]) }
            let hy = if eat { hy } else { hy - tall };
            if back { im.ball(hx, hy, 3.4 * s, 3.4 * s, a) } else {
                let hc = if woolly { b } else { a };
                let rh = ramp(hc);
                for d in [-1.0f32, 1.0] { if front || d < 0.0 { im.ell(hx + d * 4.8 * s - if front { 0.0 } else { -1.0 }, hy - 1.5, 2.2 * s, 1.3 * s, rh[1]) } }
                if kind == "goat" || kind == "cow" && !baby { let hn = rgb(0xe8dcc0); if front { im.rect(hx as i32 - 4, hy as i32 - 6, 1, 3, hn); im.rect(hx as i32 + 3, hy as i32 - 6, 1, 3, hn) } else { im.line(hx as i32 - 1, hy as i32 - 4, hx as i32 - 2, hy as i32 - 7, hn); im.line(hx as i32 + 1, hy as i32 - 4, hx as i32, hy as i32 - 7, hn) } }
                im.ball(hx, hy, 4.2 * s, 3.8 * s, hc);
                if woolly { im.ball(hx - 0.5, hy - 3.0 * s, 3.4 * s, 2.0 * s, a) }
                let mz = match kind { "pig" => 0xf09890, "cow" => 0xf4c0b8, _ => mix(rgb(hc), rgb(0xffffff), 0.35) & 0xffffff };
                if front { im.ell(hx, hy + 2.6 * s, 2.8 * s, 1.8 * s, rgb(mz)); im.set(hx as i32 - 2, hy as i32 + 2, dark); im.set(hx as i32 + 1, hy as i32 + 2, dark); im.rect(hx as i32 - 3, hy as i32 - 1, 1, 2, dark); im.rect(hx as i32 + 2, hy as i32 - 1, 1, 2, dark) }
                else { im.ell(hx + 3.2 * s, hy + 1.4 * s, 2.2 * s, 2.0 * s, rgb(mz)); im.set((hx + 4.4 * s) as i32, (hy + 1.0) as i32, dark); im.rect(hx as i32 + 1, hy as i32 - 1, 1, 2, dark); im.over(hx as i32 - 1, hy as i32 + 2, rgb(0xf0a0a0)) }
                if kind == "goat" && !front { im.rect(hx as i32 + 2, (hy + 3.6 * s) as i32, 1, 3, ra[4]) }
            }
        }
    }
    im.outline();
    im
}

/// 32x32 frame (the boss uses 64x64). `f` 0..3. Clods at rest use f = 9.
pub fn monster(id: &str, f: u8) -> Img {
    let k = MONSTERS.iter().find(|m| m.id == id).unwrap();
    let (a, b) = k.col;
    let (ra, rb) = (ramp(a), ramp(b));
    let dark = rgb(0x1c1428);
    let white = rgb(0xffffff);
    let t = f as f32 / 4.0 * 6.283;
    if id == "gloam" {
        let mut im = Img::new(72, 72);
        for i in 0..9 { let x = 14.0 + i as f32 * 5.5; let y = 58.0 + (t + i as f32 * 1.3).sin() * 4.0; im.thick(x, 40.0, x + (t + i as f32).cos() * 2.0, y, 4.0, ra[1]) }
        im.ball(36.0, 34.0, 24.0, 23.0, a);
        for i in 0..26 { let (x, y) = (16.0 + hf(i, 1, 8) * 40.0, 16.0 + hf(i, 2, 8) * 36.0); im.over(x as i32, y as i32, if (i as u8 + f) % 4 == 0 { rb[4] } else { rb[1] }) }
        for s in [-1.0, 1.0] { im.ell(36.0 + s * 9.0, 32.0, 5.0, 6.5, rb[4]); im.ell(36.0 + s * 9.0, 33.0 + (t.sin()), 2.2, 3.2, dark); im.thick(36.0 + s * 14.0, 14.0, 36.0 + s * 22.0, 5.0 + t.cos(), 2.0, ra[2]) }
        im.ell_with(36.0, 44.0, 7.0, 4.0, |_, dy, x, _| if dy < 0.0 { 0 } else if x % 4 < 2 { rb[3] } else { dark });
        im.outline();
        return im;
    }
    let mut im = Img::new(32, 32);
    let gy = 29.0;
    match id {
        "slime" | "tideslime" | "magslime" => {
            let q = [0.0, 1.2, 0.0, -1.4][f as usize % 4];
            let (rx, ry) = (9.0 + q, 7.6 - q);
            im.ball(16.0, gy - ry + 1.0, rx, ry, a);
            im.ell(12.5, gy - ry * 1.5, 2.4, 1.6, rb[4]);
            im.set(20, (gy - ry * 1.3) as i32, rb[3]);
            for s in [-3i32, 3] { im.rect(16 + s - 1, (gy - ry) as i32, 2, 3, dark); im.set(16 + s - 1, (gy - ry) as i32, white) }
            im.rect(15, (gy - ry) as i32 + 4, 3, 1, ra[0]);
            if id == "magslime" { for i in 0..5 { im.over(9 + i * 3, (gy - 3.0) as i32 - (i % 2), rb[3]) } im.poly(&[(13.0, gy - ry * 2.0 + 2.0), (16.0, gy - ry * 2.0 - 4.0 + q), (19.0, gy - ry * 2.0 + 2.0)], rb[2]) }
            if id == "tideslime" { im.ell(16.0, gy - ry * 2.0 + 0.5, 2.0, 2.0, rb[3]) }
            if id == "slime" { im.line(16, (gy - ry * 2.0) as i32 + 1, 18, (gy - ry * 2.0) as i32 - 3, rgb(0x50903c)); im.ell(19.0, gy - ry * 2.0 - 3.0, 2.0, 1.2, rgb(0x80d050)) }
        }
        "bat" | "cinderbat" | "ghostbat" => {
            let w = [-6.0, -1.0, 5.0, -1.0][f as usize % 4];
            for s in [-1.0, 1.0] { im.poly(&[(16.0 + s * 3.0, 14.0), (16.0 + s * 9.0, 14.0 + w), (16.0 + s * 15.0, 15.0 + w * 1.2), (16.0 + s * 12.0, 18.0 + w * 0.5), (16.0 + s * 8.0, 17.0 + w * 0.3), (16.0 + s * 4.0, 19.0)], ra[1]); im.line((16.0 + s * 3.0) as i32, 14, (16.0 + s * 13.0) as i32, (15.0 + w * 1.1) as i32, rb[2]) }
            im.ball(16.0, 16.0, 5.0, 5.0, a);
            im.poly(&[(12.0, 13.0), (12.0, 8.0), (15.0, 12.0)], ra[2]); im.poly(&[(20.0, 13.0), (20.0, 8.0), (17.0, 12.0)], ra[1]);
            for s in [-2i32, 2] { im.rect(16 + s - 1, 15, 2, 2, rb[4]); im.set(16 + s, 15, dark) }
            im.set(14, 19, white); im.set(17, 19, white);
        }
        "clod" | "deepclod" => {
            if f == 9 { return crate::props::rock(if id == "clod" { 1 } else { 3 }, if id == "clod" { 0 } else { 2 }, true) }
            let o = [0.0, -1.0, 0.0, -1.0][f as usize % 4];
            im.rect(10, 26, 4, 3, ra[1]); im.rect(18, 26, 4, 3, ra[1]);
            im.poly(&[(6.0, 24.0 + o), (8.0, 13.0 + o), (15.0, 9.0 + o), (23.0, 12.0 + o), (26.0, 22.0 + o), (22.0, 28.0 + o), (10.0, 28.0 + o)], ra[2]);
            im.poly(&[(23.0, 12.0 + o), (26.0, 22.0 + o), (22.0, 28.0 + o), (18.0, 28.0 + o), (20.0, 16.0 + o)], ra[1]);
            im.poly(&[(8.0, 13.0 + o), (15.0, 9.0 + o), (18.0, 12.0 + o), (10.0, 16.0 + o)], ra[3]);
            for (x, y) in [(9.0, 21.0), (21.0, 24.0), (16.0, 12.0)] { im.ball(x, y + o, 1.8, 1.6, b) }
            for x in [12, 18] { im.rect(x, 18 + o as i32, 3, 3, dark); im.rect(x + 1, 18 + o as i32, 1, 2, rgb(0xffe070)) }
            im.line(13, 24 + o as i32, 19, 24 + o as i32, dark);
        }
        "crab" => {
            let o = if f % 2 == 1 { 1 } else { 0 };
            for i in 0..3 { for s in [-1i32, 1] { im.line(16 + s * 6, 22 + i, 16 + s * (10 + i), 27 + ((i + o) % 2), ra[1]) } }
            im.ball(16.0, 21.0, 8.5, 5.8, a);
            for s in [-1.0, 1.0] { im.ball(16.0 + s * 11.5, 16.0 - o as f32, 3.6, 3.2, a); im.line((16.0 + s * 10.0) as i32, 12 - o, (16.0 + s * 12.0) as i32, 15 - o, 0); im.line((16.0 + s * 8.0) as i32, 19, (16.0 + s * 10.0) as i32, 18, ra[1]); im.line((16.0 + s * 3.0) as i32, 16, (16.0 + s * 3.0) as i32, 13, ra[2]); im.rect((16.0 + s * 3.0) as i32 - 1, 11, 2, 2, white); im.set((16.0 + s * 3.0) as i32, 12, dark) }
            im.ell(16.0, 17.0, 2.6, 2.2, rgb(0xffe080)); im.set(15, 16, white);
        }
        "jelly" => {
            for i in 0..5 { let x = 10 + i * 3; im.line(x, 18, x + ((t + i as f32).sin() * 2.0) as i32, 27, ra[1 + (i % 2) as usize]) }
            im.ell_with(16.0, 16.0, 8.5, 8.5, |dx, dy, _, _| if dy > 0.35 { 0 } else if dy > 0.15 { rb[2] } else if dx < -0.3 && dy < -0.3 { rb[4] } else { ra[2] });
            for s in [-3i32, 2] { im.rect(16 + s, 14, 2, 2, dark) }
            im.ell(16.0, 11.0, 2.5, 2.0, rb[3]);
        }
        "sporeling" => {
            let o = if f % 2 == 1 { 1 } else { 0 };
            im.rect(11 + o, 26, 4, 3, rgb(0xc8b090)); im.rect(18 - o, 26, 4, 3, rgb(0xc8b090));
            im.ball(16.0, 22.0, 5.5, 5.5, 0xf0e0c4);
            im.ell_with(16.0, 16.0, 11.0, 9.5, |dx, dy, x, y| if dy > 0.25 { 0 } else if dy > 0.08 { ra[0] } else if hash(x / 3, y / 3, 6) % 5 == 0 { rb[2] } else if dx > 0.4 { ra[1] } else if dx < -0.3 && dy < -0.4 { ra[3] } else { ra[2] });
            for x in [13, 18] { im.rect(x, 20, 2, 3, dark); im.set(x, 20, white) }
        }
        "rootling" => {
            let o = if f % 2 == 1 { 1 } else { -1 };
            im.thick(12.0, 24.0, 10.0 + o as f32, 28.0, 1.5, ra[1]); im.thick(20.0, 24.0, 22.0 - o as f32, 28.0, 1.5, ra[1]);
            im.thick(10.0, 18.0, 5.0, 15.0 + o as f32, 1.4, ra[2]); im.thick(22.0, 18.0, 27.0, 15.0 - o as f32, 1.4, ra[1]);
            im.ball(16.0, 19.0, 7.0, 7.5, a);
            for y in [14, 18, 23] { im.line(11, y, 14, y + 1, ra[1]) }
            for (x, y) in [(12.0, 9.0), (16.0, 7.0), (20.0, 9.0)] { im.thick(16.0, 12.0, x, y, 1.6, rb[2]); im.ell(x, y, 2.4, 1.8, rb[3]) }
            for x in [12, 18] { im.rect(x, 17, 3, 3, dark); im.rect(x + 1, 17, 1, 2, rgb(0xffb040)) }
            im.rect(14, 22, 5, 1, dark);
        }
        "ember" => {
            let w = t.sin() * 1.5;
            im.blob(&[(16.0 + w, 5.0), (22.0, 12.0), (24.0, 19.0), (20.0, 26.0), (12.0, 26.0), (8.0, 19.0), (10.0, 13.0), (13.0 - w, 11.0)], ra[2]);
            im.blob(&[(16.0 - w, 11.0), (20.0, 17.0), (20.0, 22.0), (16.0, 25.0), (12.0, 22.0), (12.0, 17.0)], rb[2]);
            im.ell(16.0, 21.0, 3.0, 3.0, rb[4]);
            for x in [13, 18] { im.rect(x, 18, 2, 3, dark) }
        }
        "bonelamp" => {
            let o = if f % 2 == 1 { 1 } else { -1 };
            im.rect(13 + o.min(0), 24, 2, 5, ra[1]); im.rect(18 + o.max(0), 24, 2, 5, ra[2]);
            im.rect(15, 15, 2, 9, ra[2]); for y in [16, 18, 20] { im.rect(12, y, 9, 1, ra[2]); im.rect(18, y, 3, 1, ra[1]) } im.rect(12, 23, 8, 2, ra[1]);
            im.ball(16.0, 9.5, 6.0, 5.5, a); im.rect(13, 14, 7, 2, ra[1]);
            for x in [12, 17] { im.rect(x, 9, 3, 3, dark); im.set(x + 1, 10, rb[3]) }
            im.set(14, 14, dark); im.set(16, 14, dark); im.set(18, 14, dark);
            im.line(21, 17, 25, 19 + o, ra[2]); im.rect(24, 20 + o, 5, 6, rb[2]); im.rect(25, 21 + o, 2, 3, rb[4]); im.rect(24, 19 + o, 5, 1, dark);
        }
        _ => {
            for i in 0..5 { let x = 9.0 + i as f32 * 3.5; im.thick(x, 18.0, x + (t + i as f32 * 1.7).sin() * 2.0, 26.0 + (t + i as f32).cos() * 1.5, 1.8, ra[1]) }
            im.ball(16.0, 15.0, 8.0, 9.0, a);
            for x in [12, 18] { im.ell(x as f32 + 1.0, 14.0, 1.8, 2.6, rb[4]); im.set(x + 1, 14, dark) }
        }
    }
    im.outline();
    im
}

/// Lamp glow, butterflies, birds and friends. 8x8.
pub fn ambient(kind: &str, f: u8) -> Img {
    let mut im = Img::new(8, 8);
    match kind {
        "butterfly" => { let c = [0xf0a040u32, 0x80a0f0, 0xf080b0][(f / 2) as usize % 3]; let r = ramp(c); if f % 2 == 0 { im.rect(0, 1, 3, 3, r[2]); im.rect(4, 1, 3, 3, r[1]); im.rect(1, 4, 2, 2, r[3]); im.rect(4, 4, 2, 2, r[2]) } else { im.rect(2, 1, 1, 4, r[2]); im.rect(4, 1, 1, 4, r[1]) } im.rect(3, 1, 1, 5, rgb(0x2a1c30)) }
        "bird" => { let r = ramp(0x6a8ac0); im.ell(4.0, 5.0, 2.8, 2.2, r[2]); im.rect(5, 1 + (f % 2) as i32, 3, 3, r[2]); im.set(6, 2 + (f % 2) as i32, rgb(0x201828)); im.set(7, 3 + (f % 2) as i32, rgb(0xf0a030)); im.rect(0, 3, 2, 2, r[1]); im.rect(3, 6, 3, 1, rgb(0xf4e8d8)); im.set(4, 7, rgb(0x8a5a30)) }
        "moth" => { let r = ramp(0xd8c4f8); if f % 2 == 0 { im.rect(0, 1, 3, 4, r[2]); im.rect(4, 1, 3, 4, r[3]) } else { im.rect(2, 0, 1, 5, r[2]); im.rect(4, 0, 1, 5, r[3]) } im.rect(3, 1, 1, 5, rgb(0xffe8a0)) }
        _ => {}
    }
    im
}
