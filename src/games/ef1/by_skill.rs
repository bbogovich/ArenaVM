//! What the skill the player chose changes in the game's fights: easy, middle and hard, each a row of
//! three. Read from the game's program (efgamex86.dll, the function named beside each) without running
//! it; what is assumed says so. How characters aim, how soon they attack and how far they see and hear
//! is the same at every skill: none of the functions that use those figures asks for it.
use crate::arena::script::fighters::Winces;
use crate::arena::script::figures::State;
use crate::arena::script::world::World;

/// The skills there are, 0 easiest, as `skill::of` tells them.
pub const SKILLS: usize = 3;
type Row = [f32; SKILLS];

/// The harm of one shot of a character's, or of one blow; none for a weapon that harms alike.
pub fn harm(weapon: &str, who: &State, skill: usize) -> Option<f32> {
    let row: Row = match weapon {
        // `0x20084530`.
        "scavenger_rifle" | "chaotica_guard_gun" => [3., 7., 9.],
        // `0x20087a80`, `0x200891e0`, `0x20089320`.
        "bot_welder" => [4., 8., 10.],
        "paladin" => [4., 8., 12.],
        "desperado" => [3., 6., 9.],
        // `0x200890c0`, `0x200877b0`.
        "klingon_blade" | "imperial_blade" => [1., 3., 5.],
        "borg_assimilator" | "borg_drill" => [1., 1., 5.],
        // `0x20053900`, `0x20054dd0`, `0x2004fb60`; the last is the harvester's, and assumed for the rest.
        "melee" => match who.team.as_str() {
            "species8472" => [7., 10., 14.],
            _ if is_warrior(who) => [10., 30., 50.],
            _ => [1., 3., 5.],
        },
        _ => return None,
    };
    Some(row[skill])
}
/// How fast a shot flies, where that differs (`0x20087a80`, `0x20087d40`).
pub fn speed(weapon: &str, skill: usize) -> Option<f32> {
    let row: Row = match weapon {
        "bot_welder" => [500., 650., 800.],
        "bot_rocket" => [250., 325., 400.],
        _ => return None,
    };
    Some(row[skill])
}
/// Seconds after the last shot of a burst (`0x20091990`, `0x20092410`). Single shots of the rifle are
/// alike at every skill.
pub fn pause(weapon: &str, single: bool, skill: usize) -> Option<f32> {
    let row: Row = match weapon {
        "scavenger_rifle" | "chaotica_guard_gun" if !single => [1.5, 1., 0.5],
        "bot_welder" => [2., 1.5, 1.],
        _ => return None,
    };
    Some(row[skill])
}
/// The harm of a bolt of the Forge's turret (`0x2007ff70`).
const TURRET: Row = [2., 5., 8.];

fn is_warrior(who: &State) -> bool {
    matches!(who.kind.as_str(), "warriorbot" | "warriorbot_boss")
}

/// How often one shows that a hit hurts, which stops it for a moment (`0x20099960`).
pub fn winces(who: &State, skill: usize) -> Winces {
    let usual = ([0.75, 0.35, 0.05] as Row)[skill];
    let (small, big) = match who.team.as_str() {
        "starfleet" => (0.25, 1.),
        "forge" if who.kind != "vohrsoth" => (0., 0.),
        "dreadnought" if !is_warrior(who) => (0., usual * 0.5),
        "hirogen" if who.kind != "hirogenalpha" => (1., 1.),
        _ => (usual, 1.),
    };
    Winces { small, big, from: 50. }
}
/// How often one at odds with somebody else turns on the player who hurts it (`0x20099d70`).
pub fn turns(skill: usize) -> f32 {
    ([0.1, 0.5, 1.] as Row)[skill]
}
/// How much faster than its listed speed one runs (`0x20056b20`).
pub fn hurry(who: &State, skill: usize) -> f32 {
    let step = match who.team.as_str() {
        "borg" | "species8472" => 25.,
        "stasis" => 20.,
        _ if is_warrior(who) => 20.,
        _ => 0.,
    };
    step * skill as f32
}

/// Give the level's turrets the harm of its skill. The dreadnought's is alike at all.
pub fn arm_turrets(world: &mut World) {
    let skill = super::skill::of(world);
    for turret in world.ents.iter_mut().filter_map(|e| e.fixture.as_mut()?.turret.as_mut()) {
        if turret.team == "forge" {
            turret.damage = TURRET[skill];
            turret.round = format!("turret/forge{skill}");
        }
    }
}

#[cfg(test)]
#[path = "by_skill_tests.rs"]
mod tests;
