//! What the player's display tells of the things around: which one is looked at and gets a frame
//! and its description, and where the others lie for the radar. A thing is known by its `archetype`
//! in the gameplay database, whose `InteractiveType` names its kind: the colour, and where it
//! shows. The numbers are the game's own (`games::Rules::display`).
use super::world::World;
use crate::arena::gameplay::Object;
use crate::assets::Assets;
use crate::collision::World as Solid;
use macroquad::prelude::*;

/// A game's display, for one that has it.
#[derive(Debug)]
pub struct Display {
    /// How far a thing is looked for along the view.
    pub sight: f32,
    /// How near it must be to get a frame, and to show on the radar.
    pub range: f32,
    /// How near and for how many seconds a scan must stay on it to tell everything.
    pub study: (f32, f32),
    /// Seconds a frame takes to go, and a text to be written out.
    pub fade: f32,
    pub typing: f32,
    /// The shader of the frame.
    pub frame: &'static str,
    /// The kind of an objective that has none of its own.
    pub objective: &'static str,
    /// The radar's screen, the setting that says it is fully on (with what has a radar in hand),
    /// and the one for how it turns with the view.
    pub radar: &'static str,
    pub radar_on: &'static str,
    pub radar_view: &'static str,
    /// Its screens for what happens.
    pub notices: Option<&'static super::notices::Screens>,
    /// Its weapon selection bar.
    pub bar: Option<&'static super::weapon_bar::Bar>,
}

/// The thing looked at, and how it is shown.
#[derive(Clone, Debug, Default)]
pub struct Looked {
    pub id: Option<usize>,
    /// 1 while it is looked at, falling to 0 after.
    pub shown: f32,
    /// How long the scan has been on it, if it is scanned.
    scan: Option<f32>,
    /// How far its text is written out, 0 to 1.
    pub written: f32,
}

/// One thing on the radar.
#[derive(Clone, Debug, PartialEq)]
pub struct Blip {
    /// From the player, in parts of the radar's range.
    pub at: Vec3,
    pub colour: Vec3,
    pub objective: bool,
    /// It is the one looked at.
    pub chosen: bool,
    /// It shows without a radar in hand.
    pub plain: bool,
    /// The string-table key of its name.
    pub name: String,
}

/// The `archetype` a placed model's definition gives it (a wall terminal's). A character's holds
/// only while it lives, so it is asked of its body instead.
pub fn name_of(assets: &mut Assets, path: &str) -> Option<String> {
    named(&crate::arena::models::expand(assets, path).ok()?)
}

fn named(definition: &str) -> Option<String> {
    let found = crate::arena::actors::rig::sections(definition);
    let server = |key: &str| found.server.iter().rev().find(|(c, _)| c.eq_ignore_ascii_case(key)).and_then(|(_, a)| a.first()).map(|v| v.trim_matches('"').to_owned());
    if server("classname").is_some_and(|c| c.eq_ignore_ascii_case("actor")) {
        return None;
    }
    server("archetype")
}

/// A thing's entry in the gameplay database: a placed thing's own, or its character's.
fn entry(world: &World, id: usize) -> Option<&Object> {
    let e = world.ents.get(id).filter(|e| !e.removed && !e.hidden && id != world.player)?;
    if let Some(name) = e.key("archetype") {
        return world.gameplay.object(name);
    }
    let actor = e.actor.as_ref().filter(|a| a.rig.is_actor() && a.health > 0.)?;
    let name = actor.rig.server.iter().rev().find(|(c, _)| c == "archetype")?.1.first()?;
    world.gameplay.object(name)
}

fn kind<'a>(world: &'a World, entry: &Object) -> Option<&'a Object> {
    world.gameplay.object(entry.text("interactivetype")?)
}

fn colour(kind: &Object) -> Vec3 {
    let part = |name| kind.number(name).unwrap_or(0.);
    vec3(part("red"), part("green"), part("blue"))
}

fn says(kind: &Object, key: &str) -> bool {
    kind.number(key).is_some_and(|n| n != 0.)
}

/// The box round a thing: a character's is 32 units wide and 80 high (assumed).
fn bounds(world: &World, id: usize) -> Option<(Vec3, Vec3)> {
    let e = &world.ents[id];
    if e.actor.as_ref().is_some_and(|a| a.rig.is_actor()) {
        return Some((e.origin - vec3(16., 16., 0.), e.origin + vec3(16., 16., 80.)));
    }
    super::arsenal::scan_box(world, id)
}

/// The nearest thing with an entry along the view, before any wall.
fn sighted(world: &World, solid: Option<&Solid>, sight: f32) -> Option<usize> {
    let (from, direction) = (world.arsenal.eye, world.arsenal.forward);
    let mut near = (0..world.ents.len())
        .filter(|&id| entry(world, id).is_some())
        .filter_map(|id| {
            let (min, max) = bounds(world, id)?;
            Some((super::arsenal::ray_box(from, direction, min, max)?, id))
        })
        .filter(|(t, _)| *t <= sight)
        .collect::<Vec<_>>();
    near.sort_by(|a, b| a.0.total_cmp(&b.0));
    let &(t, id) = near.first()?;
    // Its own surface may lie a little inside its box.
    let wall = solid.map_or(1., |s| s.shot_sweep(from, from + direction * t.max(1.), Vec3::splat(0.5)).fraction);
    (wall >= 1. || t * (1. - wall) <= 1.).then_some(id)
}

/// Keep up with what the player looks at.
pub fn tick(world: &mut World, solid: Option<&Solid>, dt: f32) {
    let Some(rules) = world.rules.display else { return };
    let away = |world: &World, id: usize| world.ents[id].origin.distance(world.ents[world.player].origin);
    let sighted = sighted(world, solid, rules.sight).filter(|&id| away(world, id) <= rules.range);
    let scanning = world.arsenal.weapon().is_some_and(|w| w.scanner) && world.arsenal.firing == Some(0);
    let mut looked = std::mem::take(&mut world.looked);
    match sighted {
        Some(id) => {
            if looked.id != Some(id) {
                looked = Looked { id: Some(id), ..Looked::default() };
            }
            looked.shown = 1.;
            let before = looked.stage(rules);
            looked.scan = scanning.then(|| if away(world, id) <= rules.study.0 { looked.scan.unwrap_or(0.) + dt } else { 0. });
            if looked.stage(rules) != before {
                looked.written = 0.;
            }
        }
        None => {
            looked.scan = None;
            looked.shown -= dt / rules.fade;
            if looked.shown <= 0. {
                looked = Looked::default();
            }
        }
    }
    looked.written = (looked.written + dt / rules.typing).min(1.);
    world.looked = looked;
}

impl Looked {
    /// 0 for its name alone, 1 once scanned, 2 once scanned long enough.
    fn stage(&self, rules: &Display) -> usize {
        self.scan.map_or(0, |held| if held >= rules.study.1 { 2 } else { 1 })
    }
}

/// The frame round the thing looked at: its box in the world, its colour and the string-table keys
/// of what to write beside it. It gets one while a scanner is in hand; some kinds always do.
pub fn framed(world: &World) -> Option<((Vec3, Vec3), Vec3, Vec<String>)> {
    let rules = world.rules.display?;
    let id = world.looked.id?;
    let entry = entry(world, id)?;
    let kind = kind(world, entry)?;
    let scanner = world.arsenal.weapon().is_some_and(|w| w.scanner) && !world.arsenal.holstered;
    if !scanner && !says(kind, "alwaysshowreticle") {
        return None;
    }
    let keys: &[&str] = [&["description1"][..], &["description2"], &["description2", "description3"]][world.looked.stage(rules)];
    Some((bounds(world, id)?, colour(kind), keys.iter().filter_map(|k| entry.text(k)).map(str::to_owned).collect()))
}

/// What the radar shows: the kinds that do, within its range, and objectives however far.
pub fn blips(world: &World) -> Vec<Blip> {
    let Some(rules) = world.rules.display else { return Vec::new() };
    let here = world.ents[world.player].origin;
    (0..world.ents.len())
        .filter_map(|id| {
            let e = &world.ents[id];
            let objective = !e.removed && e.key("missionobjective").is_some_and(|v| v != "0");
            let entry = entry(world, id);
            let kind = entry.and_then(|o| kind(world, o)).or_else(|| world.gameplay.object(rules.objective).filter(|_| objective))?;
            let at = (e.origin - here) / rules.range;
            if !objective && (!says(kind, "showinradar") || at.length() > 1.) {
                return None;
            }
            Some(Blip {
                at,
                colour: colour(kind),
                objective,
                chosen: world.looked.id == Some(id) && world.looked.shown >= 1.,
                plain: says(kind, "showinsimplemode"),
                name: entry.and_then(|o| o.text("radardescription")).unwrap_or_default().to_owned(),
            })
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::super::arsenal::PlayerWeapon;
    use super::super::world::tests::{ent, world};
    use super::*;
    use crate::arena::actors::{rig::Rig, Actor};
    use std::rc::Rc;

    const DISPLAY: Display = Display { sight: 3000., range: 1200., study: (600., 1.5), fade: 0.25, typing: 0.6, frame: "frame", objective: "goal", radar: "radar", radar_on: "on", radar_view: "view", notices: None, bar: None };
    const RULES: crate::games::Rules = crate::games::Rules { display: Some(&DISPLAY), ..crate::games::Rules::NONE };

    /// A level with these things, each 32 units across: name, entry, where.
    fn level(things: &[(&str, &str, Vec3)]) -> World {
        let mut w = world();
        w.rules = &RULES;
        w.gameplay = std::rc::Rc::new(crate::arena::gameplay::Gameplay::parse(
            "OBJECT foe k\n{\nfloat red 1\nfloat showinradar 1\nfloat showinsimplemode 1\n}\nOBJECT panel k\n{\nfloat green 1\nfloat showinradar 1\nfloat alwaysshowreticle 1\n}\nOBJECT rock k\n{\nfloat blue 1\nfloat showinradar 0\n}\nOBJECT goal k\n{\nfloat red 1\nfloat green 1\n}\n\
             OBJECT door t\n{\nstring interactivetype panel\nstring description1 d1\nstring description2 d2\nstring description3 d3\nstring radardescription dr\n}\nOBJECT crystal t\n{\nstring interactivetype rock\nstring description1 c1\n}\nOBJECT beast t\n{\nstring interactivetype foe\nstring radardescription br\n}\n",
        ));
        w.arsenal.forward = Vec3::X;
        for (name, entry, at) in things {
            let mut e = ent(name);
            (e.origin, e.start_origin, e.size) = (*at, *at, Some((Vec3::splat(-16.), Vec3::splat(16.))));
            if !entry.is_empty() {
                e.keys.insert("archetype".into(), (*entry).into());
            }
            w.add(e);
        }
        w
    }
    fn hold_scanner(w: &mut World) {
        w.arsenal.weapons.push(Rc::new(PlayerWeapon { scanner: true, ..Default::default() }));
        w.arsenal.current = Some(w.arsenal.weapons.len() - 1);
    }
    fn words(w: &World) -> Vec<String> {
        framed(w).map(|f| f.2).unwrap_or_default()
    }

    /// R-EF2-007 TC-1.
    #[test]
    fn blips_lie_where_things_are_and_only_kinds_that_show_do() {
        let mut w = level(&[("a", "door", vec3(600., 0., 0.)), ("far", "door", vec3(1300., 0., 0.)), ("rock", "crystal", vec3(100., 0., 0.)), ("plain", "", vec3(50., 0., 0.))]);
        w.ents[w.player].origin = vec3(0., -300., 0.);
        let found = blips(&w);
        assert_eq!(found.len(), 1);
        assert_eq!((found[0].at, found[0].colour, found[0].plain, found[0].name.as_str()), (vec3(0.5, 0.25, 0.), vec3(0., 1., 0.), false, "dr"));
        let id = w.lookup("a").unwrap();
        w.ents[id].hidden = true;
        assert!(blips(&w).is_empty());
    }

    /// R-EF2-007 TC-1: an objective shows from any distance, whatever it is.
    #[test]
    fn an_objective_shows_however_far() {
        let mut w = level(&[("goal", "", vec3(0., 2400., 0.)), ("rock", "crystal", vec3(120., 0., 0.))]);
        let mut assets = crate::assets::Assets::fixture();
        for name in ["goal", "rock"] {
            let id = w.lookup(name).unwrap();
            use crate::arena::script::{lang::Value, vm::Host};
            super::super::commands::Binding { world: &mut w, assets: &mut assets }.command(None, Some(id), "missionobjective", &[Value::Float(1.)]);
        }
        let found = blips(&w);
        assert_eq!(found.iter().map(|b| (b.at, b.colour, b.objective)).collect::<Vec<_>>(), [(vec3(0., 2., 0.), vec3(1., 1., 0.), true), (vec3(0.1, 0., 0.), vec3(0., 0., 1.), true)]);
    }

    /// R-EF2-007 TC-1: a character's entry is its model's, until it dies.
    #[test]
    fn a_living_character_shows_by_its_models_entry() {
        let mut w = level(&[]);
        let mut rig = Rig::fixture(&[("idle", 1)]);
        rig.classname = "actor".into();
        rig.server.push(("archetype".into(), vec!["beast".into()]));
        let mut e = ent("beast");
        (e.origin, e.actor) = (vec3(0., 0., 600.), Some(Box::new(Actor::new(Rc::new(rig), 1.))));
        e.actor.as_mut().unwrap().health = 50.;
        let id = w.add(e);
        assert_eq!(blips(&w).iter().map(|b| (b.at.z, b.plain, b.name.clone())).collect::<Vec<_>>(), [(0.5, true, "br".to_owned())]);
        w.ents[id].actor.as_mut().unwrap().health = 0.;
        assert!(blips(&w).is_empty());
    }

    /// R-EF2-007 TC-2.
    #[test]
    fn a_frame_goes_round_what_is_looked_at_with_a_scanner_or_always_by_kind() {
        let mut w = level(&[("rock", "crystal", vec3(200., 0., 0.)), ("door", "door", vec3(400., 0., 0.))]);
        tick(&mut w, None, 0.1);
        // The rock is in front, and only a scanner shows it.
        assert!(framed(&w).is_none());
        hold_scanner(&mut w);
        assert_eq!(words(&w), ["c1"]);
        assert_eq!(framed(&w).unwrap().0, (vec3(184., -16., -16.), vec3(216., 16., 16.)));
        // Without one, the door still gets its own.
        w.arsenal.weapons.clear();
        w.arsenal.current = None;
        let rock = w.lookup("rock").unwrap();
        w.ents[rock].hidden = true;
        tick(&mut w, None, 0.1);
        assert_eq!(words(&w), ["d1"]);
        // It goes a quarter of a second after the player looks away.
        w.arsenal.forward = Vec3::Y;
        tick(&mut w, None, 0.1);
        assert!((w.looked.shown - 0.6).abs() < 1e-4 && framed(&w).is_some());
        tick(&mut w, None, 0.2);
        assert!(framed(&w).is_none());
        // Beyond the range nothing does.
        w.arsenal.forward = Vec3::X;
        w.ents[w.player].origin = vec3(-900., 0., 0.);
        tick(&mut w, None, 0.1);
        assert!(framed(&w).is_none());
    }

    /// R-EF2-007 TC-2: a wall hides what is behind it.
    #[test]
    fn a_wall_hides_what_is_behind_it() {
        let mut w = level(&[("door", "door", vec3(400., 0., 0.))]);
        let wall = |x: f32| Solid::fixture(&[(vec3(x, -100., -100.), vec3(x + 10., 100., 100.))]);
        tick(&mut w, Some(&wall(200.)), 0.1);
        assert!(framed(&w).is_none());
        tick(&mut w, Some(&wall(390.)), 0.1);
        assert!(framed(&w).is_some());
    }

    /// R-EF2-007 TC-2: a scan tells more, and everything after a second and a half near it.
    #[test]
    fn a_scan_tells_more_the_longer_it_is_held() {
        let mut w = level(&[("door", "door", vec3(500., 0., 0.))]);
        hold_scanner(&mut w);
        tick(&mut w, None, 0.6);
        assert_eq!((words(&w), w.looked.written), (vec!["d1".to_owned()], 1.));
        w.arsenal.firing = Some(0);
        tick(&mut w, None, 0.3);
        assert_eq!((words(&w), w.looked.written), (vec!["d2".to_owned()], 0.5));
        tick(&mut w, None, 1.3);
        assert_eq!(words(&w), ["d2", "d3"]);
        // Too far, the scan starts again.
        w.ents[w.player].origin = vec3(-200., 0., 0.);
        tick(&mut w, None, 2.);
        assert_eq!(words(&w), ["d2"]);
        w.arsenal.firing = None;
        tick(&mut w, None, 0.1);
        assert_eq!(words(&w), ["d1"]);
    }

    /// R-EF2-007 TC-2: a wall terminal is known by its definition's archetype, and a character not.
    #[test]
    fn a_placed_model_has_its_definitions_archetype() {
        let definition = |class: &str| format!("TIKI\nsetup\n{{\n}}\ninit\n{{\nserver\n{{\nclassname {class}\narchetype \"Terminal\"\n}}\n}}\n");
        assert_eq!(named(&definition("Dispenser")).as_deref(), Some("Terminal"));
        assert_eq!(named(&definition("Actor")), None);
    }
}
