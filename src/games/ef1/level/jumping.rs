//! `SET_TELEPORT_DEST`: someone is at a place at once, without walking there. While someone else
//! stands there they wait, and so does the script that sent them (efgamex86.dll 0x200a6030, which
//! looks again each tenth of a second; here, each tick).
use super::Scene;
use crate::arena::script::figures;
use crate::games::ef1::characters::UNTIL_THERE;
use crate::games::ef1::icarus::Machine;
use macroquad::prelude::Vec3;

impl Scene<'_> {
    /// Send one there, and say when what sent them may go on.
    pub(super) fn jump(&mut self, me: usize, to: Vec3) -> f32 {
        if self.jumped(me, to) {
            self.level.kept.jumping.remove(&me);
            return self.world.time;
        }
        self.level.kept.jumping.insert(me, to);
        self.world.time + UNTIL_THERE
    }
    /// Whether they are there now: not while someone else is.
    fn jumped(&mut self, me: usize, to: Vec3) -> bool {
        let solid = std::mem::take(&mut self.world.ents[me].solid);
        let free = me == self.world.player || !figures::taken(self.world, to, 15., 56.);
        self.world.ents[me].solid = solid;
        if free {
            self.put(me, Some(to), None, 0.);
        }
        free
    }
    pub(super) fn jump_waiting(&mut self, machine: &mut Machine) {
        for (me, to) in self.level.kept.jumping.clone() {
            if self.world.ents[me].removed || self.jumped(me, to) {
                self.level.kept.jumping.remove(&me);
                machine.arrived(me, self.world.time);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::super::tests::{Play, RUNNER, START};
    use crate::games::ef1::ibi::made::{affect, end, number, say, text, word};
    use macroquad::prelude::{vec3, Vec3};

    /// TC-2 (R-EF-009.C1): one sent somewhere is there at once; while another stands there they
    /// wait, and what waits for them waits too.
    #[test]
    fn someone_is_there_at_once_unless_another_is() {
        let guard = &[("classname", "NPC_Starfleet"), ("npc_type", "security"), ("npc_targetname", "guard"), ("origin", "300 0 24")][..];
        let other = &[("classname", "NPC_Starfleet"), ("npc_type", "security"), ("npc_targetname", "other"), ("origin", "100 0 24")][..];
        let dest = (26, vec![text("SET_TELEPORT_DEST"), word(14), number(100.), number(0.), number(24.)]);
        let script = vec![affect("guard", 56.), say(41, &["go"]), dest, end(), say(42, &["go"]), say(23, &["go"]), say(29, &["there"]), end()];
        let mut play = Play::with("jumps", &[START, RUNNER, guard, other], &[("a", script)], &[("ext_data/npcs.cfg", "security\n{\n playerteam starfleet\n}\n")]);
        let (one, other) = (play.find("guard"), play.find("other"));
        play.go(1.);
        assert_eq!(play.world.ents[one].origin, vec3(300., 0., 24.));
        assert!(play.world.centerprint.is_none());
        play.world.ents[other].origin += Vec3::Y * 200.;
        play.go(0.2);
        assert_eq!(play.world.ents[one].origin, vec3(100., 0., 24.));
        assert_eq!(play.world.centerprint.as_ref().map(|p| p.0.as_str()), Some("there"));
    }

    /// TC-2 (R-EF-009.C1): of two places that give the same name, the one already there is meant,
    /// not the one whose place is still to bring them, whichever the map lists first.
    #[test]
    fn who_is_there_is_meant_before_who_is_to_come() {
        let later = &[("classname", "NPC_Starfleet"), ("npc_type", "security"), ("npc_targetname", "guard"), ("targetname", "call"), ("origin", "900 0 24")][..];
        let there = &[("classname", "NPC_Starfleet"), ("npc_type", "security"), ("npc_targetname", "guard"), ("origin", "300 0 24")][..];
        let script = vec![affect("player", 56.), say(26, &["SET_COPY_ORIGIN", "guard"]), end()];
        let mut play = Play::with("meant", &[START, RUNNER, later, there], &[("a", script)], &[("ext_data/npcs.cfg", "security\n{\n playerteam starfleet\n}\n")]);
        play.go(0.5);
        assert_eq!(play.world.player_warp.map(|to| to.x), Some(300.), "the player is where the one who is there stands");
    }
}
