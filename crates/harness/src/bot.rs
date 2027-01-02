//! A monkey with a controller. It has no idea what it is doing, which is the point.
use crate::*;
use sim::rng::Rng;

/// Mash for `frames`; reports the first broken promise.
pub fn mash(seed: u64, frames: usize) -> Result<String, String> {
    let mut q = Rng::new(seed);
    let maps = [
        (MapId::Farm, 47, 23),
        (MapId::Town, 60, 45),
        (MapId::Forest, 32, 18),
        (MapId::Beach, 33, 17),
        (MapId::Mountain, 31, 14),
        (MapId::Inn, 9, 8),
        (MapId::FarmHouse, 5, 6),
    ];
    let (m, x, y) = maps[seed as usize % maps.len()];
    let mut r = Rig::world(seed as u32 % 4, 3 + seed as u32 % 20, 9.0).at(m, x, y, Dir::Down).with(lived_in);
    if seed % 8 == 7 {
        r.g.w.enter_floor(1 + (seed as u32 * 13) % 95)
    }
    r.g.save(); // what it comes back to when it wanders out through the title screen
    let start = r.g.w.day;
    let mut pick = move |n: u32| (q.next() % n as u64) as u32;
    for f in 0..frames {
        if f % 9 == 0 {
            for a in [Act::Up, Act::Down, Act::Left, Act::Right, Act::Use, Act::Walk] {
                r.i.release(a)
            }
            match pick(20) {
                0..=8 => {
                    let a = Act::ALL[pick(4) as usize];
                    r.i.press(a)
                }
                9..=11 => r.i.press(Act::Use),
                12..=13 => r.tap(Act::Interact),
                14 => {
                    let a = Act::ALL[pick(33) as usize];
                    r.tap(a)
                }
                15 => {
                    let (w, h) = (r.i.screen.0 as u32, r.i.screen.1 as u32);
                    let p = (pick(w) as f32, pick(h) as f32);
                    r.point(p.0, p.1);
                    if pick(3) == 0 {
                        r.right_click()
                    } else {
                        r.click()
                    }
                }
                16 => r.i.scroll = pick(5) as f32 - 2.0,
                17 => {
                    r.i.device =
                        [Device::Keys, Device::Touchpad, Device::Xbox, Device::PlayStation, Device::Deck, Device::Nintendo]
                            [pick(6) as usize];
                    r.g.settings.layout = pick(4) as u8;
                    r.i.point = [(0.0, 0.0), (0.7, -0.3), (-1.0, 0.0)][pick(3) as usize]
                }
                18 => {
                    r.i.screen = [(1280, 800), (1920, 1080), (640, 360), (2560, 1440), (900, 1400)][pick(5) as usize];
                    r.i.pinch = pick(3) as f32 * 0.3 - 0.3
                }
                _ => r.tap(Act::Back),
            }
        }
        if f % 1500 == 1499 && r.g.w.scene.is_none() {
            r.g.w.min += 180.0
        }
        if r.g.screen != Screen::Play || r.g.quit {
            r.g.quit = false;
            if !r.g.load(0) {
                let mut w = World::new(seed, "M", "B", Avatar::default());
                w.outfit();
                r.g.start(w, 0)
            }
        }
        r.step();
        let w = &r.g.w;
        let p = &w.p;
        if !(p.x.is_finite() && p.y.is_finite()) || p.gold < 0 || p.stamina > p.max_stamina + 0.5 || p.health > p.max_health + 0.5
        {
            return Err(format!(
                "seed {seed} frame {f}: impossible farmer {} {} gold {} energy {} health {}",
                p.x, p.y, p.gold, p.stamina, p.health
            ));
        }
        if p.inv.iter().flatten().any(|s| s.n == 0 || s.n > s.max()) {
            return Err(format!("seed {seed} frame {f}: impossible stack"));
        }
        if f % 2000 == 1999 {
            let a = w.save()?;
            let b = World::load(&a)?.save()?;
            if a != b {
                let i = a.bytes().zip(b.bytes()).position(|(x, y)| x != y).unwrap_or(0);
                let cut = |s: &str| s.chars().skip(i.saturating_sub(60)).take(120).collect::<String>();
                return Err(format!("seed {seed} frame {f}: a save changes when loaded: {} / {}", cut(&a), cut(&b)));
            }
        }
    }
    Ok(format!("seed {seed}: {} days, ended in {:?} with {}g", r.g.w.day as i64 - start as i64, r.g.w.p.map, r.g.w.p.gold))
}
