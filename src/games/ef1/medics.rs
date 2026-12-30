//! The crew's medics, as level scripts put it: the behaviours `BS_MEDIC`, `BS_MEDIC_COMBAT` and
//! `BS_MEDIC_HIDE`. `healing` does the rest. Read from the game's program (efgamex86.dll, the
//! function named beside each) without running it; what is assumed says so.
use super::skill;
use crate::arena::script::fighters::Stance;
use crate::arena::script::healing::Healing;
use crate::arena::script::world::World;

/// Health given at a time, by the skill (`0x2008e9d0`).
const GIVES: [f32; super::by_skill::SKILLS] = [12., 8., 4.];
/// What a medic's arms show, healing another and itself (`0x2008eb20`, by its table of clips).
const TREATS: &str = "TORSO_MEDICORDER1";
const OWN: &str = "TORSO_TRICORDER1";

/// What a script says of it. False if it is something else.
pub fn set(world: &mut World, id: usize, key: &str, text: &str) -> bool {
    if key != "SET_BEHAVIOR_STATE" {
        return false;
    }
    let behaviour = text.trim().to_ascii_uppercase();
    let (gives, most) = (GIVES[skill::of(world)], skill::max_health(world));
    let Some(state) = world.ents[id].figure.as_mut().map(|f| &mut f.state) else { return false };
    let medic = matches!(behaviour.as_str(), "BS_MEDIC" | "BS_MEDIC_COMBAT" | "BS_MEDIC_HIDE");
    state.heals = medic.then(|| Healing { gives, most, worse_off: behaviour != "BS_MEDIC", treats: TREATS.into(), own: OWN.into(), ..Healing::default() });
    if let Some(fight) = state.fight.as_mut().filter(|_| medic) {
        // One that hides doesn't shoot; the others do at whom they see, from where they stand (assumed).
        fight.stance = if behaviour == "BS_MEDIC_HIDE" { Stance::Quiet } else { Stance::Stands };
    }
    medic
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::arena::script::fighters::Fight;
    use crate::arena::script::figures::{Figure, State};
    use crate::arena::script::world::Ent;
    use crate::bsp::Bsp;
    use crate::games::ef1::{characters, icarus::Value};

    /// TC-5 (R-EF-008.C9): a medic is one for as long as the behaviour says so, and gives less the
    /// harder the skill.
    #[test]
    fn a_medic_is_made_by_its_behaviour() {
        let mut world = World::new(&Bsp::two_boxes());
        let state = State { fight: Some(Box::new(Fight::default())), ..State::default() };
        let id = world.add_named(Ent { figure: Some(Figure::new(state)), ..Ent::default() });
        let mut told = |skill: f32, text: &str| {
            world.skill = skill;
            characters::act(&mut world, id, "SET_BEHAVIOR_STATE", &Value::Text(text.into()));
            assert!(world.deferred.is_empty());
            let state = &world.ents[id].figure.as_ref().unwrap().state;
            (state.heals.as_ref().map(|h| (h.gives, h.worse_off)), state.fight.as_ref().unwrap().stance)
        };
        assert_eq!(told(0., "BS_MEDIC"), (Some((12., false)), Stance::Stands));
        assert_eq!(told(1., "BS_MEDIC_COMBAT"), (Some((8., true)), Stance::Stands));
        assert_eq!(told(2., "BS_MEDIC_HIDE"), (Some((4., true)), Stance::Quiet));
        assert_eq!(told(2., "BS_DEFAULT").0, None);
    }
}
