//! How the game's characters fight: which weapon each class carries, what a weapon does in their
//! hands (less than in the player's), how far they see and hear, and what level scripts set of it.
//! The fighting itself is the shared code's (`fighters`).
//!
//! The figures were read from the game's program without running it; what is assumed says so. Those
//! that differ by the skill the player chose are `by_skill`'s.
use super::by_skill::{self, SKILLS};
use super::people::Entry;
use super::weapons::{Def, Tables, WEAPONS_FILE};
use crate::arena::script::arsenal::Round;
use crate::arena::script::cover::Cover;
use crate::arena::script::fighters::{self, hostile, Arm, Attack, Fight, Shield, Stance, Told};
use crate::arena::script::figures::State;
use crate::arena::script::world::{Ent, World};
use crate::parts::Clip;
use macroquad::prelude::Vec3;
use std::collections::BTreeMap;

/// The player's side, and the side of those who adapt to weapons.
pub const PLAYERS: &str = "starfleet";
const ADAPTS: &str = "borg";
/// A map's flag on a character: its rifle fires single shots.
pub const SINGLE: u32 = 2;
/// Borg take this many hits from one of the player's weapons, all of them together, and then no more.
const ADAPTED_AFTER: u32 = 10;
const SHIELD_SOUND: &str = "sound/enemies/borg/borgshield.wav";
/// The weapon made to defeat them. Every other one counts its hits on them (efgamex86.dll `0x20083ba0`,
/// called for each kind of shot with the weapon's number); nothing calls it for this one, number 3.
const NEVER_LEARNT: &str = "imod";
/// How far one sees and hears unless its entry says, and how much noise it takes to be sure.
const SENSES: f32 = 1024.;
const VIGILANCE: f32 = 0.1;

fn shield() -> Shield {
    Shield { after: ADAPTED_AFTER, sound: SHIELD_SOUND.into(), never: vec![NEVER_LEARNT.into()] }
}

/// A side as the lists name it, from what a script or a map calls it.
pub fn team(name: &str) -> String {
    let name = name.trim().to_ascii_lowercase();
    match name.strip_prefix("team_").unwrap_or(&name) {
        "free" | "null" | "none" | "disguise" => "",
        "bots" | "dreadnaught" => "dreadnought",
        "8472" => "species8472",
        other => other,
    }
    .to_owned()
}

/// What a character carries, by the file's names in small letters: from its side, its kind and the
/// flags its map gives it. Nothing is an empty name.
pub fn carries(state: &State, class: &str, flags: u32) -> &'static str {
    let has = |flag: u32| flags & flag != 0;
    let class = class.to_ascii_lowercase();
    let class = class.trim_start_matches("npc_");
    match state.team.to_ascii_lowercase().as_str() {
        PLAYERS if has(8) => "tricorder",
        PLAYERS if has(2) => "compression_rifle",
        PLAYERS if has(4) => "phaser",
        PLAYERS if matches!(state.kind.as_str(), "buster" | "proton") => "proton_gun",
        "borg" if has(4) => "borg_weapon",
        "borg" if has(8) => "borg_taser",
        "borg" if has(16) => "borg_drill",
        "borg" => "borg_assimilator",
        "parasite" => "parasite",
        "scavengers" | "malon" => "scavenger_rifle",
        "klingon" if has(1) => "klingon_blade",
        "klingon" => "scavenger_rifle",
        "hirogen" if state.kind == "hirogenalpha" => "tetrion_disruptor",
        "hirogen" if state.kind == "satan" => "borg_taser",
        "hirogen" if has(1) => "klingon_blade",
        "hirogen" => "scavenger_rifle",
        "imperial" if class == "desperado" || state.kind.starts_with("desperado") => "desperado",
        "imperial" if class == "paladin" || state.kind.starts_with("paladin") => "paladin",
        "imperial" if class.starts_with("chaotica") || state.kind.starts_with("chaotica") => "chaotica_guard_gun",
        "imperial" if has(1) => "imperial_blade",
        "imperial" => "scavenger_rifle",
        "stasis" if has(2) => "stasis_attack",
        "stasis" | "species8472" => "melee",
        "dreadnought" => match class {
            "warriorbot" => "melee",
            "hunterseeker" => "bot_rocket",
            "scoutbot" => "bot_welder",
            _ => "",
        },
        "forge" => match class {
            "harvester" | "biohulk" => "melee",
            "avatar" => "forge_psych",
            "reaver" => "forge_proj",
            _ => "",
        },
        _ => "",
    }
}

/// A weapon by the name a script gives it.
pub fn weapon_named(text: &str) -> String {
    let name = text.trim().to_ascii_lowercase();
    match name.strip_prefix("wp_").unwrap_or(&name) {
        "none" | "drop" | "null" => "",
        "prifle" => "compression_rifle",
        "scavenger" => "scavenger_rifle",
        "borg" => "borg_weapon",
        "borghand" => "borg_assimilator",
        "borgdrill" => "borg_drill",
        "borgtaser" => "borg_taser",
        "grenade" => "grenade_launcher",
        "tetrion" => "tetrion_disruptor",
        "quantum" => "quantum_burst",
        "botwelder" => "bot_welder",
        "botrocket" => "bot_rocket",
        "chaosgun" => "chaotica_guard_gun",
        "forgeproj" => "forge_proj",
        "forgepsych" => "forge_psych",
        "bluehypo" => "blue_hypo",
        "redhypo" => "red_hypo",
        "voyhypo" => "voyager_hypo",
        "dktahg" => "klingon_blade",
        "imperial" => "imperial_blade",
        "proton" => "proton_gun",
        other => other,
    }
    .to_owned()
}

/// What a character's shot flies as, if it flies; what differs by skill is the middle one's.
fn round(name: &str) -> Option<Round> {
    let straight = |speed, direct| Round { speed, direct, life: Some(10.), ..Round::default() };
    let bursts = |round, splash, radius| Round { splash, radius, ..round };
    Some(match name {
        "scavenger_rifle" | "chaotica_guard_gun" => straight(1500., 7.),
        "borg_weapon" => straight(500., 10.),
        "parasite" => bursts(Round { gravity: 1., lift: Vec3::Z * 200., ..straight(500., 6.) }, 4., 72.),
        "stasis_attack" => straight(450., 5.),
        "forge_proj" => bursts(straight(750., 10.), 8., 64.),
        "forge_psych" => bursts(straight(800., 12.), 5., 32.),
        // It goes for whom its shooter fights, and can be shot down. How sharply it turns and the box
        // to hit are assumed.
        "bot_rocket" => Round { pursues: Some(0.1), health: 10., size: (Vec3::splat(-6.), Vec3::splat(6.)), ..bursts(straight(325., 10.), 8., 64.) },
        "bot_welder" => straight(650., 8.),
        "paladin" => straight(700., 8.),
        // In the hands of the crew: not found, assumed.
        "stasis" => straight(1200., 10.),
        "tetrion_disruptor" => straight(1500., 8.),
        "grenade_launcher" => bursts(Round { gravity: 1., lift: Vec3::Z * 120., ..straight(900., 20.) }, 20., 128.),
        "quantum_burst" => bursts(straight(900., 25.), 15., 128.),
        _ => return None,
    })
}
/// The middle skill's key is what games saved before there were three know.
fn round_key(name: &str, skill: usize) -> String {
    let which = ["-easy", "", "-hard"][skill];
    format!("{WEAPONS_FILE}#{name}/foe{which}")
}
/// The flights of what characters shoot at each skill, each by its key.
pub fn rounds(tables: &Tables) -> Vec<(String, Round)> {
    let named = |def: &Def, skill| {
        let round = round(&def.name)?;
        let (direct, speed) = (by_skill::harm(&def.name, &State::default(), skill).unwrap_or(round.direct), by_skill::speed(&def.name, skill).unwrap_or(round.speed));
        Some((round_key(&def.name, skill), Round { direct, speed, means: def.name.clone(), hit_sound: def.shots[0].hit_sound.clone(), ..round }))
    };
    tables.weapons.iter().flat_map(|def| (0..SKILLS).filter_map(move |skill| named(def, skill))).collect()
}

/// What a weapon is in a character's hands at a skill: none for what harms nobody.
pub fn arm(def: &Def, single: bool, who: &State, skill: usize) -> Option<Arm> {
    let name = def.name.as_str();
    let ray = |damage, chance| Attack::Ray { damage, chance, stray: 0. };
    let harm = |or| by_skill::harm(name, who, skill).unwrap_or(or);
    let attack = match name {
        _ if round(name).is_some() => Attack::Shot(round_key(name, skill)),
        "phaser" => ray(1., 0.5),
        "compression_rifle" => ray(12., 1.),
        "borg_taser" => ray(5., 1.),
        "borg_assimilator" | "borg_drill" => Attack::Blow { damage: harm(1.) },
        "desperado" => ray(harm(6.), 1.),
        // Assumed.
        "imod" => ray(12., 1.),
        "dreadnought" => ray(5., 1.),
        "proton_gun" => ray(20., 1.),
        "melee" | "klingon_blade" | "imperial_blade" => Attack::Blow { damage: harm(3.) },
        _ => return None,
    };
    let blow = matches!(attack, Attack::Blow { .. });
    // Shots in one go, and the seconds after them.
    let (burst, pause) = match name {
        "phaser" => ((5, 20), 2.),
        "tricorder" => ((5, 30), 1.),
        "imod" => ((1, 1), 3.),
        "scavenger_rifle" | "chaotica_guard_gun" if single => ((1, 1), 1.5),
        "scavenger_rifle" | "chaotica_guard_gun" => ((3, 3), 1.),
        "borg_taser" => ((1, 7), 2.),
        "borg_assimilator" | "borg_drill" => ((1, 1), 5.),
        "stasis" | "stasis_attack" | "borg_weapon" | "desperado" | "paladin" => ((1, 1), 2.),
        // Assumed, for so heavy a weapon.
        "grenade_launcher" | "quantum_burst" => ((1, 1), 3.),
        _ => ((1, 1), 1.),
    };
    let pause = by_skill::pause(name, single, skill).unwrap_or(pause);
    let range = match name {
        "borg_assimilator" | "borg_drill" => 72.,
        "borg_taser" => 256.,
        "forge_psych" | "parasite" => 512.,
        _ if blow => 64.,
        _ => SENSES,
    };
    let sound = match name {
        "melee" => "sound/enemies/harvester/stab1.wav".to_owned(),
        _ => def.shots[0].flash_sound.clone(),
    };
    Some(Arm { name: name.to_owned(), attack, range, burst, between: 0.1, pause, sound, clips: Vec::new(), ready: None })
}
/// Give what is in someone's hand the clips it is used with, from those its body has. Which clip
/// goes with which weapon is assumed: the first there is.
pub fn practise(state: &mut State, clips: &BTreeMap<String, Clip>) {
    let steady = state.team != ADAPTS;
    let Some(arm) = state.fight.as_mut().and_then(|f| f.arm.as_mut()) else { return };
    let blow = matches!(arm.attack, Attack::Blow { .. });
    let some = |stems: [&str; 2]| {
        let of = |stem: &str| (1..=5).map(|n| format!("{stem}{n}")).filter(|c| clips.contains_key(c)).collect::<Vec<_>>();
        stems.into_iter().map(of).find(|c| !c.is_empty()).unwrap_or_default()
    };
    arm.clips = some(if blow { ["BOTH_MELEE", "BOTH_ATTACK"] } else { ["BOTH_ATTACK", "BOTH_MELEE"] });
    if !blow {
        arm.clips.truncate(1);
    }
    arm.ready = some(["TORSO_WEAPONREADY", "TORSO_WEAPONIDLE"]).into_iter().next().filter(|_| !blow && steady);
}

/// How someone of the list fights, before a script says otherwise.
pub fn fight(entry: &Entry, state: &State, clips: &BTreeMap<String, Clip>, skill: usize) -> Fight {
    let figure = |key: &str, or: f32| entry.get(key).and_then(|v| v.split_whitespace().next()?.parse::<f32>().ok()).filter(|n| n.is_finite()).unwrap_or(or);
    let pains = (1..=3).map(|n| format!("BOTH_PAIN{n}")).filter(|c| clips.contains_key(c)).collect();
    Fight {
        sight: figure("visrange", SENSES),
        across: figure("hfov", 75.),
        up: figure("vfov", 45.),
        hearing: figure("earshot", SENSES),
        vigilance: figure("vigilance", VIGILANCE),
        reaction: figure("reactions", 3.) * 0.05,
        error: error(figure("aim", 3.)),
        aggression: figure("aggression", 3.),
        stance: stance("", &state.team).unwrap_or_default(),
        // The Borg never hurry (assumed).
        charges: state.team != ADAPTS,
        pains,
        winces: Some(by_skill::winces(state, skill)),
        turns: by_skill::turns(skill),
        cover: covers(state).then(|| Cover::among("point_combat")),
        shield: (state.team == ADAPTS).then(shield),
        ..Fight::default()
    }
}
/// Whether one uses a map's combat points (efgamex86.dll `0x20052850`, which these sides' fights
/// come to; the Hirogen's leader and the robot of the holodeck have ways of their own).
fn covers(state: &State) -> bool {
    matches!(state.team.as_str(), "scavengers" | "klingon" | "malon" | "hirogen" | "imperial") && !matches!(state.kind.as_str(), "hirogenalpha" | "satan")
}
/// How many degrees off one of this aim (1 to 5) may be.
fn error(aim: f32) -> f32 {
    (6. - aim).clamp(0., 6.)
}

/// What one does of its own accord in a state scripts put it in; none for a state that says nothing
/// of it. The crew look for a fight only when told to (assumed, as is which state is which).
fn stance(behaviour: &str, team: &str) -> Option<Stance> {
    let crew = team == PLAYERS || team.is_empty();
    Some(match behaviour.trim().to_ascii_uppercase().trim_start_matches("BS_") {
        "" | "DEFAULT" | "ROAM" | "WANDER" if !crew => Stance::Chases,
        "" | "DEFAULT" | "IDLE" if crew => Stance::Quiet,
        "PATROL" | "HUNT_AND_KILL" | "RUN_AND_SHOOT" | "SEARCH" | "ADVANCE_FIGHT" => Stance::Chases,
        "IDLE" | "STAND_GUARD" | "STAND_AND_SHOOT" | "SHOOT" | "SNIPER" | "POINT_AND_SHOOT" | "FACE_ENEMY" | "AIM" => Stance::Stands,
        "WALK" | "RUN" | "WAIT" | "FACE" | "FACE_LEADER" | "MOVE" | "NOCLIP" | "SLEEP" | "FORMATION" | "FOLLOW_LEADER" | "CINEMATIC" | "JUMP" | "FLY" => Stance::Quiet,
        _ => return None,
    })
}

/// Put a weapon in someone's hand, or take away what is there.
pub fn give(state: &mut State, name: &str, single: bool, tables: &Tables, skill: usize) {
    let def = tables.weapons.iter().find(|d| d.name == name);
    let arm = def.and_then(|def| arm(def, single, state, skill));
    state.holds = def.map(|d| d.name.clone()).unwrap_or_default();
    if let Some(fight) = &mut state.fight {
        // Those with a stinging weapon hold it steadily.
        if name == "borg_taser" {
            fight.error = error(5.);
        }
        fight.arm = arm;
        fight.mind.disarm();
    }
}

/// The player's side, kept for the shared code on the player's entity.
pub fn enlist(world: &mut World) {
    let player = world.player;
    if world.ents[player].key(fighters::PLAYER_TEAM).is_none() {
        world.ents[player].put_key(fighters::PLAYER_TEAM, PLAYERS);
    }
}
/// A script set anew is there to be started again.
pub fn waits(world: &mut World, id: usize, key: &str) {
    let what = match key {
        "SET_AWAKESCRIPT" => Told::Woken,
        "SET_ANGERSCRIPT" => Told::Angered,
        "SET_ATTACKSCRIPT" => Told::Attacks,
        _ => return,
    };
    if let Some(fight) = world.ents[id].figure.as_mut().and_then(|f| f.state.fight.as_mut()) {
        fight.mind.tell_again(what);
    }
}
/// What a script says of the player in a fight. False if it is something else.
pub fn set_player(world: &mut World, key: &str, text: &str) -> bool {
    let player = &mut world.ents[world.player];
    match key {
        "SET_PLAYER_TEAM" => player.put_key(fighters::PLAYER_TEAM, &team(text)),
        "SET_ENEMY_TEAM" => player.put_key(fighters::PLAYER_AGAINST, &team(text)),
        "SET_NOTARGET" if yes(text) => player.put_key(fighters::PLAYER_UNSEEN, "1"),
        "SET_NOTARGET" => player.drop_key(fighters::PLAYER_UNSEEN),
        _ => return false,
    }
    true
}
/// Whether scripts call it by this name.
fn called(e: &Ent, name: &str) -> bool {
    !e.removed && (e.name.eq_ignore_ascii_case(name) || ["script_targetname", "npc_targetname"].iter().any(|key| e.key(key).is_some_and(|own| own.eq_ignore_ascii_case(name))))
}
fn yes(text: &str) -> bool {
    matches!(text.trim().to_ascii_lowercase().as_str(), "true" | "1")
}

/// What a script says of how a character fights. False if it is something else.
pub fn set(world: &mut World, id: usize, key: &str, text: &str, number: f32) -> bool {
    let now = world.time;
    let enemy = match text.trim().to_ascii_lowercase().as_str() {
        _ if key != "SET_ENEMY" => None,
        "" | "null" | "none" => None,
        "player" | "munro" => Some(world.player),
        name => match (0..world.ents.len()).find(|&at| at != id && called(&world.ents[at], name) && world.ents[at].figure.as_ref().is_some_and(|f| !f.state.dead)) {
            Some(at) => Some(at),
            None => return true,
        },
    };
    let theirs = enemy.map(|at| match &world.ents[at].figure {
        Some(figure) => (figure.state.team.clone(), figure.state.enemy_team.clone()),
        None => (world.ents[at].key(fighters::PLAYER_TEAM).unwrap_or_default().to_owned(), world.ents[at].key(fighters::PLAYER_AGAINST).unwrap_or_default().to_owned()),
    });
    let (tables, skill) = (super::weapons::tables(world), super::skill::of(world));
    let flags = world.ents[id].key("spawnflags").and_then(|v| v.trim().parse::<f32>().ok()).unwrap_or(0.) as u32;
    let Some(figure) = &mut world.ents[id].figure else { return false };
    let state = &mut figure.state;
    if key == "SET_WEAPON" {
        if let Some(tables) = tables {
            give(state, &weapon_named(text), flags & SINGLE != 0, &tables, skill);
        }
        figure.body = None;
        return true;
    }
    let mine = (state.team.clone(), state.enemy_team.clone());
    let Some(fight) = &mut state.fight else { return false };
    let yes = yes(text);
    match key {
        "SET_BEHAVIOR_STATE" => match stance(text, &mine.0) {
            Some(stance) => fight.stance = stance,
            None => return false,
        },
        "SET_ENEMY" => {
            // Someone it wouldn't fight by itself, it keeps to as told (assumed).
            if let Some((team, against)) = &theirs {
                fight.locked |= !hostile((&mine.0, &mine.1), (team, against));
            }
            fight.mind.tell_again(Told::Angered);
            fight.mind.take(enemy, now);
        }
        "SET_LOCKED_ENEMY" => fight.locked = yes,
        "SET_IGNOREENEMIES" => fight.ignores_enemies = yes,
        "SET_IGNOREPAIN" => fight.ignores_pain = yes,
        "SET_DONTSHOOT" | "SET_DONTFIRE" => fight.holds_fire = yes,
        "SET_UNDYING" => fight.undying = yes,
        "SET_INVINCIBLE" => fight.invincible = yes,
        "SET_NOTARGET" => fight.unseen = yes,
        "SET_VFOV" => fight.up = number,
        "SET_HFOV" => fight.across = number,
        "SET_VISRANGE" => fight.sight = number,
        "SET_EARSHOT" => fight.hearing = number,
        "SET_VIGILANCE" => fight.vigilance = number,
        "SET_AIM" => fight.error = error(number),
        "SET_AGGRESSION" => fight.aggression = number,
        "SET_SHOOTDIST" | "SET_SHOT_SPACING" => {
            if let Some(arm) = fight.arm.as_mut().filter(|_| number > 0.) {
                match key {
                    "SET_SHOOTDIST" => arm.range = number,
                    _ => arm.pause = number / 1000.,
                }
            }
        }
        "ADAPTED" => fight.shield = yes.then(shield),
        _ => return false,
    }
    true
}

#[cfg(test)]
#[path = "fighting_tests.rs"]
mod tests;
