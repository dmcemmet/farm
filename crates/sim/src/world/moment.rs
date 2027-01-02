//! What is going on at the very moment of saving: a scene, a talk, a floor of the mine, and where everybody has got to.
//!
//! It follows the world in a save as a piece of its own. If it can't be read, or an update has come in between, the
//! world opens without it and nothing that lasts is lost: a scene cut short plays again from the start.
use super::*;
use crate::{event::Scene, festival::Fest, mine::*, tale::Chat};
use std::borrow::Cow;

/// Between the world and the moment. No line of a save starts like this otherwise.
const MARK: &str = "\n---moment ";
const HERE: &str = env!("CARGO_PKG_VERSION");

/// Where a neighbour is, which way they face, where they are going, and how.
type Whereabouts = (MapId, (f32, f32), Dir, Vec<(MapId, i32, i32)>, String, (u32, u8, f32, f32));

#[derive(Serialize, Deserialize)]
struct Floor<'a> {
    floor: u32,
    mons: Cow<'a, [Mon]>,
    shots: Cow<'a, [Shot]>,
    kind: FloorKind,
    ladder: bool,
    count: u32,
}

#[derive(Serialize, Deserialize)]
struct Moment<'a> {
    scene: Option<Cow<'a, Scene>>,
    chat: Option<Cow<'a, Chat>>,
    fest: Option<Cow<'a, Fest>>,
    mine: Option<Floor<'a>>,
    folk: Vec<Whereabouts>,
    herd: Vec<(Option<MapId>, f32, f32, Dir)>,
    greeted: Cow<'a, BTreeSet<(usize, usize)>>,
    dents: Vec<((MapId, i32, i32), u8)>,
    breaking: ((i32, i32), i32),
    swim: bool,
    seat: Option<(f32, f32)>,
    acc_min: f32,
}

impl World {
    /// What is going on right now, as the second part of a save.
    pub(super) fn moment(&self) -> Result<String, String> {
        let m = Moment {
            scene: self.scene.as_ref().map(Cow::Borrowed),
            chat: self.chat.as_ref().map(Cow::Borrowed),
            fest: self.fest.as_ref().map(Cow::Borrowed),
            mine: self.mine.as_ref().filter(|_| self.p.map == MapId::Mine).map(|m| Floor {
                floor: m.floor,
                mons: Cow::Borrowed(&m.mons),
                shots: Cow::Borrowed(&m.shots),
                kind: m.kind,
                ladder: m.ladder,
                count: m.count,
            }),
            folk: self
                .npcs
                .iter()
                .map(|n| {
                    let path = n.path.iter().copied().collect();
                    (n.map, (n.x, n.y), n.dir, path, n.goal.clone(), (n.line_no, n.stroll, n.wait, n.pause))
                })
                .collect(),
            herd: self.animals.iter().map(|a| (a.map, a.x, a.y, a.dir)).collect(),
            greeted: Cow::Borrowed(&self.greeted),
            dents: self.dents.iter().map(|(k, n)| (*k, *n)).collect(),
            breaking: self.breaking,
            swim: self.p.swim,
            seat: self.p.seat,
            acc_min: self.acc_min,
        };
        let playing = self.scene.as_ref().map_or("", |s| &s.id);
        Ok(format!("{MARK}{HERE} {playing}\n{}", ron::to_string(&m).map_err(|e| e.to_string())?))
    }

    /// The world's part of a save, and the moment's if there is one.
    pub(super) fn parted(s: &str) -> (&str, Option<&str>) {
        s.split_once(MARK).map_or((s, None), |(w, m)| (w, Some(m)))
    }

    /// Carry on from there. False if only the lasting part of the save could be used.
    pub(super) fn resume(&mut self, s: &str) -> bool {
        let (head, body) = s.split_once('\n').unwrap_or((s, ""));
        let (made, playing) = head.split_once(' ').unwrap_or((head, ""));
        let m = if made == HERE { ron::from_str::<Moment>(body).ok() } else { None };
        let Some(m) = m.filter(|m| m.folk.len() == self.npcs.len() && m.herd.len() == self.animals.len()) else {
            self.seen_events.remove(playing);
            return false;
        };
        self.scene = m.scene.map(Cow::into_owned);
        self.chat = m.chat.map(Cow::into_owned);
        self.fest = m.fest.map(Cow::into_owned);
        self.mine = m.mine.map(|f| {
            let (map, start) = self.floor_plan(f.kind, f.floor);
            let friend = (f.kind == FloorKind::Under).then(|| crate::hunter::beside(start));
            Box::new(Mine {
                floor: f.floor,
                map,
                mons: f.mons.into_owned(),
                shots: f.shots.into_owned(),
                bolts: vec![],
                count: f.count,
                stop: 0.0,
                kind: f.kind,
                ladder: f.ladder,
                start,
                friend,
                spared: false,
            })
        });
        for (n, (map, at, dir, path, goal, (line_no, stroll, wait, pause))) in self.npcs.iter_mut().zip(m.folk) {
            (n.map, (n.x, n.y), n.dir, n.path, n.goal) = (map, at, dir, path.into(), goal);
            (n.line_no, n.stroll, n.wait, n.pause) = (line_no, stroll, wait, pause)
        }
        for (a, h) in self.animals.iter_mut().zip(m.herd) {
            (a.map, a.x, a.y, a.dir) = h
        }
        self.greeted = m.greeted.into_owned();
        self.dents = m.dents.into_iter().collect();
        self.breaking = m.breaking;
        (self.p.swim, self.p.seat, self.acc_min) = (m.swim, m.seat, m.acc_min);
        self.find_company();
        true
    }
}
