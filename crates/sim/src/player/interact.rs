//! Talking to, opening and reading things.
use super::*;

/// Which of them is the drowned man nobody could name.
const SAILOR: usize = 11;

/// What it says on the stones of the graveyard, in the order they are numbered on the map.
const GRAVES: [&str; 14] = [
    "ODILE VANE. 'She kept the farm.' There is always a fresh flower, and nobody admits to it.",
    "TOM STONE. 'He stayed at the wheel.' A cup of tea stands in front of it, still warm.",
    "A fiddle, carved in pale stone. The name under it has been worn away by somebody's thumb.",
    "DAVY RUDD. 'Lent to the sea.' There is nobody under this one. The sea never gave him back.",
    "WINIFRED TUCK, baker. 'She got up at four for forty years. Let her sleep.'",
    "OLD MRS CRANE, of the Chandlery. 'Never missed a morning.'",
    "PIP, a hen. 'She was a good listener.'",
    "HORACE PLUM, beekeeper. 'He was told to stand still.'",
    "CONSTANCE BELL, builder. She made this cross herself, and left the bill.",
    "THE THREE MISSES HAY. 'At last, a bit of quiet.' It doesn't say which one chose that.",
    "CAPTAIN MARROW. 'He knew these rocks like the back of his hand.' The stone is a broken mast.",
    "A SAILOR. 'We never learned his name. He had a good hat.'",
    "DOROTHEA PINK, aged 101. 'And another thing.'",
    "BISCUIT, a dog. 'He brought it back every time.'",
];

impl World {
    /// The thing an "interact" press would do right now; used for the HUD hint.
    pub fn hint(&self, t: (i32, i32)) -> Option<String> {
        let m = self.p.map;
        if self.p.swim {
            return Some("Search the Water".into());
        }
        if let Some(n) = self.npc_near(t) {
            return Some(format!("Talk to {}", DATA.npcs[n].first));
        }
        if self.ward_near(t) && !self.guest_at(t) {
            return Some("Talk to Morwen".into());
        }
        if self.guest_near(t) || self.friend_near(t) {
            return Some("Talk to Torsten".into());
        }
        if let Some(k) = self.pupil_near(t) {
            return Some(format!("Talk to {}", ["Lottie", "Wilf"][k]));
        }
        if self.lamp_for_me(t).is_some() {
            return Some("Light the Lamp".into());
        }
        if let Some(a) = self.animal_near(t) {
            return Some(format!("Pet {}", self.animals[a].name));
        }
        if let Some(s) = self.work_at(m, t.0, t.1) {
            return Some(if self.works.contains_key(s.id) { "See the Plans" } else { "Look" }.into());
        }
        if self.goat(m) == Some(t) {
            return Some("Stroke the Goat".into());
        }
        if let Some(i) = self.row_at(m, t.0, t.1) {
            return Some(self.chore(i).map_or("Look", |c| c.hint()).into());
        }
        if let Some(o) = self.obj(m, t.0, t.1) {
            return Some(match o {
                Obj::Forage(i) => format!("Pick {}", i.def().name),
                Obj::Machine { out: Some(_), left, .. } if *left <= 0.0 => "Collect".into(),
                Obj::Machine { id, out: Some(s), .. } if id.key() == "cask" => {
                    format!("Take Out ({})", crate::lang::tr(["silver", "gold", "lucent"][s.q.clamp(1, 3) as usize - 1]))
                }
                Obj::Machine { id, input: Some(_), .. } if id.key() == "cask" => "See How Long".into(),
                Obj::Machine { id, input: None, .. } if !id.key().starts_with("sprink") && id.key() != "scarecrow" => {
                    format!("Use {}", id.def().name)
                }
                Obj::Chest(_) => "Open Chest".into(),
                Obj::Tree { fruit, .. } if *fruit > 0 => "Pick Fruit".into(),
                Obj::Tree { stage: 4, .. } => "Shake".into(),
                Obj::Ladder => "Climb Down".into(),
                Obj::Lift => "Use Lift".into(),
                Obj::Lever(false) => "Pull Lever".into(),
                Obj::Treasure(_) => "Open".into(),
                Obj::Cache(_, false) => "Search".into(),
                Obj::Fountain(false) => "Drink".into(),
                Obj::Deco(i) if i.key() == "garden_bench" => "Sit".into(),
                Obj::Deco(i) if self.admire(i.key()).is_some() => "Look".into(),
                _ => return None,
            });
        }
        if m.tilled() {
            if let Some(Soil { crop: Some(c), .. }) = self.soil.get(&t) {
                if c.ripe() {
                    return Some(format!("Harvest {}", c.item.def().name));
                }
            }
        }
        if let Some(h) = self.pond_hint(t) {
            return Some(h.into());
        }
        if self.p.seat.is_some() {
            return None;
        }
        if self.wants_filling(t) {
            return Some("Fill the Can".into());
        }
        if self.can_dance() && self.prop_at(m, t.0, t.1).is_none() {
            return Some("Dance".into());
        }
        if self.inn_evening() && self.prop_at(m, t.0, t.1).is_some_and(|p| p.kind == "roundbell") {
            return Some(format!("Buy a Round ({}g)", self.round_price()));
        }
        self.prop_at(m, t.0, t.1)
            .filter(|p| m == MapId::FarmHouse || !matches!(p.kind.as_str(), "kitchen" | "stove" | "bigbed" | "bed" | "wardrobe"))
            .and_then(|p| if p.kind == "quietbell" && self.gate_turn() { Some("Take a Turn") } else { prop_hint(&p.kind) })
            .map(|s| s.into())
    }

    pub fn prop_at(&self, m: MapId, x: i32, y: i32) -> Option<&Prop> {
        self.map(m)
            .props
            .iter()
            .chain(self.pegged_out(m))
            .find(|p| p.covers(x, y) && !self.unseen(&p.kind, p.var) && prop_hint(&p.kind).is_some())
    }

    /// With the can along and room in it: at a well or a pump, or by any water with the can in hand.
    fn wants_filling(&self, t: (i32, i32)) -> bool {
        let can = |s: &Stack| s.id.key() == "can";
        self.p.water < self.can_holds()
            && self.can_fill(t)
            && match self.prop_at(self.p.map, t.0, t.1) {
                Some(_) => self.p.inv.iter().flatten().any(can),
                None => self.p.held().is_some_and(can),
            }
    }

    /// The button that does whatever there is to do on a tile. Whatever is nearest to being alive comes first.
    pub fn interact(&mut self, t: (i32, i32)) {
        let m = self.p.map;
        let (x, y) = t;
        if self.fest_interact(t) {
            return;
        }
        if let Some(n) = self.npc_near(t) {
            return self.talk(n);
        }
        if self.ward_near(t) && !self.guest_at(t) {
            return self.meet_ward();
        }
        if self.guest_near(t) {
            return self.meet_guest();
        }
        if self.friend_near(t) {
            return self.meet_friend();
        }
        if let Some(k) = self.pupil_near(t) {
            return self.ask_pupil(k);
        }
        if let Some(k) = self.lamp_for_me(t) {
            return self.light_lamp(k);
        }
        if let Some(a) = self.animal_near(t) {
            return self.pet_animal(a);
        }
        if let Some(s) = self.work_at(m, x, y) {
            return self.look_at_work(s);
        }
        if self.goat(m) == Some(t) {
            return self.stroke_goat();
        }
        if let Some(i) = self.row_at(m, x, y) {
            return self.tend_row(i);
        }
        if self.interact_obj(x, y) {
            return;
        }
        if m.tilled() && self.soil.get(&t).is_some_and(|s| s.crop.as_ref().is_some_and(|c| c.ripe())) {
            self.harvest(x, y);
            return;
        }
        if self.p.seat.is_some() || self.use_pond(t) {
            return;
        }
        if self.wants_filling(t) {
            return self.fill_can(t);
        }
        let Some(kind) = self.prop_at(m, x, y).map(|p| p.kind.clone()) else {
            if self.can_dance() {
                self.start_dancing()
            }
            return;
        };
        self.use_prop(&kind, t)
    }

    /// Something that stands there and can be used, read or looked at.
    fn use_prop(&mut self, kind: &str, (x, y): (i32, i32)) {
        let m = self.p.map;
        match kind {
            "shipbin" => self.ev.push(Ev::Open(Ui::Ship)),
            "wardrobe" if self.p.map == MapId::FarmHouse => self.ev.push(Ev::Open(Ui::Wardrobe)),
            "mailbox" => self.ev.push(Ev::Open(Ui::Mail)),
            "calendar" => self.ev.push(Ev::Open(Ui::Calendar)),
            "houseplan" => self.ev.push(Ev::Open(Ui::Arrange)),
            "postcards" => self.ev.push(Ev::Open(Ui::Cards)),
            "radio" => self.ev.push(Ev::Open(Ui::Radio)),
            "board" => self.ev.push(Ev::Open(Ui::Board)),
            "innboard" => self.ev.push(Ev::Open(Ui::Board)),
            "board_chest" => self.claim_rank(),
            "vesper_shrine" if self.flag("vesper_met") => self.ev.push(Ev::Open(Ui::Perks)),
            "flame_shrine" => {
                if self.flag("vesper_met") {
                    self.ev.push(Ev::Open(Ui::Shrine))
                } else {
                    self.toast("Four empty bowls, one for each season.")
                }
            }
            "kitchen" | "stove" if m == MapId::FarmHouse => self.ev.push(Ev::Open(Ui::Cook)),
            "bigbed" | "bed" if m == MapId::FarmHouse => self.ev.push(Ev::Open(Ui::Sleep)),
            "mine_gate" => self.enter_mine_gate(),
            "counter" => self.use_counter(m),
            "chair" | "bench" | "armchair" | "sofa" if self.seat_at(m, x, y).is_some() => self.sit(x, y),
            "piano" => {
                self.sfx("magic");
                self.toast(
                    [
                        "You play the one tune you know, with both hands for most of it.",
                        "You play what Gus sings on Fridays. It's kinder to the song.",
                        "You play a chord, and then you look for the next one. It's a good chord.",
                    ][self.min as usize / 7 % 3],
                )
            }
            "parlourscope" => {
                let s = if !(360.0..1140.0).contains(&self.min) {
                    if self.raining() {
                        "Cloud, from one side of the sky to the other."
                    } else {
                        "You find a star that you can't see without it. You don't tell anybody which."
                    }
                } else {
                    "You can see right down to the harbour. Somebody there is waving, and not at you."
                };
                self.toast(s)
            }
            "bathtub" => {
                let k = self.stat("bath_day");
                if k == self.day + 1 {
                    return self.toast("The water's cold. You've had one bath today.");
                }
                self.stats.insert("bath_day".into(), self.day + 1);
                self.pass_time(30.0);
                self.p.stamina = (self.p.stamina + 30.0).min(self.p.max_stamina);
                self.sfx("swim");
                self.toast("Half an hour in hot water. You feel much better: stamina +30.")
            }
            "fishtank" => {
                self.sfx("bite");
                self.toast("They come up, all three of them, and then they look at you until you go.")
            }
            "catbasket" => {
                self.sfx("squeak");
                self.toast("The cat doesn't wake up. It just gets louder.")
            }
            "seedshelf" => match self.old_shelf().count_ones() {
                0 => self.toast("Five empty stands, and five labels. Juniper has left room for what people used to grow here."),
                5 => self.toast("All five of them, side by side. It hasn't been like this since there were gardens by the harbour."),
                n => self.toast(format!("What people used to grow here: {n} of 5.")),
            },
            "globe" => {
                self.sfx("ui_move");
                self.toast(
                    [
                        "It stops with your finger on the sea. It's nearly all sea.",
                        "It stops on a country that isn't called that any more.",
                        "Wickmere isn't on it. Somebody has inked in a dot where it ought to be.",
                    ][self.min as usize / 7 % 3],
                )
            }
            "inncat" => {
                self.sfx("squeak");
                self.toast(
                    [
                        "Ballast opens one eye, and closes it.",
                        "Ballast purrs like a small mill.",
                        "Ballast puts a paw on your boot. You live here now.",
                    ][self.min as usize / 7 % 3],
                )
            }
            "roundbell" => self.buy_round(),
            "buffet" => self.use_buffet(),
            "stall" => {
                if self.weekday() == 5 && self.min < 1140.0 {
                    self.ev.push(Ev::Open(Ui::Shop("market".into())))
                } else {
                    self.toast("Market stalls. Zephyrine sets up here on Saturdays.")
                }
            }
            "memorial" => {
                let s = if self.flag("isolde_free") {
                    "'ISOLDE VANE, Lampkeeper. She held the door.' The last line has been carved anew."
                } else {
                    "Names of the Wickmere miners who came home. The bottom line has been chiselled smooth."
                };
                self.ev.push(Ev::Note(s.into()));
            }
            "grave" => {
                let k = self.prop_at(m, x, y).map_or(0, |p| p.var as usize);
                let s = match GRAVES.get(k) {
                    Some(_) if k == SAILOR && self.flag("varley_named") => {
                        "JOSEPH VARLEY, of the Margery. 'He came home by the light.' The hat has been brushed."
                    }
                    Some(s) => s,
                    None if self.flag("isolde_free") => "This plot was being kept for Isolde Vane. She has planted beans in it.",
                    None => "A plot with no stone. Somebody keeps the grass short, and can't say who it's for.",
                };
                self.ev.push(Ev::Note(s.to_string()))
            }
            "billboard" => self.ev.push(Ev::Note(
                "THE EVERLIGHT WORKS. Varley Light and Power will build here. 'You need never be in the dark again.'".into(),
            )),
            "crypt" => self.ev.push(Ev::Note("THE QUILLS. Under that, in smaller letters: 'There is still room.'".into())),
            "margery" => self.ev.push(Ev::Note(
                if self.flag("vault_done") {
                    "MARGERY QUILL. 'She paid for the light.' In the empty place beside her there's a ship's log book, tied up with blue ribbon."
                } else {
                    "MARGERY QUILL. 'She paid for the light.' There's an empty place beside her, and no name on it."
                }
                .into(),
            )),
            "hulk" => self.ev.push(Ev::Note(
                if self.flag("vault_open") {
                    "The Margery. She was held off the harbour until the last of her boats was away."
                } else {
                    "An old ship, with her back broken on the rocks. The name has worn off. There's only an M left."
                }
                .into(),
            )),
            "quietsign" => {
                let k = self.map(m).props.iter().find(|p| p.covers(x, y)).map_or(0, |p| p.var);
                self.read_sign(k)
            }
            "mare" if !self.unseen("mare", 0) => self.toast("Minnow breathes down your neck. She smells of apples."),
            "briar" if !self.flag("hush_open") => self.toast("Thorns, as thick as your wrist. They've grown into each other, and an axe only makes them cross."),
            "stairdown" => self.toast(if self.flag("unsaid_done") {
                "Forty-one steps. It's quiet down there, and it's only the ordinary kind of quiet now."
            } else {
                "Forty-one steps, and no light at the bottom. Not without Torsten."
            }),
            "hearseat" => self.hear_seat(),
            "whisperbowl" => {
                let k = self.map(m).props.iter().find(|p| p.covers(x, y)).map_or(0, |p| p.var);
                self.hear_bowl(k as usize)
            }
            "namepost" => self.read_post(x, y),
            "fenbell" => self.ring_fen(),
            "yearrack" => self.read_rack(),
            "oldvine" => self.toast(if self.season() == 3 {
                "You put your hand on it. It's cold, and then, a long way in, it isn't."
            } else {
                "As thick as a barrel, and still coming into leaf. Nobody has asked it to for a very long time."
            }),
            "culvert" => self.try_culvert(),
            k @ ("drainwheel" | "drainlever" | "portcullis" | "waterstaff" | "drainmark" | "paddle" | "chapelbell" | "sluicegate") => {
                let k = k.to_string();
                self.drain_prop(&k, x, y)
            }
            "hurdle" => self.toast(if self.flag("fen_open") {
                "The hurdle stands open. The cord is still tied round the top, in a bow."
            } else if self.seen_events.contains("fen_bell") {
                "Woven hazel, tied from the other side. You can't reach the knots."
            } else {
                "A hurdle across a path that goes down into the mist. You were just thinking of something else. What was it?"
            }),
            "reedhouse" => {
                let k = self.prop_at(m, x, y).map_or(0, |p| p.var as usize);
                if k == crate::map::fen::HATCH {
                    return self.knock_at_the_hatch();
                }
                self.toast(crate::reed::AT_HOME[k % 9])
            }
            "reedpump" => {
                self.sfx("clang");
                self.toast("It doesn't cough any more. It's so cold that it makes your teeth hum.")
            }
            "mudpump" => {
                self.sfx("clang");
                self.toast("You work the handle, in case. It coughs, and there's water. It was a good pump.")
            }
            "seachest" => self.toast(if self.errand_done("testament") {
                "It's empty now, except for the smell of tar."
            } else {
                "A sea chest. The lid has swollen shut."
            }),
            "tablet" => {
                let k = self.map(m).props.iter().find(|p| p.covers(x, y)).map_or(0, |p| p.var);
                self.read_tablet(k as usize)
            }
            "bellshrine" => self.touch_altar(),
            "quietbell" if self.gate_turn() => self.sit_by_bell(),
            "quietbell" if self.flag("quiet_bell") => self.toast("It has never rung. It's always warm."),
            "keeper" if m == MapId::Mine => self.toast("A woman made of stone. She's holding her lamp out to the next one."),
            "keeper" => self.ev.push(Ev::Note(
                "A stone woman with a lantern. The candle in it is a real one, and somebody lights it every night.".into(),
            )),
            "lantern_tower" => {
                let s = if self.flag("lantern_lit") {
                    "The Long Lantern burns. It is exactly as warm as you hoped."
                } else {
                    "The Long Lantern. Cold iron, clouded glass, four empty brackets."
                };
                self.ev.push(Ev::Note(s.into()));
            }
            "bookcase" => {
                let v = [
                    "'On Turnips, Vol. III': the author has strong feelings about volume II.",
                    "'The Slime Who Came to Tea.' Someone has drawn extra slimes.",
                    "'Lamps and Their Keepers.' Whole pages have gone blank with age, but only on alternate nights.",
                    "'A Farmer's Year': water daily, rest often, talk to your neighbours.",
                    "'Fishes of the Lampwater': the page about eels is damp.",
                    "A town ledger. One date is missing entirely.",
                ];
                let i = (self.day as usize + x as usize) % v.len();
                self.ev.push(Ev::Note(v[i].into()));
            }
            "telescope" => {
                let s = if self.hour() >= self.sun().1 {
                    "The stars bend around an empty place above Lantern Head."
                } else {
                    if m == MapId::Town {
                        "Water, all the way out. One sail, a long way off, that never seems to come nearer."
                    } else {
                        "You can see your farm from here. Somebody ought to weed it."
                    }
                };
                self.ev.push(Ev::Note(s.into()));
            }
            "fountain" => self.toast(if self.season() == 3 {
                "Frozen mid-splash. Someone has given the ice a scarf."
            } else {
                "Pennies wink at the bottom. Most of the wishes are Pim's."
            }),
            "ship" => self.ev.push(Ev::Note(
                "The 'Second Thoughts', trading ketch. Ottilie sends her up the coast with your turnips and gets news back."
                    .into(),
            )),
            "bandstand" => self.toast(if self.weekday() == 6 {
                "Caspian plays here on Sundays, and nobody pretends to be busy."
            } else {
                "Eight posts, one roof, very good echo."
            }),
            "bin" => self.toast(
                [
                    "An apple core and a very stern shopping list.",
                    "Somebody has folded their rubbish.",
                    "Empty. Barnaby checks them himself.",
                ][(x + y) as usize % 3],
            ),
            "fingerpost" => self
                .ev
                .push(Ev::Note("North: Hollow Ridge. South: Lampwater Beach. West: Wickfield Farm. East: mind the edge.".into())),
            "sundial" => self.toast(self.by_the_sun()),
            "hives" => self.toast(if self.season() == 3 {
                "Quiet. If you listen closely, there's a very small hum."
            } else {
                "They're busy. Linnea says to tell them the news."
            }),
            "sign" if m == MapId::Hill => self.ev.push(Ev::Note("South: Wickfield Farm. East: Hollow Ridge. Up: you'll want a rest halfway.".into())),
            "sign" => self.ev.push(Ev::Note(if x > 60 { "East: Wickmere" } else { "South: The Whisperwood" }.into())),
            k => {
                if let Some(s) = remark(k) {
                    self.toast(s)
                }
            }
        }
    }

    /// Opens the shop, if whoever keeps it is behind the counter.
    pub(super) fn use_counter(&mut self, m: MapId) {
        let Some(t) = crate::habits::trade(m) else { return };
        let here = |k: &&str| npc_ix(k).is_some_and(|i| self.npcs[i].map == m && self.npcs[i].path.is_empty() && !self.asleep(i));
        if !t.keepers.iter().any(here) {
            if t.off == Some(self.weekday()) {
                let day = ["Mondays", "Tuesdays", "Wednesdays", "Thursdays", "Fridays", "Saturdays", "Sundays"][self.weekday()];
                return self.toast(format!("A card on the counter: 'Closed on {day}.'"));
            }
            return self.toast(format!("Nobody at the counter. {} must be out.", DATA.npcs[npc_ix(t.keepers[0]).unwrap()].first));
        }
        self.ev.push(Ev::Open(match m {
            MapId::Smithy => Ui::Smith,
            MapId::Carpenter => Ui::Build,
            MapId::Ranch => Ui::Ranch,
            MapId::Museum => Ui::Museum,
            MapId::Store => Ui::Shop("store".into()),
            MapId::Inn => Ui::Shop("inn".into()),
            MapId::Tearoom => Ui::Shop("tearoom".into()),
            MapId::Harbour => Ui::Shop("harbour".into()),
            MapId::Bakery => Ui::Shop("bakery".into()),
            MapId::Florist => Ui::Shop("florist".into()),
            MapId::PostOffice => Ui::Cards,
            _ => Ui::Shop("clinic".into()),
        }));
    }

    /// What the button does with something that grows, or that you put there. False if there is nothing.
    pub(super) fn interact_obj(&mut self, x: i32, y: i32) -> bool {
        let m = self.p.map;
        let Some(o) = self.obj(m, x, y).cloned() else { return false };
        match o {
            Obj::Forage(id) => {
                self.remove(m, x, y);
                let lv = self.p.level(S_FORAGE) as f32;
                let q = if self.p.perk("naturalist") || self.rng.chance(lv / 30.0) {
                    2
                } else if self.rng.chance(lv / 15.0) {
                    1
                } else {
                    0
                };
                let luck = if self.p.perk("gatherer") { 0.25 } else { 0.0 } + if self.charm("gather_basket") { 0.2 } else { 0.0 };
                let n = 1 + self.rng.chance(luck) as u32;
                self.drop_at(x, y, Stack { id, n, q, of: None });
                self.sfx("rustle");
                self.xp(S_FORAGE, 7);
                self.count("forage", 1);
            }
            Obj::Machine { .. } => self.work_machine(x, y),
            Obj::Chest(_) => {
                self.sfx("chest");
                self.ev.push(Ev::Open(Ui::Chest(m, x, y)));
            }
            Obj::Tree { kind, stage, hp, fruit, age } => {
                if stage < 4 {
                    return true;
                }
                self.fx("treehit", x, y);
                self.sfx("rustle");
                if fruit > 0 && kind >= 10 {
                    let id = it(FRUIT_TREES[kind as usize - 10].0);
                    let q = (age / 112).min(3) as u8;
                    self.drop_at(x, y, Stack { id, n: fruit as u32, q, of: None });
                    self.xp(S_FARM, 6);
                    self.put(m, x, y, Obj::Tree { kind, stage, hp, fruit: 0, age });
                }
            }
            Obj::Ladder | Obj::Lever(_) | Obj::Treasure(_) | Obj::Cache(..) | Obj::Fountain(_) | Obj::Lift => {
                self.mine_interact(x, y)
            }
            Obj::Deco(id) => {
                let Some(s) = self.admire(id.key()) else { return false };
                self.toast(s)
            }
            _ => return false,
        }
        true
    }

    /// What you think when you look at something in your own garden.
    fn admire(&self, key: &str) -> Option<&'static str> {
        Some(match key {
            "garden_sundial" => self.by_the_sun(),
            "bird_bath" if self.season() == 3 => "Frozen. You tap the ice, and somebody in a tree tells you to hurry up.",
            "bird_bath" => "There's a feather in it, so somebody has been.",
            "garden_fountain" if self.season() == 3 => "It stopped in the middle of a sentence. It'll finish in spring.",
            "garden_fountain" => "You listen to it for a while. Nothing on the farm minds waiting.",
            "garden_gnome" => [
                "He looks as if he's just finished doing something.",
                "He's holding his breath. So are you. He wins.",
                "There's mud on his boots. It's fresh.",
                "You tell him about the turnips. He's heard worse.",
            ][self.day as usize % 4],
            _ => return None,
        })
    }

    fn by_the_sun(&self) -> &'static str {
        if self.season() == 3 || self.raining() {
            "It only counts the sunny hours. There aren't any today."
        } else {
            "About right. It has never been told about dinner time."
        }
    }
}

/// What the button would do with a piece of scenery. None if it does nothing.
pub fn prop_hint(k: &str) -> Option<&'static str> {
    Some(match k {
        "shipbin" => "Ship Goods",
        "board" => "Read Board",
        "innboard" => "Read Board",
        "board_chest" => "Claim Rewards",
        "vesper_shrine" => "Commune",
        "flame_shrine" => "Make Offering",
        "kitchen" | "stove" => "Cook",
        "bigbed" | "bed" => "Sleep",
        "wardrobe" => "Get Changed",
        "houseplan" => "Arrange the House",
        "piano" => "Play",
        "parlourscope" => "Look Through",
        "bathtub" => "Take a Bath",
        "fishtank" => "Feed the Fish",
        "catbasket" => "Stroke the Cat",
        "globe" => "Spin",
        "seedshelf" => "Look",
        "radio" => "Listen",
        "mailbox" => "Check Post",
        "calendar" => "Read",
        "postcards" => "Send a Card",
        "pigeonholes" => "Look",
        "mine_gate" => "Enter Mine",
        "counter" => "Shop",
        "chair" | "bench" | "armchair" | "sofa" => "Sit",
        "inncat" => "Stroke Ballast",
        "dartboard" | "bigfish" => "Look",
        "roundbell" => "Ring the Bell",
        "buffet" => "Help Yourself",
        "stall" => "Browse",
        "squarehole" => "Look",
        "holesign" | "memorial" | "sign" | "fingerpost" | "grave" | "crypt" | "billboard" | "tablet" | "epitaph" | "margery" => {
            "Read"
        }
        "whisperbowl" => "Listen",
        "namepost" | "drainmark" => "Read",
        "drainwheel" => "Turn",
        "drainlever" | "paddle" => "Pull",
        "chapelbell" => "Lift",
        "culvert" => "Go In",
        "portcullis" | "waterstaff" | "sluicegate" => "Look",
        "mudpump" | "reedpump" => "Pump",
        "hurdle" | "fenbell" | "mudhouse" | "mudchapel" | "raisehouse" | "raisechapel" | "reedhouse" | "reedchapel"
        | "mudcart" | "steeple" | "sunkroof" | "punt" | "eeltrap" | "peatcut" | "peatstack" | "reedstack" => "Look",
        "yearrack" => "Look at the Bottles",
        "oldvine" | "stonehut" | "winepress" | "treadtub" | "lastrack" => "Look",
        "mare" => "Stroke Minnow",
        "quietsign" | "briar" | "harker" | "waitseat" | "stairdown" | "niches" | "hearseat" | "tomb" | "hulk" | "cairn"
        | "seachest" | "chartpapers" | "bellshrine" | "quietbell" => "Look",
        "keeper" | "peg" | "mast" => "Look",
        "lantern_tower" => "Look",
        "bookcase" => "Read",
        "telescope" => "Look",
        "well" | "fountain" | "ship" | "bandstand" | "bin" | "postbox" | "pump" | "bicycle" | "cafe" | "topiary" | "sundial"
        | "hives" | "herbbed" | "wreck" | "nestbox" => "Look",
        _ => return None,
    })
}

/// What you think of a thing that has only ever one thing to be thought of it.
fn remark(kind: &str) -> Option<&'static str> {
    Some(match kind {
        "pigeonholes" => "A hole for everybody in Wickmere. Finn's has a crab in it.",
        "vesper_shrine" => "A moth of worn stone. It feels as if it's listening.",
        "dartboard" => "Three darts in the board. Eleven holes in the wall. Most are Greta's.",
        "bigfish" => "'Caught by N. Crabbe.' Under it, in pencil: 'Bought by N. Crabbe.'",
        "peg" => "A peg with a yellow ribbon. It has a number on it, and nobody asked you about the number.",
        "mast" => "A steel mast with a lamp as wide as a cart wheel. The handle has been taken off.",
        "tomb" => "A Quill, and his wife, and a stone dog. The dog has been patted until it shines.",
        "epitaph" => "Names and dates. Somebody has dusted them every Sunday.",
        "harker" => "Somebody made of stone, with a hand behind one ear. Moss has grown in the ear, and it seems to help.",
        "waitseat" => "A long stone seat. It's worn into hollows, where people sat and waited for their turn.",
        "niches" => "Rows and rows of small bowls, each with its lid on. Somebody's. It wouldn't be right.",
        "squarehole" => {
            "A hole. It's three feet by two, and it has very good corners. There's a rope round it, and a biscuit in the bottom."
        }
        "holesign" => "'MIND THE HOLE.' You look down. You can't help it.",
        "stonehut" => {
            "No mortar, and not a drop gets in. There are heights scratched by the door, and the last one is thirty years old."
        }
        "winepress" => "You lean on the bar, and it turns as if somebody had only just let go of it.",
        "treadtub" => "It's big enough for four people who know each other well.",
        "lastrack" => "Sand, cobwebs, and bottles lying on their sides. Every one of them has a luggage label round its neck.",
        "steeple" => "The top of the chapel, with a wagtail's nest in it. There's a notch cut in the stone, just at the water.",
        "mudhouse" => "The door's swollen shut. Through the window there's a table, and a chair pushed back from it.",
        "raisehouse" | "raisechapel" => {
            "Ladders, lime, and a great deal of whistling. Somebody passes you a bucket, and then takes it back."
        }
        "reedchapel" => "The green line is still there, a yard above your head. They've whitewashed all round it.",
        "mudchapel" => "The whole of the chapel. There's a green line round it, a yard above your head.",
        "mudcart" => "A cart, up to its axles. There's a hen's nest in it, and the nest has a mussel in it.",
        "sunkroof" => "A roof, and a chimney, and under them a whole house. Something down there opens and shuts.",
        "punt" => "A flat boat, tarred black, with a pole as long as a house. 'BESS' is painted on the end of it.",
        "eeltrap" => "A basket with a way in and no way out. Something inside it turns over.",
        "peatcut" => "Peat, cut in steps, as neat as a cake. You could dig some with a hoe.",
        "peatstack" => "Blocks of peat, stacked with gaps in between so that the wind can get at them.",
        "reedstack" => "Reeds, tied in sheaves. They whisper when you lean on them.",
        "cairn" => "A heap of flat stones. Everybody who comes this way puts one more on top.",
        "chartpapers" => "Charts of this coast. The Head is marked with a small, careful star.",
        "postbox" => "Next collection: when Finn remembers.",
        "pump" => "Three creaks, then water. It's always three.",
        "bicycle" => "The basket smells of peppermint. Not yours, sadly.",
        "cafe" => "Someone's left a cup of tea and a crossword. Four across is wrong.",
        "topiary" => "Clipped with a spirit level, by the look of it.",
        "herbbed" => "Neat rows, and a label in a doctor's handwriting. Nobody can read it.",
        "nestbox" => "Warm straw, and a hen who would like some privacy.",
        "well" => "Cold and clear. Something glints at the bottom.",
        "wreck" => "The 'Patient Annie', out of Wickmere. She has been waiting for the tide since before the pier.",
        _ => return None,
    })
}
