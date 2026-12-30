//! A character told to `drop` their weapon throws it down (efgamex86.dll `0x200a7440`, `0x200683b0`,
//! read without running it): 150 units a second the way they face and 200 up, give or take 50. It
//! is then an item like the map's own, and taking it sets off what the character's `opentarget`
//! names. Marked assumed: it stops where it lands, without a bounce.
use super::{named, Scene};
use crate::arena::script::acting::show_prop;
use crate::arena::script::world::Ent;
use crate::collision::World as Solid;
use crate::games::ef1::items::{Item, Kind};
use crate::games::ef1::weapons;
use macroquad::prelude::{vec3, Vec3};

const AHEAD: f32 = 150.;
const UP: f32 = 200.;
const UP_BY_CHANCE: f32 = 50.;
const GRAVITY: f32 = 800.;
/// The least upright ground an item stays on.
const FLOOR: f32 = 0.7;

/// A moment of an item's fall: where it is then, and how it goes on unless it lies still.
fn fall(solid: &Solid, at: Vec3, speed: Vec3, item: &Item, dt: f32) -> (Vec3, Option<Vec3>) {
    let speed = speed - Vec3::Z * GRAVITY * dt;
    let (middle, half) = ((item.min + item.max) * 0.5, (item.max - item.min) * 0.5);
    let trace = solid.sweep(at + middle, at + middle + speed * dt, half);
    let to = at + speed * dt * trace.fraction;
    if trace.start_solid || trace.fraction < 1. && trace.normal.z >= FLOOR {
        return (to, None);
    }
    // A wall takes the speed toward it.
    let on = if trace.fraction < 1. { speed - trace.normal * speed.dot(trace.normal) } else { speed };
    (to, Some(on))
}

impl Scene<'_> {
    /// Throw down what a character holds, if it is something that can lie there.
    pub(super) fn drop_weapon(&mut self, me: usize) {
        let Some(tables) = weapons::tables(self.world) else { return };
        let e = &self.world.ents[me];
        let Some(holds) = e.figure.as_ref().map(|f| f.state.holds.as_str()) else { return };
        let Some(item) = tables.items.iter().find(|i| matches!(&i.kind, Kind::Weapon(name) if name == holds)) else { return };
        let ahead = (e.rotation * Vec3::X).with_z(0.).normalize_or_zero();
        let up = UP + macroquad::rand::gen_range(-UP_BY_CHANCE, UP_BY_CHANCE);
        let mut new = Ent::default();
        new.class.clone_from(&item.class);
        (new.origin, new.start_origin) = (e.origin, e.origin);
        new.put_key("model", &item.model);
        if let Some(target) = named(self.world, me, "opentarget") {
            new.put_key("target", &target.to_ascii_lowercase());
        }
        let id = self.world.add_named(new);
        self.level.kept.dropped.insert(id, Some(ahead * AHEAD + vec3(0., 0., up)));
        self.show_dropped(id);
    }

    /// It is drawn, after a saved game is read as well.
    fn show_dropped(&mut self, id: usize) {
        self.world.ents[id].loose = true;
        show_prop(self.world, id);
    }

    /// What has been thrown down falls until it lies on something.
    pub(super) fn drop_on(&mut self, dt: f32) {
        let world = &*self.world;
        self.level.kept.dropped.retain(|&id, _| world.ents.get(id).is_some_and(|e| !e.removed));
        let Some(tables) = weapons::tables(self.world).filter(|_| !self.level.kept.dropped.is_empty()) else { return };
        for (id, speed) in self.level.kept.dropped.clone() {
            self.show_dropped(id);
            let class = &self.world.ents[id].class;
            let (Some(speed), Some(solid), Some(item)) = (speed, self.solid, tables.items.iter().find(|i| i.class == *class)) else { continue };
            let (at, on) = fall(solid, self.world.ents[id].origin, speed, item, dt);
            self.world.ents[id].origin = at;
            self.level.kept.dropped.insert(id, on);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::super::super::items::read_items;
    use super::super::tests::{Play, RUNNER, START};
    use super::*;
    use crate::arena::script::arms::Moment;
    use crate::arena::script::savestate;
    use crate::bsp::Bsp;
    use crate::games::ef1::ibi::made::{affect, end, say};
    use crate::games::ef1::ARMS;

    const WEAPONS: &str = "{\nweapontype WP_NONE\n}\n{\nweapontype WP_STASIS\nammotype 2\nenergypershot 6\n}\n{\nAMMO AMMO_ALIEN\nAMMOMAX 300\n}\n";
    const ITEMS: &str = "{\nclassname weapon_Stasis\nworldmodel models/s.md3\ncount 50\ntag WP_STASIS\n}\n";
    const LISTS: &[(&str, &str)] = &[("ext_data/npcs.cfg", "MadeUp\n{\n height 60\n playerteam TEAM_A\n}\n")];

    fn arm(play: &mut Play) {
        let (weapons, ammo_max) = weapons::read_weapons(WEAPONS);
        weapons::equip(&mut play.world, weapons::Tables { weapons, ammo_max, items: read_items(ITEMS) });
    }

    /// TC-7 (R-EF-009.C14): what a character is told to drop lies there to be taken, after a load too,
    /// and taking it sets off the character's `opentarget`, once.
    #[test]
    fn a_dropped_weapon_is_taken_and_sets_off_what_follows() {
        let ann = &[("classname", "NPC_Kind"), ("npc_type", "madeup"), ("npc_targetname", "ann"), ("spawnflags", "32"), ("opentarget", "Taken"), ("origin", "-200 0 24")][..];
        let taken = &[("classname", "target_scriptrunner"), ("targetname", "taken"), ("usescript", "b")][..];
        let entities = [START, RUNNER, ann, taken];
        let scripts = [("a", vec![affect("ann", 56.), say(26, &["SET_WEAPON", "WP_STASIS"]), say(26, &["SET_WEAPON", "drop"]), end()]), ("b", vec![say(29, &["have it"])])];
        let mut play = Play::with("drops", &entities, &scripts, LISTS);
        arm(&mut play);
        play.go(0.5);
        let items = |play: &Play| play.world.ents.iter().filter(|e| e.class == "weapon_stasis" && !e.removed).count();
        let ann = play.world.ents.iter().position(|e| e.figure.is_some()).unwrap();
        assert!(play.world.ents[ann].figure.as_ref().unwrap().state.holds.is_empty(), "out of the hands");
        assert_eq!(items(&play), 1);
        let save = serde_json::to_value(savestate::capture(&play.world, None, "m", play.feet, 0., 0., Vec::new())).unwrap();
        let mut back = Play::with("drops-back", &entities, &scripts, LISTS);
        arm(&mut back);
        savestate::apply(&serde_json::from_value(save).unwrap(), &mut back.world, None, &mut back.assets);
        for play in [&mut play, &mut back] {
            play.go(0.1);
            let id = play.world.ents.iter().position(|e| e.class == "weapon_stasis").unwrap();
            assert!(play.world.ents[id].prop && play.world.new_props.contains(&id), "drawn");
            for (feet, left) in [(play.feet, 1), (vec3(-200., 0., 0.), 0)] {
                (ARMS.tick)(&mut play.world, &mut play.assets, &Moment { feet, using: false, dt: 0.05 });
                assert_eq!(items(play), left);
                assert_eq!(play.world.centerprint.is_some(), false);
            }
            play.go(0.2);
            assert_eq!(play.world.centerprint.as_ref().map(|p| p.0.as_str()), Some("have it"));
        }
    }

    /// TC-7 (R-EF-009.C14): it goes the way it is thrown, comes down and lies on the floor.
    #[test]
    fn a_dropped_weapon_comes_to_lie_on_the_floor() {
        let solid = Solid::from_bsp(&Bsp::two_boxes()).unwrap();
        let item = &read_items(ITEMS)[0];
        let (mut at, mut speed, mut most) = (vec3(200., 200., 40.), Some(vec3(30., 0., 200.)), 0f32);
        for _ in 0..60 {
            let Some(now) = speed else { break };
            (at, speed) = fall(&solid, at, now, item, 0.05);
            most = most.max(at.z);
        }
        assert!(speed.is_none() && most > 50., "{at} {speed:?} {most}");
        assert!((at.z - 2.).abs() < 0.5 && at.x > 205., "{at}");
    }
}
