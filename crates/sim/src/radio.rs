//! The radio at home: four programmes, new every morning. What is said comes from `data/radio.txt`.
use crate::data::*;
use crate::works::Stage;
use crate::world::*;
use std::sync::LazyLock;

/// What the radio can be turned to.
pub const STATIONS: [&str; 4] = ["Weather", "What's On", "Field and Shore", "Evening Post"];

/// Every section with its lines, in order.
pub static SCRIPT: LazyLock<Vec<(&str, Vec<&str>)>> = LazyLock::new(|| {
    let mut v: Vec<(&str, Vec<&str>)> = vec![];
    for l in include_str!("../data/radio.txt").lines().filter(|l| !l.is_empty() && !l.starts_with('#')) {
        if let Some(s) = l.strip_prefix('[') {
            v.push((s.trim_end_matches(']'), vec![]))
        } else if let Some((en, _)) = l.split_once(" = ") {
            v.last_mut().expect("a section first").1.push(en)
        }
    }
    v
});
fn lines(section: &str) -> &'static [&'static str] {
    SCRIPT.iter().find(|s| s.0 == section).map_or(&[], |s| &s.1)
}
/// The `n`th line of these sections taken together, in an order that jumps about but reads out all of them before repeating any.
fn nth(sections: &[&str], n: usize) -> String {
    let all: Vec<&str> = sections.iter().flat_map(|s| lines(s)).copied().collect();
    let stride = [17, 13, 11, 7].into_iter().find(|p| all.len() % p != 0).unwrap_or(1);
    all[n * stride % all.len()].into()
}

impl World {
    /// What a station has to say today, a paragraph at a time.
    pub fn programme(&self, station: usize) -> Vec<String> {
        let day = self.day as usize;
        let season = self.season();
        match station {
            0 => {
                let sun = ["sun.spring", "sun.summer", "sun.fall", "sun.winter"][((self.day + 1) / 28 % 4) as usize];
                let sky: &[&str] = match self.tomorrow {
                    Weather::Sun => &["sun", sun],
                    Weather::Rain => &["rain"],
                    Weather::Storm => &["storm"],
                    Weather::Snow => &["snow"],
                    Weather::Wind => &["wind"],
                    Weather::Heat => &["heat"],
                };
                vec![nth(&["hello"], day), nth(sky, day)]
            }
            1 => self.whats_on(),
            2 => {
                let own = ["tips.spring", "tips.summer", "tips.fall", "tips.winter"][season];
                vec![nth(&["tips"], day * 2), nth(&["tips"], day * 2 + 1), nth(&[own], day)]
            }
            _ => {
                let serial = lines("serial");
                vec![nth(&["letters"], day * 2), nth(&["letters"], day * 2 + 1), serial[day % serial.len()].into()]
            }
        }
    }

    /// The festival the calendar will know about once you have heard this.
    pub fn coming_up(&self) -> Option<&'static FestDef> {
        (0..8).find_map(|k| {
            let on = ((((self.day + k) / 28) % 4) as usize, (self.day + k) % 28 + 1);
            DATA.fests.iter().find(|f| (f.season, f.day) == on)
        })
    }

    /// The next festival, birthdays, and whatever the day of the week brings.
    fn whats_on(&self) -> Vec<String> {
        let day = self.day as usize;
        let mut v = vec![];
        // the day of the year, `k` days from now
        let date = |k: u32| ((((self.day + k) / 28) % 4) as usize, (self.day + k) % 28 + 1);
        let ahead = |k: u32, what: &str| match k {
            0 => format!("Today: {what}."),
            1 => format!("Tomorrow: {what}."),
            _ => format!("In {k} days: {what}."),
        };
        if let Some((k, f)) = (0..8).find_map(|k| DATA.fests.iter().find(|f| (f.season, f.day) == date(k)).map(|f| (k, f))) {
            v.push(ahead(k, &f.name));
            v.push(match k {
                0 => nth(&["today"], day),
                1 => nth(&[&format!("eve.{}", f.id)], 0),
                _ => nth(&[&format!("fest.{}", f.id)], k as usize),
            })
        }
        for k in 0..4 {
            for n in DATA.npcs.iter().filter(|n| n.birthday == date(k)) {
                if !matches!(n.id.as_str(), "isolde" | "vesper") && !self.not_arrived(&n.id) {
                    v.push(match k {
                        0 => format!("{} has a birthday today.", n.first),
                        1 => format!("{} has a birthday tomorrow.", n.first),
                        _ => format!("{} has a birthday in {k} days.", n.first),
                    })
                }
            }
        }
        let week = match self.weekday() {
            3 => "thursday",
            4 => "friday",
            5 => "saturday",
            6 if self.stage("bandstand") == Stage::Done => "sunday",
            _ => "",
        };
        // a festival has the evening to itself
        if !week.is_empty() && !v.first().is_some_and(|s| s.starts_with("To")) {
            v.push(nth(&[week], day / 7))
        }
        if self.day % 28 >= 24 {
            v.push(nth(&[["turn.spring", "turn.summer", "turn.fall", "turn.winter"][self.season()]], day))
        }
        if v.is_empty() {
            v.push(nth(&["plain"], day))
        }
        v
    }
}
