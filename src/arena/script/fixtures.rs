//! Models a map places that are more than scenery (`Rules::fixtures`): each has a box that stops the
//! player and shots, may break or change when it is used, and then shows another version of itself,
//! where the data has one. Which entities these are and what each does is the game's to say.

use super::quake::Harm;
use super::world::{Ent, World, PLACED_BASE};
use crate::collision::Collider;
use macroquad::prelude::Vec3;
use serde::{Deserialize, Serialize};

/// What using one does.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub enum Use {
    /// What it does to anything else: its targets go off.
    #[default]
    Fires,
    Breaks,
    /// It changes to its used version, and back.
    Swaps,
    /// What `Fires` is, the first time only; it shows its used version from then on.
    Once,
    /// A turret goes on, or off.
    Switches,
    Nothing,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Fixture {
    /// Its box round where it stands. It doesn't turn with the model.
    pub min: Vec3,
    pub max: Vec3,
    /// It stops the player. Without this only shots meet it, and only while it can be harmed.
    pub solid: bool,
    /// What it can take; none for one that harm does nothing to.
    pub health: Option<f32>,
    pub used: Use,
    /// The player can use it by hand.
    pub by_hand: bool,
    /// Broken, it still stops the player.
    pub stays_solid: bool,
    /// Broken, it is gone rather than showing its broken version.
    pub goes: bool,
    /// It comes to show its used version when the game says it is used up.
    pub empties: bool,
    /// The harm it does round it as it breaks, and how far.
    pub blast: Option<(f32, f32)>,
    /// What is heard as it breaks.
    pub sound: Option<&'static str>,
    /// What is heard as it is used, where using it is done once.
    pub answers: Option<&'static str>,
    /// What flies off it and shows where it was as it breaks.
    pub wreck: Option<std::rc::Rc<super::fx::wreck::Wreck>>,
    /// What breaking it sets off, where that isn't its target.
    pub sets_off: Option<String>,
    /// Broken, it can be mended, and this is what that sets off.
    pub mended: Option<String>,
    /// It has no model, and is seen as lights.
    pub lights: Option<super::shot_look::Lights>,
    /// It is a gun that aims and fires (`super::turrets`).
    pub turret: Option<Box<super::turrets::Turret>>,
}
impl Fixture {
    /// It can come to look other than it began.
    pub fn changes(&self) -> bool {
        self.health.is_some() || self.empties || matches!(self.used, Use::Breaks | Use::Swaps)
    }
}

/// How one looks now.
#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
pub enum Version {
    #[default]
    Whole,
    Used,
    Broken,
}
impl Version {
    /// The renderer's id for this version of what a map entity draws. Entities number far fewer than
    /// lie between two of these.
    pub fn drawn_as(self, map_index: usize) -> usize {
        PLACED_BASE * (1 + self as usize) + map_index
    }
}

impl Ent {
    /// The box of a fixture where it stands now, while harm does something to it.
    pub(super) fn fixture_hull(&self) -> Option<(Vec3, Vec3)> {
        let fixture = self.fixture.as_ref().filter(|_| self.durability.is_some_and(|left| left > 0.))?;
        Some((self.origin + fixture.min, self.origin + fixture.max))
    }
    /// Make it the fixture the game says it is.
    pub(crate) fn fit(&mut self, fixture: Fixture) {
        self.turret = fixture.turret.as_ref().map(|t| super::turrets::Aim { on: !t.off, ..Default::default() });
        self.collider = Some(Collider::box_bounds(self.origin + fixture.min, self.origin + fixture.max));
        self.solid = fixture.solid;
        self.durability = fixture.health;
        // Its versions are drawn by which of them shows.
        self.loose |= fixture.changes();
        self.fixture = Some(Box::new(fixture));
    }
}

impl World {
    /// Harm to a fixture. False for anything else.
    pub(super) fn hurt_fixture(&mut self, id: usize, amount: f32, by: Option<usize>) -> bool {
        let e = &mut self.ents[id];
        if e.fixture.is_none() {
            return false;
        }
        let Some(left) = e.durability.as_mut().filter(|left| **left > 0.) else { return true };
        *left -= amount;
        if *left <= 0. {
            self.break_fixture(id, by);
        } else if amount > 0. {
            self.tell_harmed(id, by, false);
        }
        true
    }
    /// Someone or something uses it. False where using it is what it is to anything else.
    pub(super) fn use_fixture(&mut self, id: usize) -> bool {
        let e = &mut self.ents[id];
        let Some(used) = e.fixture.as_ref().map(|f| f.used) else { return false };
        // A broken one no longer answers.
        match used {
            _ if e.version == Version::Broken => {}
            Use::Fires => return false,
            Use::Once if e.version == Version::Used => {}
            Use::Once => {
                e.version = Version::Used;
                let at = e.origin;
                if let Some(sound) = e.fixture.as_ref().and_then(|f| f.answers) {
                    self.say_sound(sound.to_owned(), at, false);
                }
                return false;
            }
            Use::Nothing => {}
            Use::Switches => self.switch_turret(id),
            Use::Swaps => e.version = if e.version == Version::Used { Version::Whole } else { Version::Used },
            Use::Breaks => {
                let by = e.activator;
                self.break_fixture(id, by);
            }
        }
        true
    }
    fn break_fixture(&mut self, id: usize, by: Option<usize>) {
        let e = &mut self.ents[id];
        let Some(fixture) = e.fixture.clone().filter(|_| e.version != Version::Broken) else { return };
        // Said first, as what it sets off may come back to it.
        e.version = Version::Broken;
        e.durability = e.durability.map(|_| 0.);
        e.solid &= fixture.stays_solid;
        e.removed = fixture.goes;
        let (at, target) = (e.origin, fixture.sets_off.clone().unwrap_or_else(|| e.target.clone()));
        self.collision_dirty = true;
        self.fire_named(&target, by);
        if let Some((damage, radius)) = fixture.blast {
            // The thing's own doing, so whoever broke it isn't spared any of it.
            self.harms.push(Harm { at, by: None, damage, radius, means: "explosion".into(), flat: false });
        }
        if let Some(sound) = fixture.sound {
            self.say_sound(sound.to_owned(), at, false);
        }
        if let Some(wreck) = fixture.wreck {
            self.wreck(at, wreck);
        }
        if !fixture.goes {
            self.tell_harmed(id, by, true);
        }
    }
    /// It is broken, and could be made whole.
    pub fn can_be_mended(&self, id: usize) -> bool {
        self.ents.get(id).is_some_and(|e| !e.removed && e.version == Version::Broken && e.fixture.as_ref().is_some_and(|f| f.mended.is_some()))
    }
    /// A broken one is as it was, and can be broken again.
    pub fn mend_fixture(&mut self, id: usize, by: Option<usize>) {
        if !self.can_be_mended(id) {
            return;
        }
        let e = &mut self.ents[id];
        let Some(fixture) = e.fixture.clone() else { return };
        e.version = Version::Whole;
        e.durability = fixture.health;
        e.solid = fixture.solid;
        self.collision_dirty = true;
        self.fire_named(fixture.mended.as_deref().unwrap_or_default(), by);
    }
    /// The level's own scripts answer for what else follows.
    fn tell_harmed(&mut self, id: usize, by: Option<usize>, broke: bool) {
        self.ents[id].activator = by;
        if self.rules.level_scripts.is_some() {
            self.stage.harmed.push((id, broke));
        }
    }
    /// The nearest fixture the player can use by hand within reach along a look.
    pub fn fixture_at_hand(&self, eye: Vec3, ahead: Vec3, reach: f32) -> Option<usize> {
        let near = self.ents.iter().enumerate().filter(|(_, e)| !e.removed && !e.hidden && e.version != Version::Broken).filter_map(|(id, e)| {
            let f = e.fixture.as_ref().filter(|f| f.by_hand && !(f.used == Use::Once && e.version == Version::Used))?;
            super::arsenal::ray_box(eye, ahead, e.origin + f.min, e.origin + f.max).filter(|t| *t <= reach).map(|t| (t, id))
        });
        near.min_by(|a, b| a.0.total_cmp(&b.0)).map(|(_, id)| id)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::arena::script::arsenal::trace;
    use crate::{bsp::Bsp, collision::World as Solid, games::Rules};
    use macroquad::prelude::vec3;
    use std::collections::BTreeMap;

    /// A made-up game's: the class says what it is.
    fn made_up(keys: &BTreeMap<String, String>) -> Option<Fixture> {
        let base = Fixture { min: Vec3::splat(-16.), max: Vec3::splat(16.), solid: true, ..Default::default() };
        Some(match keys.get("classname")?.as_str() {
            "rock" => base,
            "vase" => Fixture { health: Some(30.), used: Use::Breaks, sound: Some("crash.wav"), ..base },
            "web" => Fixture { health: Some(30.), solid: false, ..base },
            "post" => Fixture { health: Some(30.), stays_solid: true, ..base },
            "bomb" => Fixture { health: Some(30.), goes: true, blast: Some((100., 200.)), ..base },
            "switch" => Fixture { used: Use::Once, by_hand: true, answers: Some("click.wav"), ..base },
            "lure" => Fixture { health: Some(30.), goes: true, sets_off: Some("lamp".into()), ..base },
            "lamp" => Fixture { used: Use::Swaps, by_hand: true, ..base },
            "jar" => Fixture { health: Some(30.), sound: Some("crash.wav"), wreck: Some(std::rc::Rc::new(crate::arena::script::fx::wreck::Wreck { sound: Some("shards.wav"), ..Default::default() })), ..base },
            _ => return None,
        })
    }
    static RULES: Rules = Rules { fixtures: Some(made_up), ..Rules::NONE };

    fn world(things: &[(&str, &str, &str)]) -> World {
        let entity = |(class, name, origin): &(&str, &str, &str)| [("classname", *class), ("targetname", *name), ("origin", *origin), ("target", "next")].map(|(k, v)| (k.to_owned(), v.to_owned())).into();
        World::new_by(&Bsp { entities: things.iter().map(entity).collect(), ..Bsp::two_boxes() }, &RULES)
    }
    fn id(world: &World, name: &str) -> usize {
        world.all_named(name)[0]
    }
    /// The level's solids with what stands in it, as the player and shots meet them.
    fn solid(world: &World) -> Solid {
        let mut solid = Solid::from_bsp(&Bsp::two_boxes()).unwrap();
        solid.set_dynamic(world.colliders());
        solid
    }
    const AT: &str = "200 200 100";
    /// Past the thing from one side: how far a body and a shot get.
    fn reach(world: &World) -> (f32, f32) {
        let (from, to) = (vec3(100., 200., 100.), vec3(300., 200., 100.));
        let solid = solid(world);
        (solid.sweep(from, to, Vec3::splat(4.)).fraction, solid.shot_sweep(from, to, Vec3::ZERO).fraction)
    }

    /// TC-4 (R-EF-003.C4): a placed model with a box stops the player and shots.
    #[test]
    fn its_box_stops_the_player_and_shots() {
        let (body, shot) = reach(&world(&[("rock", "it", AT)]));
        assert!((body - 0.4).abs() < 0.01 && (shot - 0.42).abs() < 0.01, "{body} {shot}");
        assert_eq!(reach(&world(&[("scenery", "it", AT)])), (1., 1.));
        // One that only shots meet.
        let web = world(&[("web", "it", AT)]);
        assert_eq!(reach(&web).0, 1.);
        let (far, who) = trace(&web, Some(&solid(&web)), vec3(100., 200., 100.), Vec3::X, 200., usize::MAX);
        assert_eq!((far, who), (84., Some(id(&web, "it"))));
    }

    /// TC-5 (R-EF-003.C5): a switch sets off its targets the first time it is used, and never again.
    #[test]
    fn a_switch_works_once() {
        let mut w = world(&[("switch", "it", AT), ("lamp", "next", "0 90 0")]);
        let [switch, lamp] = ["it", "next"].map(|n| id(&w, n));
        let hand = |w: &World| w.fixture_at_hand(vec3(150., 200., 100.), Vec3::X, 64.);
        assert_eq!(hand(&w), Some(switch));
        w.set_off_by(switch, w.player);
        assert_eq!((w.ents[lamp].version, hand(&w)), (Version::Used, None));
        w.set_off_by(switch, w.player);
        assert_eq!(w.ents[lamp].version, Version::Used, "the lamp would have changed back");
    }

    #[test]
    fn what_breaks_leaves_its_wreck_to_be_given_off_once() {
        let mut w = world(&[("jar", "it", AT)]);
        let jar = id(&w, "it");
        w.hurt_at(jar, 40., None, "bullet", None);
        w.hurt_at(jar, 40., None, "bullet", None);
        assert_eq!(w.wrecks.len(), 1);
        assert_eq!((w.wrecks[0].0, w.wrecks[0].1.sound), (vec3(200., 200., 100.), Some("shards.wav")));
        let heard = w.events.iter().filter(|e| matches!(e, crate::arena::script::world::Event::Sound(s, _) if s.ends_with("shards.wav"))).count();
        assert_eq!(heard, 1);
    }

    /// TC-5 (R-EF-003.C5): broken, it shows its broken version, once, and lets the player by.
    #[test]
    fn a_broken_one_shows_its_broken_version() {
        let mut w = world(&[("vase", "it", AT), ("post", "post", "0 0 0")]);
        let (vase, post) = (id(&w, "it"), id(&w, "post"));
        assert_eq!(w.render_id(vase), Some(Version::Whole.drawn_as(0)));
        w.hurt_at(vase, 20., None, "bullet", None);
        assert_eq!((w.ents[vase].version, reach(&w).0 < 1.), (Version::Whole, true));
        w.hurt_at(vase, 20., None, "bullet", None);
        assert_eq!(w.render_id(vase), Some(Version::Broken.drawn_as(0)));
        assert_eq!(reach(&w), (1., 1.));
        assert!(!w.ents[vase].removed && w.damage_bounds_of(&w.ents[vase]).is_none());
        w.hurt_at(post, 40., None, "bullet", None);
        assert!(w.ents[post].solid && w.ents[post].version == Version::Broken);
    }

    /// TC-5 (R-EF-003.C5): one with no broken version goes, with its blast.
    #[test]
    fn one_that_goes_takes_its_neighbours_with_it() {
        let mut w = world(&[("bomb", "it", AT), ("vase", "near", "260 200 100"), ("vase", "far", "900 200 100")]);
        let ids = ["it", "near", "far"].map(|n| id(&w, n));
        w.hurt_at(ids[0], 40., None, "bullet", None);
        assert_eq!((w.ents[ids[0]].removed, w.render_id(ids[0])), (true, None));
        w.do_harms(None);
        assert_eq!(ids.map(|i| w.ents[i].version), [Version::Broken, Version::Broken, Version::Whole]);
    }

    /// TC-5 (R-EF-003.C5): what breaking one sets off may be other than its target.
    #[test]
    fn breaking_one_may_set_off_something_else() {
        let mut w = world(&[("lure", "it", AT), ("lamp", "lamp", "0 0 0"), ("lamp", "next", "0 90 0")]);
        let ids = ["it", "lamp", "next"].map(|n| id(&w, n));
        w.hurt_at(ids[0], 40., None, "bullet", None);
        assert_eq!(ids[1..].iter().map(|&i| w.ents[i].version).collect::<Vec<_>>(), [Version::Used, Version::Whole]);
    }

    /// TC-6 (R-EF-003.C5): using one breaks it or changes it, as the game says, and not once broken.
    #[test]
    fn using_one_breaks_or_changes_it() {
        let mut w = world(&[("vase", "it", AT), ("lamp", "lamp", "0 0 0"), ("lamp", "next", "0 90 0")]);
        let [vase, lamp, next] = ["it", "lamp", "next"].map(|n| id(&w, n));
        w.fire(lamp);
        assert_eq!((w.ents[lamp].version, w.render_id(lamp)), (Version::Used, Some(Version::Used.drawn_as(1))));
        assert_eq!(w.ents[next].version, Version::Whole, "changing sets nothing off");
        w.fire(lamp);
        assert_eq!(w.ents[lamp].version, Version::Whole);
        // Breaking sets its target off, once.
        w.fire(vase);
        assert_eq!((w.ents[vase].version, w.ents[next].version), (Version::Broken, Version::Used));
        w.fire(vase);
        w.hurt_at(vase, 99., None, "bullet", None);
        assert_eq!(w.ents[next].version, Version::Used);
        // By hand, only what can be, and only within reach.
        assert_eq!(w.fixture_at_hand(vec3(-50., 0., 0.), Vec3::X, 64.), Some(lamp));
        assert_eq!(w.fixture_at_hand(vec3(-90., 0., 0.), Vec3::X, 64.), None);
    }

    /// TC-7 (R-EF-003.C6): a saved game keeps what is broken and what is changed.
    #[test]
    fn a_saved_game_keeps_what_is_broken() {
        let level = || world(&[("vase", "it", AT), ("lamp", "lamp", "0 0 0"), ("vase", "whole", "0 90 0")]);
        let mut w = level();
        let ids = ["it", "lamp", "whole"].map(|n| id(&w, n));
        w.hurt_at(ids[0], 40., None, "bullet", None);
        w.hurt_at(ids[2], 10., None, "bullet", None);
        w.fire(ids[1]);
        let save = super::super::savestate::capture(&w, None, "m", Vec3::ZERO, 0., 0., vec![]);
        let save = serde_json::from_str(&serde_json::to_string(&save).unwrap()).unwrap();
        let mut back = level();
        super::super::savestate::apply(&save, &mut back, None, &mut crate::assets::Assets::fixture());
        assert_eq!(ids.map(|i| back.ents[i].version), [Version::Broken, Version::Used, Version::Whole]);
        assert_eq!((back.ents[ids[0]].solid, back.ents[ids[2]].durability), (false, Some(20.)));
        back.hurt_at(ids[0], 40., None, "bullet", None);
        assert_eq!(back.ents[ids[1]].version, Version::Used);
        assert_eq!(reach(&back), (1., 1.));
    }
}
