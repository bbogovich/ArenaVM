//! Characters who go where their leader goes, and those whose part is over, as level scripts put it:
//! `SET_LEADER`, `SET_FOLLOWDIST` and the behaviours `BS_FORMATION`, `BS_FOLLOW_LEADER` and
//! `BS_REMOVE` (efgamex86.dll `0x20090a60`). `following` and `leaving` do the rest.
use crate::arena::script::fighters::Stance;
use crate::arena::script::stepping_back::Room;
use crate::arena::script::world::World;

/// How far one told only to follow its leader lets them get.
const FOLLOWS_WITHIN: f32 = 96.;

/// What a script says of it. False if it is something else.
pub fn set(world: &mut World, id: usize, key: &str, text: &str, number: f32) -> bool {
    let named = match text.trim().to_ascii_lowercase().as_str() {
        _ if key != "SET_LEADER" => None,
        "" | "null" | "none" => None,
        "player" | "munro" => Some(world.player),
        name => world.named(name).into_iter().find(|&at| at != id),
    };
    let Some(state) = world.ents[id].figure.as_mut().map(|f| &mut f.state) else { return false };
    match key {
        "SET_LEADER" => {
            state.leader = named;
            if state.with_leader {
                state.follows = named;
            }
        }
        "SET_FOLLOWDIST" => state.keeps = Some(number).filter(|n| *n > 0.),
        "SET_BEHAVIOR_STATE" => {
            let behaviour = text.trim().to_ascii_uppercase();
            state.leaves = behaviour == "BS_REMOVE";
            state.room = Room::makes(behaviour == "BS_FORMATION");
            let with_leader = matches!(behaviour.as_str(), "BS_FORMATION" | "BS_FOLLOW_LEADER");
            if state.leader.is_some() && with_leader {
                state.follows = state.leader;
            } else if state.leader.is_some() && state.with_leader && state.follows == state.leader {
                state.follows = None;
            }
            state.with_leader = with_leader;
            match behaviour.as_str() {
                "BS_FOLLOW_LEADER" => {
                    state.keeps.get_or_insert(FOLLOWS_WITHIN);
                }
                // In formation it fights from where it is.
                "BS_FORMATION" => {
                    if let Some(fight) = state.fight.as_mut().filter(|f| state.follows.is_some() && f.stance == Stance::Quiet) {
                        fight.stance = Stance::Stands;
                    }
                }
                "BS_REMOVE" => {}
                _ => return false,
            }
        }
        _ => return false,
    }
    true
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::arena::script::fighters::Fight;
    use crate::arena::script::figures::{Figure, State};
    use crate::arena::script::world::Ent;
    use crate::bsp::Bsp;
    use crate::games::ef1::{characters, icarus::Value};

    /// TC-4 (R-EF-008.C2): a leader is followed while the behaviour says so, in whichever order the
    /// two are told; one that is to go is marked, until told to do something else.
    #[test]
    fn a_leader_is_followed_as_told() {
        let mut world = World::new(&Bsp::two_boxes());
        let mut person = |name: &str| {
            let mut e = Ent::default();
            e.name = name.into();
            e.figure = Some(Figure::new(State { fight: Some(Box::new(Fight::default())), ..State::default() }));
            world.add_named(e)
        };
        let (id, leader) = (person("member"), person("chief"));
        let player = world.player;
        let mut told = |key: &str, text: &str| {
            characters::act(&mut world, id, key, &text.parse().map_or_else(|_| Value::Text(text.into()), Value::Number));
            let state = &world.ents[id].figure.as_ref().unwrap().state;
            (state.follows, state.fight.as_ref().unwrap().stance, state.keeps, state.leaves)
        };
        assert_eq!(told("SET_LEADER", "chief"), (None, Stance::Quiet, None, false));
        assert_eq!(told("SET_BEHAVIOR_STATE", "BS_FORMATION"), (Some(leader), Stance::Stands, None, false));
        assert_eq!(told("SET_LEADER", "munro").0, Some(player));
        assert_eq!(told("SET_LEADER", "NULL").0, None);
        assert_eq!(told("SET_LEADER", "chief").0, Some(leader));
        assert_eq!(told("SET_BEHAVIOR_STATE", "BS_FOLLOW_LEADER"), (Some(leader), Stance::Quiet, Some(96.), false));
        assert_eq!(told("SET_FOLLOWDIST", "200").2, Some(200.));
        assert_eq!(told("SET_BEHAVIOR_STATE", "BS_FOLLOW_LEADER").2, Some(200.));
        assert_eq!(told("SET_BEHAVIOR_STATE", "BS_DEFAULT").0, None);
        told("SET_BEHAVIOR_STATE", "BS_FORMATION");
        assert!(told("SET_BEHAVIOR_STATE", "BS_REMOVE").3 && !told("SET_BEHAVIOR_STATE", "BS_IDLE").3);
    }
}
