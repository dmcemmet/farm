//! Using, eating and casting whatever is in hand.
use super::*;

/// What a dive brings up: from the sea, and from rivers and lakes.
pub const DIVES: [[&str; 5]; 2] =
    [["sea_shell", "coral", "sea_glass", "driftwood", "glass_float"], ["clay", "sea_glass", "old_coin", "stone", "moth_dust"]];

/// What eating something does for the next seven hours: (what for, how much).
pub fn tonic(id: &str) -> &'static [(&'static str, i32)] {
    match id {
        "pepper_poppers" => &[("speed", 1), ("farming", 1)],
        "miners_lunch" => &[("mining", 2), ("defence", 2)],
        "spicy_eel" => &[("luck", 1), ("speed", 1)],
        "smoked_eel" => &[("fishing", 2)],
        "myrtle_ice" => &[("defence", 2)],
        "jam_cloudberry" => &[("luck", 1), ("speed", 1)],
        "chowder" => &[("fishing", 2)],
        "tomato_stew" => &[("defence", 4)],
        "pumpkin_soup" => &[("luck", 2), ("defence", 2)],
        "mushroom_risotto" => &[("attack", 4)],
        "fruit_tart" => &[("speed", 1)],
        "starlit_supper" => &[("speed", 1), ("luck", 2), ("attack", 5), ("defence", 5)],
        "corn_chowder" => &[("farming", 2)],
        "honey" => &[("speed", 1)],
        "rosehip_syrup" => &[("defence", 3)],
        "fish_pie" => &[("fishing", 3)],
        "hazelnut_loaf" => &[("mining", 2), ("speed", 1)],
        "mulled_wine" => &[("defence", 3), ("luck", 1)],
        "sloe_cordial" => &[("attack", 3)],
        "dandelion_wine" => &[("luck", 2)],
        "wild_tart" => &[("farming", 2)],
        "lampbean_soup" => &[("light", 1), ("mining", 2)],
        "salt_melon_plate" => &[("fishing", 4)],
        "kingroot_roast" => &[("farming", 3), ("defence", 3)],
        "cinder_popcorn" => &[("attack", 4), ("speed", 1)],
        "firstberry_tart" => &[("luck", 3), ("speed", 1)],
        _ => &[],
    }
}

impl World {
    /// Takes up something you had put down, along with whatever was in it.
    pub(super) fn pick_up_object(&mut self, x: i32, y: i32) {
        let m = self.p.map;
        match self.obj(m, x, y).cloned() {
            Some(Obj::Chest(v)) if v.iter().all(|s| s.is_none()) => {
                self.remove(m, x, y);
                self.drop_at(x, y, Stack::new(it("chest"), 1));
            }
            Some(Obj::Chest(_)) => {
                self.toast("Empty the chest first.");
                return;
            }
            Some(Obj::Machine { id, input, out, .. }) => {
                self.remove(m, x, y);
                self.drop_at(x, y, Stack::new(id, 1));
                if let Some(s) = out.or(input) {
                    self.drop_at(x, y, s)
                }
            }
            Some(Obj::Deco(id)) => {
                self.remove(m, x, y);
                self.drop_at(x, y, Stack::new(id, 1));
            }
            _ => return,
        }
        self.sfx("pickup");
    }

    /// Something small goes into the ground from your hand.
    fn sown(&mut self, t: (i32, i32)) {
        (self.p.stoop, self.p.stoop_at) = (STOOP, (t, None));
        self.fx("sow", t.0, t.1)
    }

    /// Use a non-tool item on a tile.
    pub fn use_item(&mut self, t: (i32, i32), pressed: bool) {
        let Some(s) = self.p.held().cloned() else { return };
        let m = self.p.map;
        let (x, y) = t;
        let cat = s.id.def().cat;
        // giving presents
        if pressed && s.giftable() {
            if let Some(n) = self.npc_near(t) {
                self.gift(n);
                return;
            }
            if s.id.key() == "heart_treat" {
                if let Some(a) = self.animal_near(t) {
                    return self.treat_animal(a);
                }
            }
        }
        match cat {
            Cat::Seed | Cat::Artifact if crop_by_seed(s.id).is_some() => {
                if !m.tilled() {
                    return;
                }
                let ci = crop_by_seed(s.id).unwrap();
                let def = &DATA.crops[ci];
                let season = self.season();
                match self.soil.get(&t) {
                    Some(so) if so.crop.is_none() => {
                        if m == MapId::Farm && !def.seasons[season] {
                            if pressed {
                                self.toast(format!("{} won't grow in {}.", def.item.def().name, SEASONS[season]));
                                self.sfx("deny")
                            }
                            return;
                        }
                        self.p.take_held(1);
                        let bed = self.soil.get_mut(&t).unwrap();
                        // what had come up is pulled out to make room
                        let weedy = std::mem::take(&mut bed.wild) > 0;
                        bed.crop = Some(Crop { item: def.item, stage: 0, day: 0, regrowing: false, dead: false });
                        self.sfx("plant");
                        self.sown(t);
                        if weedy {
                            self.fx("leaf", x, y)
                        }
                        self.count("plant", 1);
                    }
                    None if pressed => {
                        self.toast("Till the soil with your hoe first.");
                    }
                    _ => {}
                }
            }
            Cat::Seed | Cat::Sapling => {
                if m != MapId::Farm && m != MapId::Forest {
                    return;
                }
                let g = static_map(m).at(x, y);
                if self.obj(m, x, y).is_some()
                    || self.soil.contains_key(&t) && m.tilled()
                    || self.tile_blocked(m, x, y, false)
                    || !matches!(g, G::Grass | G::Meadow)
                {
                    return self.sfx("deny");
                }
                let kind = if cat == Cat::Sapling {
                    let k = s.id.key().trim_end_matches("_sapling");
                    10 + FRUIT_TREES.iter().position(|f| f.0 == k).unwrap() as u8
                } else if s.id.key() == "acorn" {
                    [0, 2, 3, 4, 5, 7, 8, 9][self.rng.below(8)]
                } else {
                    [1, 1, 6][self.rng.below(3)]
                };
                self.p.take_held(1);
                self.put(m, x, y, Obj::Tree { kind, stage: 0, hp: 4, fruit: 0, age: 0 });
                self.sfx("plant");
            }
            Cat::Fertilizer => {
                if !m.tilled() {
                    return;
                }
                if let Some(so) = self.soil.get_mut(&t) {
                    if so.fert.is_none() {
                        so.fert = Some(s.id);
                        self.p.take_held(1);
                        self.sfx("plant");
                        self.sown(t)
                    }
                }
            }
            Cat::Machine | Cat::Decor if pressed => {
                let ok = matches!(
                    m,
                    MapId::Farm
                        | MapId::FarmHouse
                        | MapId::Coop
                        | MapId::Barn
                        | MapId::Cellar
                        | MapId::Greenhouse
                        | MapId::Storehouse
                        | MapId::Workshed
                );
                if s.id.key() == "cask" && m != MapId::Cellar {
                    self.toast("It has to stand somewhere cool. Put it in the cellar.");
                    return self.sfx("deny");
                }
                if !ok {
                    self.toast("You can only place that on your farm.");
                    return self.sfx("deny");
                }
                let sprk = s.id.key().starts_with("sprinkler");
                let on_soil = m.tilled() && self.soil.get(&t).is_some_and(|z| z.crop.is_some() || !sprk);
                let occupied = self.p.tile() == t || on_soil || self.obj(m, x, y).is_some() || self.tile_blocked(m, x, y, false);
                if occupied || self.map(m).warp_at(x, y).is_some() || self.map(m).at(x, y) == G::Water {
                    return self.sfx("deny");
                }
                if sprk {
                    self.soil.remove(&t);
                }
                self.p.take_held(1);
                let o = match s.id.key() {
                    "chest" => Obj::Chest(vec![None; 36]),
                    _ if cat == Cat::Decor => Obj::Deco(s.id),
                    _ => Obj::Machine { id: s.id, input: None, out: None, left: 0.0 },
                };
                self.put(m, x, y, o);
                self.sfx("place");
            }
            _ if pressed => {
                // machines accept items by direct use as well
                if let Some(Obj::Machine { .. }) = self.obj(m, x, y) {
                    self.interact(t);
                    return;
                }
                if crate::wear::wear(s.id.key()).is_some() {
                    self.put_on(self.p.sel);
                    return;
                }
                match s.id.key() {
                    "heart_crystal" => { self.p.take_held(1); self.p.max_health += 15.0; self.p.health += 15.0; self.sfx("levelup"); self.toast("Maximum health +15") }
                    "mana_drop" => { self.p.take_held(1); self.p.max_mana += 1.0; self.p.mana += 1.0; self.sfx("levelup"); self.toast("Maximum mana +1") }
                    "stamina_fruit" => { self.p.take_held(1); self.p.max_stamina += 15.0; self.p.stamina += 15.0; self.sfx("levelup"); self.toast("Maximum stamina +15") }
                    "heat_scroll" => { self.p.take_held(1); self.p.essence += 40; self.sfx("magic"); self.toast("+40 Essence") }
                    "odile_letter" => self.ev.push(Ev::Note(format!("Dear {},\n\nIf you're reading this I've gone to see what's on the other side of the hedge.\n\nThe farm is yours. So is the chair by the kitchen window, the bad tap and the good knife. There's something else I'm leaving you, and I'm sorry, because it isn't finished.\n\nThe light was never mine, dear. I only carried it. Ask the moth. Ask Hesper, on a clear day. And if you ever find my sister, tell her I kept her chair.\n\nAll my love, and mind the thistles,\nOdile", self.p.name))),
                    _ if s.energy() != 0 => self.eat(),
                    _ => {}
                }
            }
            _ => {}
        }
    }

    /// Starts eating what you are holding. `finish_eating` is where it does you good.
    pub fn eat(&mut self) {
        let Some(s) = self.p.held().cloned() else { return };
        if s.energy() == 0 || self.p.act.is_some() {
            return;
        }
        self.p.take_held(1);
        self.p.act = Some(Action { charge: s.q, ..Action::new(ActKind::Eat(s.id), 0.7) });
        self.sfx("eat");
        self.count("ate", 1);
    }

    /// Energy, health and whatever else the food does.
    pub(super) fn finish_eating(&mut self, id: ItemId) {
        let q = self.p.act.as_ref().map(|a| a.charge).unwrap_or(0);
        let mut e = Stack { id, n: 1, q, of: None }.energy() as f32;
        if self.p.perk("gourmand") && id.def().cat == Cat::Dish {
            e *= 1.2
        }
        self.p.stamina = (self.p.stamina + e).clamp(0.0, self.p.max_stamina);
        self.p.health = (self.p.health + e * 0.45).clamp(1.0, self.p.max_health);
        for (k, a) in tonic(id.key()) {
            self.p.buffs.retain(|x| x.kind != *k);
            self.p.buffs.push(Buff { kind: k.to_string(), amount: *a, left: 420.0 });
        }
        if matches!(id.key(), "berry_tea" | "starlight_jelly") {
            self.p.mana = (self.p.mana + if id.key() == "berry_tea" { 2.0 } else { 99.0 }).min(self.p.max_mana);
        }
        if id.key() == "starlight_jelly" {
            self.p.stamina = self.p.max_stamina;
            self.p.health = self.p.max_health;
        }
        self.sfx("gulp");
        self.toast(format!("{:+} stamina, {:+} health", e as i32, (e * 0.45) as i32));
    }

    /// Ducks under while swimming. Each patch of water has something to find once a day.
    pub(super) fn dive(&mut self) {
        let (tx, ty) = self.p.tile();
        let key = format!("dive_{}_{}_{}", self.p.map.key(), tx / 4, ty / 4);
        let used = self.stat(&key) == self.day + 1;
        self.fx("splash", tx, ty);
        self.sfx("splash");
        if used {
            return;
        }
        self.stats.insert(key, self.day + 1);
        self.tire(3.0, S_FISH);
        if self.rng.chance(0.45) {
            let id = it(self.rng.pick(&DIVES[!matches!(self.p.map, MapId::Beach | MapId::Cove) as usize]));
            self.give(Stack::new(id, 1));
            self.xp(S_ARCH, 5);
        }
    }

    /// Casts the `ix`th spell you know.
    pub fn cast(&mut self, ix: usize) {
        let Some(s) = self.p.spells.get(ix).cloned() else { return };
        let cost = spell_info(&s).1;
        if self.p.mana < cost {
            self.toast("Not enough mana. It returns while you sleep.");
            return self.sfx("deny");
        }
        let (px, py) = self.p.tile();
        match s.as_str() {
            "dewfall" => {
                if !self.p.map.tilled() {
                    return self.toast("There is nothing to water here.");
                }
                for y in py - 4..=py + 4 {
                    for x in px - 4..=px + 4 {
                        if let Some(z) = self.soil.get_mut(&(x, y)) {
                            let new = !std::mem::replace(&mut z.water, true);
                            self.fx(if new { "wet" } else { "water" }, x, y);
                        }
                    }
                }
            }
            "growth" => {
                if !self.p.map.tilled() {
                    return self.toast("There is nothing growing here.");
                }
                let mut n = 0;
                for y in py - 2..=py + 2 {
                    for x in px - 2..=px + 2 {
                        if let Some(Soil { crop: Some(c), .. }) = self.soil.get_mut(&(x, y)) {
                            if !c.dead && !c.ripe() {
                                crate::farm::grow(c);
                                n += 1;
                            }
                            self.fx("sparkle", x, y);
                        }
                    }
                }
                if n == 0 {
                    return self.toast("No crops nearby to quicken.");
                }
            }
            "sunbreath" => self.lamp_burst(),
            "mend" => {
                self.p.health = self.p.max_health;
                self.p.stamina = (self.p.stamina + 40.0).min(self.p.max_stamina);
            }
            _ => return,
        }
        self.p.mana -= cost;
        self.p.act = Some(Action { done: true, ..Action::new(ActKind::Spell, 0.6) });
        self.ev.push(Ev::Fx("magic", self.p.map, self.p.x, self.p.y - 10.0));
        self.sfx("magic");
        self.count("spells", 1);
    }
}

/// (name, mana cost, description)
pub fn spell_info(s: &str) -> (&'static str, f32, &'static str) {
    match s {
        "dewfall" => ("Dewfall", 2.0, "Waters every tilled tile around you."),
        "growth" => ("Quicken", 4.0, "Nearby crops grow by a day."),
        "sunbreath" => ("Lampfire", 3.0, "A burst of light that scorches monsters."),
        _ => ("Mend", 3.0, "Restores health and some stamina."),
    }
}
