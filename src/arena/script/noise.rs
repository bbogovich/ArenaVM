//! Noises characters hear: shots, cries of pain and explosions (gamex86.dll `0x10218118`). One
//! reaches everyone within its radius whose part of the map is joined to where it was made: closed
//! doors between two areas keep it out.
use super::world::World;
use crate::bsp::{Bsp, Plane};
use crate::visibility::Visibility;
use macroquad::prelude::*;
use std::collections::BTreeSet;

/// How far shots, pain, deaths and explosions carry.
pub const RADIUS: f32 = 1500.;
/// A weapon's shots make a noise at most this often, in seconds.
const SHOT_EVERY: f32 = 0.4;
/// How long a character that isn't thinking keeps a noise to think about (assumed).
pub const FRESH: f32 = 1.;

/// A noise made since the characters last listened.
#[derive(Clone, Copy, Debug)]
pub struct Noise {
    pub at: Vec3,
    /// Who gives itself away by it. An explosion or a shot's impact is made by the projectile,
    /// which is no one's enemy.
    pub maker: Option<usize>,
}

/// The map's areas, which only doors join.
#[derive(Default)]
pub struct Areas {
    planes: Vec<Plane>,
    nodes: Vec<(usize, [i32; 2])>,
    leaves: Vec<i32>,
    visibility: Visibility,
    /// For each door, the areas it stands between, and whether it is open at all.
    doors: Vec<(BTreeSet<i32>, bool)>,
    /// The same for what else shuts a way, by entity.
    ways: std::collections::BTreeMap<usize, (BTreeSet<i32>, bool)>,
}

impl Areas {
    pub fn new(map: &Bsp, doors: impl Iterator<Item = (Vec3, Vec3)>) -> Self {
        let (nodes, leaves) = map.visibility.areas();
        let mut areas = Self { planes: map.planes.clone(), nodes, leaves, visibility: map.visibility.clone(), ..Self::default() };
        areas.doors = doors.map(|(min, max)| (areas.touched(min - Vec3::ONE, max + Vec3::ONE), false)).collect();
        areas
    }
    pub fn set_open(&mut self, door: usize, open: bool) {
        if let Some(door) = self.doors.get_mut(door) {
            door.1 = open;
        }
    }
    /// An entity that fills a way opens or shuts it; `place` gives its box, and is asked once.
    pub fn set_way(&mut self, id: usize, open: bool, place: impl FnOnce() -> (Vec3, Vec3)) {
        if !self.ways.contains_key(&id) {
            let (min, max) = place();
            let sides = self.touched(min - Vec3::ONE, max + Vec3::ONE);
            self.ways.insert(id, (sides, open));
        }
        if let Some(way) = self.ways.get_mut(&id) {
            way.1 = open;
        }
    }
    /// The area a point is in; none in solid ground or off the map.
    fn at(&self, point: Vec3) -> Option<i32> {
        let mut index = 0;
        for _ in 0..=self.nodes.len() {
            if index < 0 {
                return self.leaves.get((-1 - index) as usize).copied().filter(|a| *a >= 0);
            }
            let (plane, children) = self.nodes.get(index as usize)?;
            let plane = self.planes.get(*plane)?;
            index = children[usize::from(point.dot(plane.normal) < plane.distance)];
        }
        None
    }
    /// The areas a box reaches into.
    fn touched(&self, min: Vec3, max: Vec3) -> BTreeSet<i32> {
        let (middle, half) = ((min + max) * 0.5, (max - min) * 0.5);
        let mut found = BTreeSet::new();
        let mut open = vec![0];
        let mut looked = 0;
        while let Some(index) = open.pop() {
            looked += 1;
            if looked > 2 * self.nodes.len() + 1 {
                break;
            }
            if index < 0 {
                found.extend(self.leaves.get((-1 - index) as usize).copied().filter(|a| *a >= 0));
                continue;
            }
            let Some((plane, children)) = self.nodes.get(index as usize) else { continue };
            let Some(plane) = self.planes.get(*plane) else { continue };
            let off = middle.dot(plane.normal) - plane.distance;
            let reach = half.dot(plane.normal.abs());
            if off >= -reach {
                open.push(children[0]);
            }
            if off <= reach {
                open.push(children[1]);
            }
        }
        found
    }
    /// Could one at the first point see anything of what is at the other? Yes too where the map
    /// doesn't say.
    pub fn may_see(&self, a: Vec3, b: Vec3) -> bool {
        self.visibility.between(a, b, &self.planes) && self.joined(a, b)
    }
    /// Two rooms either side of x = 0, neither seen from the other.
    #[cfg(test)]
    pub(super) fn two_rooms() -> Self {
        Self { planes: vec![Plane { normal: Vec3::X, distance: 0. }], visibility: crate::visibility::tests::two_rooms(), ..Self::default() }
    }
    /// Can a noise get from one point to the other? Yes too where the map doesn't say.
    pub fn joined(&self, a: Vec3, b: Vec3) -> bool {
        let (Some(a), Some(b)) = (self.at(a), self.at(b)) else { return true };
        let mut reached = BTreeSet::from([a]);
        loop {
            if reached.contains(&b) {
                return true;
            }
            let before = reached.len();
            for (sides, _) in self.doors.iter().chain(self.ways.values()).filter(|(_, open)| *open) {
                if !sides.is_disjoint(&reached) {
                    reached.extend(sides);
                }
            }
            if reached.len() == before {
                return false;
            }
        }
    }
}

impl World {
    /// Someone cries out, or something goes off.
    pub fn make_noise(&mut self, at: Vec3, maker: Option<usize>) {
        self.noises.push(Noise { at, maker });
    }
    /// A shot, heard at most every [`SHOT_EVERY`] seconds from each who fires.
    pub fn shot_noise(&mut self, who: usize) {
        let next = self.next_shot_noise.entry(who).or_insert(0.);
        // (Loading a save can put the clock back.)
        if self.time < *next && *next - self.time <= SHOT_EVERY {
            return;
        }
        *next = self.time + SHOT_EVERY;
        let at = self.ents[who].origin;
        self.make_noise(at, Some(who));
    }
    /// Everyone in reach hears what was made since last time (`heardsound`, `0x101190cc`): they
    /// remember the first noise until they have looked into it, and think about who made it.
    pub fn hear_noises(&mut self) {
        /// About a character's ears, so that feet on a floor's plane aren't taken for the ground.
        const EARS: Vec3 = vec3(0., 0., 48.);
        for noise in std::mem::take(&mut self.noises) {
            super::fighters::hear(self, &noise);
            let betrayed = |id: usize| self.ents[id].actor.as_ref().is_some_and(|a| a.flag("notarget"));
            if noise.maker.is_some_and(betrayed) {
                continue;
            }
            let (mut heard, mut shut_out) = (0, 0);
            for id in 0..self.ents.len() {
                let e = &self.ents[id];
                let listens = Some(id) != noise.maker && !e.removed && !e.hidden && e.actor.as_ref().is_some_and(|a| a.health > 0. && a.brain.is_some());
                if !listens || e.origin.distance(noise.at) > RADIUS {
                    continue;
                }
                if !self.areas.joined(noise.at + EARS, e.origin + EARS) {
                    shut_out += 1;
                    continue;
                }
                heard += 1;
                let now = self.time;
                let Some(actor) = self.ents[id].actor.as_mut() else { continue };
                let first = actor.flags.insert("noiseheard".to_owned());
                let Some(brain) = actor.brain.as_mut() else { continue };
                if first || brain.noise_at.is_none() {
                    brain.noise_at = Some(noise.at);
                }
                if let Some(maker) = noise.maker {
                    brain.heard = Some((maker, now));
                }
            }
            // ARENAVM_TRACE_NOISE: print each noise and how many heard it or were shut out.
            if std::env::var_os("ARENAVM_TRACE_NOISE").is_some() {
                let maker = noise.maker.map_or("-".to_owned(), |id| format!("#{id} {}", self.ents[id].name));
                println!("noise {:7.2} at {:.0} by {maker}: heard by {heard}, shut out {shut_out}", self.time, noise.at);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Two rooms, either side of x = 0, with a door between them.
    fn rooms() -> Areas {
        let mut areas = Areas {
            planes: vec![Plane { normal: Vec3::X, distance: 0. }],
            nodes: vec![(0, [-1, -2])],
            leaves: vec![4, 7],
            ..Areas::default()
        };
        let sides = areas.touched(vec3(-5., -30., 0.), vec3(5., 30., 90.));
        assert_eq!(sides, BTreeSet::from([4, 7]));
        areas.doors.push((sides, false));
        areas
    }

    #[test]
    fn a_noise_passes_only_an_open_door() {
        let mut areas = rooms();
        let (here, there) = (vec3(100., 0., 0.), vec3(-100., 0., 0.));
        assert!(areas.joined(here, vec3(400., 0., 0.)));
        assert!(!areas.joined(here, there));
        areas.set_open(0, true);
        assert!(areas.joined(here, there) && areas.joined(there, here));
        assert!(Areas::default().joined(here, there), "a map that doesn't say keeps nothing out");
    }

    #[test]
    fn shots_are_heard_at_most_so_often() {
        let mut world = World::default();
        world.ents.push(Default::default());
        world.shot_noise(0);
        world.shot_noise(0);
        assert_eq!(world.noises.len(), 1);
        world.time = SHOT_EVERY;
        world.shot_noise(0);
        assert_eq!(world.noises.len(), 2);
    }
}
