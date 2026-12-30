//! What level scripts ask of characters: the one way through which they do. What isn't done yet is
//! counted (`World::deferred`) and said once, and over after a time that lets the script go on; so
//! is all that is asked of one who hasn't come yet.
use super::fighting;
use super::icarus::Value;
use super::level::greeting::SILENT;
use crate::arena::script::fighters::Stance;
use crate::arena::script::figures::{self, Hold, Playing, ABOVE_FEET};
use crate::arena::script::world::World;
use macroquad::prelude::Vec3;

/// How long what isn't done counts as taking, in seconds (assumed): long enough for a scene's lines
/// not to fall on top of each other.
const NOMINAL: f32 = 1.;
/// How long a walk takes: the level says when it is over (`Machine::arrived`).
pub const UNTIL_THERE: f32 = 1e9;

/// Whether an entity is a character, or what makes one.
pub fn is(world: &World, id: usize) -> bool {
    world.ents[id].class.to_ascii_lowercase().starts_with("npc_")
}

/// Whether a script's `set` key is only for characters, so that the game itself does nothing with it
/// on anything else.
pub fn for_them_only(key: &str) -> bool {
    matches!(key, "SET_DPITCH" | "SET_DYAW" | "SET_LEAN" | "SET_NO_RESPONSE") || super::faces::takes(key)
}

/// Do something with a character: a script's `set` key, or `kill`. Says how many seconds that takes.
pub fn act(world: &mut World, id: usize, key: &str, value: &Value) -> f32 {
    if let Some(seconds) = done(world, id, key, value) {
        return seconds;
    }
    undone(world, format!("character {key}"));
    match key {
        "SET_NAVGOAL" => NOMINAL,
        // -1 holds a pose until told otherwise, which no script waits for.
        "SET_ANIM_HOLDTIME_BOTH" | "SET_ANIM_HOLDTIME_UPPER" | "SET_ANIM_HOLDTIME_LOWER" if value.number() > 0. => NOMINAL,
        _ => 0.,
    }
}

/// What can be done, or none.
fn done(world: &mut World, id: usize, key: &str, value: &Value) -> Option<f32> {
    world.ents[id].figure.as_ref()?;
    let (now, text, number, skill) = (world.time, value.text(), value.number(), super::skill::of(world));
    let yes = matches!(text.to_ascii_lowercase().as_str(), "true" | "1");
    match key {
        "kill" | "SET_HEALTH" if key == "kill" || number <= 0. => {
            if world.ents[id].figure.as_ref().is_some_and(|f| !f.state.dead) {
                figures::hurt(world, id, f32::MAX);
                world.stage.harmed.push((id, true));
            }
            return Some(0.);
        }
        "SET_NAVGOAL" => return walk(world, id, &text),
        "SET_LOOK_TARGET" | "SET_VIEWTARGET" => {
            let at = match text.trim().to_ascii_lowercase().as_str() {
                "" | "null" | "none" => None,
                "munro" | "player" => Some(world.player),
                name => Some(world.named(name).into_iter().find(|&at| at != id && !world.ents[at].removed)?),
            };
            let from = world.ents[id].origin;
            let towards = at.map(|at| world.ents[at].origin - from);
            let state = &mut world.ents[id].figure.as_mut()?.state;
            // One turns the head for as long as it is told to; the other the whole figure, once.
            if key == "SET_LOOK_TARGET" {
                state.look = at;
            } else if let Some(towards) = towards.filter(|_| !state.dead) {
                state.turning = Some(towards.y.atan2(towards.x).to_degrees());
            }
            return Some(0.);
        }
        "SET_PLAYER_USABLE" => {
            world.ents[id].put_key(super::asked::USABLE, if yes { "1" } else { "0" });
            return Some(0.);
        }
        "SET_NO_RESPONSE" => {
            let e = &mut world.ents[id];
            if yes {
                e.put_key(SILENT, "1");
            } else {
                e.drop_key(SILENT);
            }
            return Some(0.);
        }
        "SET_SQUADNAME" => {
            // Who joins somebody's squad goes with them. The player's bears his name.
            let leader = match text.trim().to_ascii_lowercase().as_str() {
                "" | "null" | "none" => None,
                "munro" | "player" => Some(world.player),
                name => world.named(name).into_iter().find(|&at| at != id),
            };
            let state = &mut world.ents[id].figure.as_mut()?.state;
            state.follows = leader;
            // They help them fight, from where they stand.
            if let Some(fight) = state.fight.as_mut().filter(|f| leader.is_some() && f.stance == Stance::Quiet) {
                fight.stance = Stance::Stands;
            }
            return Some(0.);
        }
        _ => {}
    }
    let fights = fighting::set(world, id, key, &text, number) | super::leaders::set(world, id, key, &text, number);
    let e = &mut world.ents[id];
    let state = &mut e.figure.as_mut()?.state;
    // The dead do as they are told no more, but may still be hidden.
    let tracks = |state: &mut figures::State, set: &dyn Fn(&mut Option<Playing>)| {
        if state.dead {
            return;
        }
        if !key.ends_with("_UPPER") {
            set(&mut state.legs);
        }
        if !key.ends_with("_LOWER") {
            set(&mut state.torso);
        }
    };
    match key {
        "SET_ANIM_BOTH" | "SET_ANIM_UPPER" | "SET_ANIM_LOWER" => {
            tracks(state, &|playing| *playing = Some(Playing { clip: text.to_ascii_uppercase(), start: now, hold: Hold::Whole }));
        }
        "SET_ANIM_HOLDTIME_BOTH" | "SET_ANIM_HOLDTIME_UPPER" | "SET_ANIM_HOLDTIME_LOWER" => {
            let hold = if number < 0. { Hold::Forever } else { Hold::Until(now + number / 1000.) };
            tracks(state, &|playing| {
                if let Some(playing) = playing {
                    playing.hold = hold;
                }
            });
        }
        // One who fights turns to whom they fight and to nothing else (`0x200a6f00`).
        "SET_DYAW" if state.fight.as_ref().is_some_and(|f| f.mind.enemy.is_some()) => {}
        "SET_DYAW" => state.turning = Some(number).filter(|_| !state.dead),
        // How far the head is down (`0x200a6e10`; assumed: the head does all of it).
        "SET_DPITCH" => state.tilt = -number,
        "SET_LEAN" => {
            let to = ["LEFT", "RIGHT"].into_iter().find(|to| text.trim().eq_ignore_ascii_case(to));
            let clip = |low: &str| to.map(|to| format!("LEGS_{low}LEAN_{to}1"));
            state.lean(clip("").map(|up| [up, clip("CR").unwrap_or_default()]), now);
        }
        _ if super::faces::takes(key) => state.face.told(key, number, now, |low, high| macroquad::rand::gen_range(low, high)),
        "SET_SOLID" => e.solid = yes && !state.dead,
        "SET_INVISIBLE" => e.hidden = yes,
        "SET_HEALTH" => state.health = number,
        "SET_PLAYER_TEAM" => state.team = fighting::team(&text),
        "SET_ENEMY_TEAM" => state.enemy_team = fighting::team(&text),
        "SET_WALKSPEED" => state.walk_speed = number.max(1.),
        "SET_RUNSPEED" => state.run_speed = number.max(1.) + super::by_skill::hurry(state, skill),
        "SET_YAWSPEED" => state.yaw_speed = number.max(0.),
        "SET_WIDTH" => state.half_width = number.max(1.),
        "SET_HEIGHT" => state.height = number.max(1.),
        "SET_CROUCHHEIGHT" => state.crouch_height = number.max(1.),
        "SET_BEAM" => state.beam = yes,
        "SET_CROUCHED" => state.crouch(yes, now),
        "SET_FORWARDMOVE" => state.drive = number,
        "SET_WALKING" => state.runs = !yes,
        "SET_RUNNING" => state.runs = yes,
        "SET_BEHAVIOR_STATE" => {
            // Told to do something of its own, it follows nobody any more (assumed).
            if !matches!(text.to_ascii_uppercase().as_str(), "BS_DEFAULT" | "BS_FORMATION" | "BS_FOLLOW_LEADER") {
                state.follows = None;
            }
            // How it goes where it is sent.
            match text.to_ascii_uppercase().as_str() {
                "BS_WALK" => state.runs = false,
                "BS_RUN" | "BS_RUN_AND_SHOOT" => state.runs = true,
                _ if fights => {}
                _ => return None,
            }
        }
        "SET_BOLTON_ON" | "SET_BOLTON_OFF" => {
            state.worn.retain(|worn| !worn.eq_ignore_ascii_case(&text));
            if key == "SET_BOLTON_ON" {
                state.worn.push(text);
            }
            e.figure.as_mut()?.body = None;
        }
        _ if fights => {}
        _ => return None,
    }
    Some(0.)
}

/// Send it to something with a name, by the map's waypoints if need be.
fn walk(world: &mut World, id: usize, to: &str) -> Option<f32> {
    let to = to.trim();
    let goal = match to.to_ascii_lowercase().as_str() {
        "" | "null" => None,
        "player" | "munro" => Some(world.ents[world.player].origin + Vec3::Z * ABOVE_FEET),
        _ => Some(world.named(to).into_iter().find(|&at| at != id && !world.ents[at].removed).map(|at| world.ents[at].origin)?),
    };
    let ways = figures::ways(world);
    let state = &mut world.ents[id].figure.as_mut()?.state;
    match goal.filter(|_| !state.dead) {
        Some(goal) => {
            state.go(goal, ways);
            Some(UNTIL_THERE)
        }
        None => {
            state.walk = None;
            Some(0.)
        }
    }
}

/// Count something scripts ask for that isn't done yet, and say so the first time.
pub fn undone(world: &mut World, what: String) {
    let count = world.deferred.entry(what.clone()).or_default();
    *count += 1;
    if *count == 1 {
        println!("level script: not done yet: {what}");
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::arena::script::fighters::Fight;
    use crate::arena::script::figures::{Figure, State};
    use crate::arena::script::world::Ent;
    use crate::bsp::Bsp;

    /// TC-4 (R-EF-009.C4, C8): who joins the player's squad follows him and fights beside him, until
    /// told to leave it or to do something else.
    #[test]
    fn who_joins_the_squad_follows() {
        let mut world = World::new(&Bsp::two_boxes());
        let state = State { fight: Some(Box::new(Fight { stance: Stance::Quiet, ..Fight::default() })), ..State::default() };
        let mut member = Ent::default();
        member.figure = Some(Figure::new(state));
        let id = world.add_named(member);
        let mut told = |key: &str, text: &str| {
            act(&mut world, id, key, &Value::Text(text.into()));
            let state = &world.ents[id].figure.as_ref().unwrap().state;
            (state.follows == Some(world.player), state.follows.is_none(), state.fight.as_ref().unwrap().stance)
        };
        assert_eq!(told("SET_SQUADNAME", "munro"), (true, false, Stance::Stands));
        assert!(told("SET_SQUADNAME", "NULL").1);
        assert!(told("SET_SQUADNAME", "Munro").0);
        assert!(told("SET_BEHAVIOR_STATE", "BS_WALK").1);
    }
}
