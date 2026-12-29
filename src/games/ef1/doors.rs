//! What this game's doors have that the shared ones don't read for themselves: a `team`, which
//! opens and closes as one, a `soundset`, and this game's own flags and defaults. A door nothing
//! else opens has a volume of its own that whoever walks up touches (efgamex86.dll `0x2006ed70`,
//! `0x2006ec20`; spawn `0x2006ef10`).
use super::sounds::Sets;
use crate::arena::approach::Manner;
use crate::arena::movers::{travel, Movers};
use crate::assets::Assets;
use crate::bsp::Bsp;
use macroquad::prelude::*;
use std::collections::BTreeMap;

/// `spawnflags` bits.
const START_OPEN: u32 = 1;
const CRUSHER: u32 = 4;
const TOGGLE: u32 = 8;
/// Opens only for one heading for it.
const HEADING: u32 = 16;
/// Asks for a security clearance, which nothing here grants (assumed).
const CLEARANCE: u32 = 32;
/// The use key opens it.
const USABLE: u32 = 128;

const SPEED: f32 = 400.;
const WAIT: f32 = 2.;
const HARM: f32 = 2.;
const LIP: f32 = 8.;
/// The engine holds an inline model's bounds this much wider each way than the map gives them
/// (stvoy.exe `0x40aac1`).
const SPREAD: f32 = 1.;
/// How far the volume reaches out on each side of a doorway.
const OUT: f32 = 120.;
const DENIED: &str = "sound/voice/computer/misc/secaccreq.wav";

/// `LevelScripts::movers`.
pub fn setup(map: &Bsp, movers: &mut Movers, assets: &mut Assets) {
    apply(map, movers, &Sets::load(assets));
}

type Keys = BTreeMap<String, String>;

fn key<'a>(e: &'a Keys, name: &str) -> Option<&'a str> {
    e.iter().find(|(k, _)| k.eq_ignore_ascii_case(name)).map(|(_, v)| v.trim()).filter(|v| !v.is_empty())
}

fn number(e: &Keys, name: &str) -> Option<f32> {
    key(e, name).and_then(|v| v.parse::<f32>().ok()).filter(|v| v.is_finite())
}

fn flags(e: &Keys) -> u32 {
    key(e, "spawnflags").and_then(|f| f.parse().ok()).unwrap_or(0)
}

fn apply(map: &Bsp, movers: &mut Movers, sets: &Sets) {
    let doors: Vec<(usize, Option<String>, &Keys)> = map
        .entities
        .iter()
        .filter(|e| key(e, "classname") == Some("func_door"))
        .filter_map(|e| {
            let model = key(e, "model")?.strip_prefix('*')?.parse().ok()?;
            Some((model, key(e, "team").map(str::to_ascii_lowercase), e))
        })
        .collect();
    for (model, team, e) in &doors {
        let mates: Vec<&Keys> = match team {
            Some(_) => doors.iter().filter(|d| d.1 == *team).map(|d| d.2).collect(),
            None => vec![e],
        };
        // The team goes by its first door's flags, and by any door's name or health (assumed).
        let named = mates.iter().any(|m| key(m, "targetname").is_some());
        let shootable = mates.iter().any(|m| number(m, "health").is_some_and(|h| h > 0.));
        let mut master = flags(mates[0]);
        if named && master & TOGGLE != 0 {
            master &= !HEADING;
        } else if !named && master & HEADING != 0 {
            master &= !TOGGLE;
        }
        let Some(door) = movers.door_mut(*model) else { continue };
        let own = flags(e);
        door.team = team.clone();
        if let Some([start, moving, stop]) = key(e, "soundset").and_then(|n| sets.movers.get(&n.to_ascii_lowercase())).map(|s| s.waves.as_slice()) {
            door.sound_move = Some(start.clone());
            door.sound_loop = Some(moving.clone());
            door.sound_stop = Some(stop.clone());
        }
        door.speed = number(e, "speed").filter(|s| *s > 0.).unwrap_or(SPEED);
        door.wait = match number(e, "wait") {
            _ if master & TOGGLE != 0 => -1.,
            Some(w) if w < 0. => -1.,
            Some(w) if w > 0. => w,
            _ => WAIT,
        };
        // Only a team joins doors here, never touching.
        door.alone = true;
        door.carries = true;
        door.fired_shut = master & TOGGLE != 0;
        door.locked = master & CLEARANCE != 0;
        door.noise = door.locked.then(|| DENIED.to_owned());
        door.auto = !named && !shootable && master & USABLE == 0;
        door.elsewhere = !door.auto && master & USABLE == 0;
        // How far it goes is by its model's bounds, as the game measures it (efgamex86.dll
        // `0x2006e05c`), not by what of it is solid: some lifts are solid only under the feet.
        if let Some(m) = map.models.get(*model) {
            let spread = Vec3::splat(SPREAD);
            let far = travel(m.min - spread, m.max + spread, door.direction, number(e, "lip").unwrap_or(LIP));
            // A lip longer than the model takes it the other way, as the game lets it: a lift
            // that starts open stands that far up.
            if far < 0. {
                door.direction = -door.direction;
            }
            door.travel = far.abs();
        }
        // Shut, it stands where the map opens it, and opening takes it back.
        if own & START_OPEN != 0 {
            door.moved = door.direction * door.travel;
            door.direction = -door.direction;
        }
        let harm = number(e, "dmg").filter(|d| *d != 0.).unwrap_or(HARM);
        let mut manner = Manner::new(None, None, harm, own & CRUSHER != 0);
        // The game reads it as a whole number, of seconds, and a team goes by its first door's.
        manner.delay = key(mates[0], "delay").map_or(0., |d| d.split('.').next().and_then(|d| d.parse::<u32>().ok()).unwrap_or(0) as f32);
        door.manner = Some(manner);
    }
    volumes(movers, &doors.iter().map(|d| (d.0, flags(d.2))).collect::<Vec<_>>());
}

/// The volume of each door that opens on approach: round all of its team, reaching out through the
/// thinnest way.
fn volumes(movers: &mut Movers, flagged: &[(usize, u32)]) {
    for &(model, _) in flagged {
        if !movers.doors.iter().any(|d| d.model == model && d.auto) {
            continue;
        }
        let team = movers.linked(model);
        let (mut low, mut high, mut middle) = (Vec3::INFINITY, Vec3::NEG_INFINITY, Vec3::ZERO);
        for &i in &team {
            let d = &movers.doors[i];
            low = low.min(d.min + d.moved);
            high = high.max(d.max + d.moved);
            middle += (d.min + d.max) * 0.5 + d.moved;
        }
        middle /= team.len() as f32;
        let size = high - low;
        let out = if size.x <= size.y && size.x <= size.z {
            Vec3::X
        } else if size.y <= size.z {
            Vec3::Y
        } else {
            Vec3::Z
        } * OUT;
        let master = movers.doors[team[0]].model;
        let heading = flagged.iter().any(|&(m, f)| m == master && f & HEADING != 0).then_some(middle);
        if let Some(manner) = movers.door_mut(model).and_then(|d| d.manner.as_mut()) {
            (manner.sensor, manner.heading) = (Some((low - out, high + out)), heading);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn entity(keys: &[(&str, &str)]) -> Keys {
        keys.iter().map(|&(k, v)| (k.to_owned(), v.to_owned())).collect()
    }

    fn door(model: &str, more: &[(&str, &str)]) -> Keys {
        let mut e = entity(&[("classname", "func_door"), ("model", model), ("soundset", "Doors")]);
        e.extend(entity(more));
        e
    }

    fn set_up(entities: Vec<Keys>) -> Movers {
        let mut map = Bsp::two_boxes();
        map.entities = entities;
        let mut movers = Movers::load(&map).unwrap();
        apply(&map, &mut movers, &Sets::parse(super::super::sounds::tests::TEXT));
        movers
    }

    /// TC-2 (R-EF-004.C7): doors of a team move together though they don't touch, and sound by
    /// their set.
    #[test]
    fn doors_of_a_team_move_together_and_sound_by_their_set() {
        let mut movers = set_up(vec![door("*0", &[("team", "bay")]), door("*1", &[("team", "bay")])]);
        let first = movers.doors[0].model;
        assert_eq!(movers.linked(first).len(), 2);
        movers.open(first);
        assert!(movers.doors.iter().all(|d| d.requested));
        let d = &movers.doors[1];
        assert_eq!(d.sound_move.as_deref(), Some("sound/movers/doors/go.wav"));
        assert_eq!(d.sound_loop.as_deref(), Some("sound/movers/doors/move.wav"));
        assert_eq!(d.sound_stop.as_deref(), Some("sound/movers/doors/halt.wav"));
    }

    /// TC-5 (R-EF-004.C11): a door nothing else opens has one volume round its whole team, out
    /// 120 units each side of the thin way; a team any door of which is named has none.
    #[test]
    fn a_door_nothing_else_opens_has_a_volume_round_its_team() {
        let movers = set_up(vec![door("*0", &[("team", "bay")]), door("*1", &[("team", "bay")])]);
        let (a, b) = (&movers.doors[0], &movers.doors[1]);
        let (low, high) = (a.min.min(b.min), a.max.max(b.max));
        for d in &movers.doors {
            let sensor = d.manner.unwrap().sensor.unwrap();
            assert!(d.auto && !d.elsewhere);
            let grown = (low - sensor.0, sensor.1 - high);
            assert_eq!(grown.0, grown.1);
            assert_eq!(grown.0.element_sum(), OUT);
        }
        let movers = set_up(vec![door("*0", &[("team", "bay")]), door("*1", &[("team", "bay"), ("targetname", "lab")])]);
        for d in &movers.doors {
            assert!(!d.auto && d.elsewhere && d.manner.unwrap().sensor.is_none());
        }
    }

    /// TC-6 (R-EF-004.C12): this game's speed, wait and harm, and what its flags mean.
    #[test]
    fn speed_wait_and_flags_are_this_games() {
        let d = &set_up(vec![door("*0", &[])]).doors[0];
        assert_eq!((d.speed, d.wait, d.manner.unwrap().harm, d.manner.unwrap().crusher), (400., 2., 2., false));
        assert!(d.auto && d.alone && !d.locked && !d.fired_shut && d.manner.unwrap().heading.is_none());
        let d = &set_up(vec![door("*0", &[("speed", "90"), ("wait", "5"), ("dmg", "40"), ("spawnflags", "20")])]).doors[0];
        assert_eq!((d.speed, d.wait, d.manner.unwrap().harm, d.manner.unwrap().crusher), (90., 5., 40., true));
        assert!(d.manner.unwrap().heading.is_some());
        // Toggle stays open; with a heading asked for and no name, the toggle is dropped.
        let d = &set_up(vec![door("*0", &[("spawnflags", "8")])]).doors[0];
        assert!(d.wait < 0. && d.fired_shut && d.auto);
        let d = &set_up(vec![door("*0", &[("spawnflags", "24")])]).doors[0];
        assert!(d.wait == 2. && !d.fired_shut);
        // The use key's, and no walking up to it.
        let d = &set_up(vec![door("*0", &[("spawnflags", "128"), ("targetname", "x")])]).doors[0];
        assert!(!d.auto && !d.elsewhere && !d.locked);
        // One that wants a clearance stays shut and says so.
        let d = &set_up(vec![door("*0", &[("spawnflags", "32")])]).doors[0];
        assert!(d.locked && d.noise.as_deref() == Some(DENIED));
    }

    /// TC-13 (R-EF-004.C19): a door goes by the bounds the map gives its model, a unit wider each
    /// way as the engine holds them, less its `lip`: a lift of which only the floor is solid still
    /// goes all the way.
    #[test]
    fn a_door_slides_by_its_models_bounds_not_its_solid_brushes() {
        let lift = |more: &[(&str, &str)]| {
            let mut map = Bsp::two_boxes();
            // A car 240 tall of which only the lowest 96 are solid.
            map.models[1].max.z = 240.;
            let mut e = door("*1", &[("angle", "-2"), ("targetname", "lift")]);
            e.extend(entity(more));
            map.entities = vec![e];
            let mut movers = Movers::load(&map).unwrap();
            apply(&map, &mut movers, &Sets::default());
            movers.doors.remove(0)
        };
        assert_eq!(lift(&[]).travel, 234.);
        assert_eq!(lift(&[("lip", "0")]).travel, 242.);
        let back = lift(&[("lip", "300")]);
        assert_eq!((back.direction, back.travel), (Vec3::Z, 58.));
        let open = lift(&[("spawnflags", "1")]);
        assert_eq!(open.offset(), -Vec3::Z * 234.);
    }

    /// TC-13 (R-EF-004.C20): a lift is the floor of whoever stands on it, and takes them along.
    #[test]
    fn a_lift_is_the_floor_of_whoever_stands_on_it() {
        let mut map = Bsp::two_boxes();
        map.entities = vec![door("*1", &[("angle", "-2"), ("targetname", "lift")])];
        let mut movers = Movers::load(&map).unwrap();
        apply(&map, &mut movers, &Sets::default());
        let lift = &movers.doors[0];
        assert!(lift.carries);
        let top = vec3((lift.min.x + lift.max.x) * 0.5, (lift.min.y + lift.max.y) * 0.5, lift.max.z);
        assert!(lift.under(top + Vec3::Z * 0.03, 15.));
        assert!(!lift.under(top + Vec3::Z * 20., 15.));
        assert!(!lift.under(top + Vec3::X * 500., 15.));
    }

    /// TC-11 (R-EF-004.C17): `delay` is whole seconds, the team's first door's.
    #[test]
    fn a_delay_is_the_first_doors_in_whole_seconds() {
        let delay = |movers: &Movers| movers.doors.iter().map(|d| d.manner.unwrap().delay).collect::<Vec<_>>();
        assert_eq!(delay(&set_up(vec![door("*0", &[("team", "bay"), ("delay", "2")]), door("*1", &[("team", "bay")])])), [2., 2.]);
        assert_eq!(delay(&set_up(vec![door("*0", &[("delay", ".5")])])), [0.]);
    }

    /// TC-6: a door that starts open stands there shut to the engine, and opening takes it back
    /// to where the map drew it.
    #[test]
    fn a_door_that_starts_open_opens_back() {
        let mut movers = set_up(vec![door("*0", &[("spawnflags", "1"), ("angle", "-1"), ("lip", "0"), ("targetname", "x")])]);
        let d = &mut movers.doors[0];
        assert_eq!(d.offset(), Vec3::Z * d.travel);
        d.requested = true;
        d.tick(0.001, true, false);
        d.tick(10., true, false);
        assert_eq!(d.offset(), Vec3::ZERO);
    }
}
