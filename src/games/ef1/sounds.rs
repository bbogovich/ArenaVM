//! The game's sound sets (`sound/sound.txt`, read from the data) and what plays by them: the
//! ambience of where the player is (`generalSet`), a speaker heard within its radius (`localSet`)
//! and what a moving brush sounds like (`bmodelSet`: as it starts, while it moves, as it stops).
//!
//! That the three waves of a mover's set are in that order is assumed from their names, and so is
//! that a speaker's random waves wait their turn only while it is heard.
use crate::arena::script::world::{sound_path, World};
use crate::assets::Assets;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

/// How far a speaker's set is heard without a `radius` of its own (assumed: every one in the
/// data has one).
const RADIUS: f32 = 250.;

#[derive(Default, Debug, PartialEq)]
pub struct Set {
    pub looped: Option<String>,
    /// Waves played now and then; a mover's are its start, move and stop.
    pub waves: Vec<String>,
    /// The fewest and most seconds between the waves.
    pub between: (f32, f32),
    pub radius: f32,
}

/// The sets by name in lower case: the same name may be of more than one kind.
#[derive(Default)]
pub struct Sets {
    pub general: BTreeMap<String, Set>,
    pub local: BTreeMap<String, Set>,
    pub movers: BTreeMap<String, Set>,
}

fn path(name: &str) -> String {
    sound_path(&format!("sound/{name}.wav"))
}

impl Sets {
    pub fn parse(text: &str) -> Self {
        let mut sets = Self::default();
        let mut open: Option<(u8, String, Set)> = None;
        let close = |sets: &mut Self, open: Option<(u8, String, Set)>| {
            if let Some((kind, name, set)) = open {
                let of = [&mut sets.general, &mut sets.local, &mut sets.movers];
                if let Some(of) = of.into_iter().nth(kind.into()) {
                    of.insert(name, set);
                }
            }
        };
        for line in text.lines() {
            let line = line.split(';').next().unwrap_or("");
            let mut words = line.split_whitespace();
            let Some(word) = words.next().map(str::to_ascii_lowercase) else { continue };
            let rest: Vec<&str> = words.collect();
            let kind = ["generalset", "localset", "bmodelset"].iter().position(|k| *k == word);
            if let Some(kind) = kind {
                close(&mut sets, open.take());
                open = rest.first().map(|name| (kind as u8, name.to_ascii_lowercase(), Set { radius: RADIUS, ..Set::default() }));
                continue;
            }
            let Some((.., set)) = &mut open else { continue };
            let number = |at: usize| rest.get(at).and_then(|v| v.parse::<f32>().ok()).filter(|v| v.is_finite()).unwrap_or(0.);
            match word.as_str() {
                "loopedwave" => set.looped = rest.first().map(|w| path(w)),
                "subwaves" => {
                    if let Some((folder, waves)) = rest.split_first() {
                        set.waves = waves.iter().map(|w| path(&format!("{folder}/{w}"))).collect();
                    }
                }
                "timebetweenwaves" => set.between = (number(0), number(1)),
                "radius" if number(0) > 0. => set.radius = number(0),
                _ => {}
            }
        }
        close(&mut sets, open);
        sets
    }

    pub fn load(assets: &mut Assets) -> Self {
        assets.read("sound/sound.txt").map_or_else(|_| Self::default(), |bytes| Self::parse(&String::from_utf8_lossy(&bytes)))
    }
}

/// What a saved game keeps of the sets playing.
#[derive(Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Playing {
    /// The ambient set of where the player is: the map's, then the last trigger's.
    pub ambient: Option<String>,
    /// When each emitter next plays one of its waves; the player's number for the ambience.
    next: BTreeMap<usize, f32>,
}

impl Playing {
    /// Take up another ambience, if it isn't the one playing.
    pub fn enter(&mut self, world: &mut World, set: &str) {
        let set = set.to_ascii_lowercase();
        if self.ambient.as_ref() != Some(&set) {
            world.loops.remove(&world.player);
            self.next.remove(&world.player);
            self.ambient = Some(set);
        }
    }

    /// Each tick: the ambience round the player, and every speaker with a set.
    pub fn tick(&mut self, world: &mut World, sets: &Sets) {
        let player = world.player;
        if let Some(set) = self.ambient.as_ref().and_then(|name| sets.general.get(name)) {
            self.play(world, player, set, true);
        }
        let ears = world.ents[player].origin;
        let speakers: Vec<(usize, String)> = world
            .ents
            .iter()
            .enumerate()
            .filter(|(_, e)| !e.removed && e.class.eq_ignore_ascii_case("target_speaker"))
            .filter_map(|(id, e)| Some((id, e.key("soundset")?.to_ascii_lowercase())))
            .collect();
        for (id, name) in speakers {
            if let Some(set) = sets.local.get(&name) {
                let heard = world.ents[id].origin.distance(ears) <= set.radius;
                self.play(world, id, set, heard);
            }
        }
    }

    fn play(&mut self, world: &mut World, id: usize, set: &Set, heard: bool) {
        match set.looped.as_ref().filter(|_| heard) {
            Some(looped) if world.loops.get(&id) != Some(looped) => {
                world.loops.insert(id, looped.clone());
            }
            Some(_) => {}
            None => {
                world.loops.remove(&id);
            }
        }
        if !heard || set.waves.is_empty() || set.between.1 <= 0. {
            self.next.remove(&id);
            return;
        }
        let now = world.time;
        let due = self.next.get(&id).copied();
        if due.is_some_and(|due| now < due) {
            return;
        }
        if due.is_some() {
            let wave = &set.waves[macroquad::rand::gen_range(0, set.waves.len()) % set.waves.len()];
            let at = world.ents[id].origin;
            world.say_sound(wave.clone(), at, false);
        }
        let (least, most) = set.between;
        let wait = macroquad::rand::gen_range(least.max(0.), most.max(least.max(0.) + 0.01));
        self.next.insert(id, now + wait.max(0.5));
    }
}

#[cfg(test)]
pub(super) mod tests {
    use super::*;

    pub const TEXT: &str = "type ambientset\n;generalSet not\ngeneralSet hall\ntimeBetweenWaves 1 1\nsubWaves amb a b\nloopedWave amb/hum\nvolRange 1 2\nlocalSet Zap\nloopedWave amb/zap ; a note\nradius 100\nbmodelSet doors\nsubWaves movers/doors go move halt\n";

    /// TC-2 (R-EF-004.C3): the sets are read from the data's own list.
    #[test]
    fn the_sound_sets_are_read() {
        let sets = Sets::parse(TEXT);
        let hall = &sets.general["hall"];
        assert_eq!(hall.looped.as_deref(), Some("sound/amb/hum.wav"));
        assert_eq!((hall.waves.len(), hall.between), (2, (1., 1.)));
        assert_eq!(sets.local["zap"].radius, 100.);
        assert_eq!(sets.movers["doors"].waves, ["sound/movers/doors/go.wav", "sound/movers/doors/move.wav", "sound/movers/doors/halt.wav"]);
        assert!(!sets.general.contains_key("not"));
    }

    /// TC-2 (R-EF-004.C3): a speaker's set is heard within its radius, and the ambience wherever
    /// the player is.
    #[test]
    fn a_speakers_set_is_heard_within_its_radius() {
        let map = crate::bsp::Bsp {
            entities: vec![[("classname", "target_speaker"), ("soundSet", "zap"), ("origin", "500 0 0")].map(|(k, v)| (k.to_owned(), v.to_owned())).into()],
            ..crate::bsp::Bsp::two_boxes()
        };
        let mut world = World::new_by(&map, &crate::games::ef1::RULES);
        let speaker = world.ents.iter().position(|e| e.class == "target_speaker").unwrap();
        let player = world.player;
        let sets = Sets::parse(TEXT);
        let mut playing = Playing::default();
        playing.tick(&mut world, &sets);
        assert!(!world.loops.contains_key(&speaker), "out of its radius");
        world.ents[player].origin = macroquad::prelude::vec3(450., 0., 0.);
        playing.enter(&mut world, "HALL");
        playing.tick(&mut world, &sets);
        assert_eq!(world.loops[&speaker], "sound/amb/zap.wav");
        assert_eq!(world.loops[&player], "sound/amb/hum.wav");
        world.time += 5.;
        playing.tick(&mut world, &sets);
        assert_eq!(world.events.len(), 1, "one of the ambience's waves");
        world.ents[player].origin = macroquad::prelude::Vec3::ZERO;
        playing.tick(&mut world, &sets);
        assert!(!world.loops.contains_key(&speaker));
    }
}
