//! TC-1 (R-EF-008): a level's fights: who goes for whom, what that starts, and what a save keeps.
use super::super::ibi::made::{say, Block};
use super::tests::{Play, START};
use crate::arena::script::savestate;
use crate::arena::script::fighters;
use macroquad::prelude::vec3;

const LISTS: &[(&str, &str)] = &[
    ("ext_data/npcs.cfg", "borg\n{\n playerteam borg\n enemyteam starfleet\n reactions 1\n}\nsecurity\n{\n playerteam starfleet\n}\n"),
    ("ext_data/weapons.dat", "{\nweapontype WP_BORG_WEAPON\nweaponmodel models/made/arm.md3\n}\n{\nweapontype WP_COMPRESSION_RIFLE\nweaponmodel models/made/rifle.md3\n}\n"),
];
const SCRIPTS: [(&str, &str); 4] = [("anger", "angry"), ("pain", "hurt"), ("death", "dead"), ("shoot", "shoots")];
/// One of the enemy at the start of the level, looking along x, with a script for all that happens.
const BORG: &[(&str, &str)] = &[("classname", "NPC_Borg"), ("npc_type", "borg"), ("npc_targetname", "one"), ("origin", "0 0 24"), ("spawnflags", "4"), ("health", "40"), ("angerscript", "anger"), ("painscript", "pain"), ("deathscript", "death"), ("attackscript", "shoot"), ("npc_target", "end")];
const END: &[(&str, &str)] = &[("classname", "target_counter"), ("targetname", "end"), ("count", "9")];

fn play(name: &str, entities: &[&[(&str, &str)]]) -> Play {
    let scripts: Vec<(&str, Vec<Block>)> = SCRIPTS.iter().map(|(name, says)| (*name, vec![say(29, &[*says])])).collect();
    let mut play = Play::with(name, entities, &scripts, LISTS);
    play.world.player_health = 100.;
    play
}
/// All that was said while everyone fought for some time.
fn fight(play: &mut Play, seconds: f32) -> Vec<String> {
    let mut said = Vec::new();
    for _ in 0..(seconds * 20.).round() as usize {
        fighters::tick(&mut play.world, &mut play.assets, None);
        play.go(0.05);
        said.extend(play.world.centerprint.take().map(|p| p.0));
    }
    said
}
fn of(play: &Play, class: &str) -> usize {
    play.world.ents.iter().position(|e| e.class == class).unwrap()
}
fn health(play: &Play, id: usize) -> f32 {
    play.world.ents[id].figure.as_ref().unwrap().state.health
}

/// C1, C2, C3, C5: it sees the player, is angered, and shoots; one of the player's own does not.
#[test]
fn an_enemy_attacks_the_player_and_the_crew_do_not() {
    for (class, kind, attacks) in [("NPC_Borg", "borg", true), ("NPC_Starfleet", "security", false)] {
        let mut one = BORG.to_vec();
        (one[0].1, one[1].1) = (class, kind);
        let mut play = play(kind, &[START, &one]);
        play.feet = vec3(200., 0., 0.);
        let said = fight(&mut play, 6.);
        assert_eq!((said.contains(&"angry".to_owned()), said.contains(&"shoots".to_owned())), (attacks, attacks), "{said:?}");
        assert_eq!(said.iter().filter(|s| *s == "angry").count(), attacks as usize, "once");
    }
}

/// C4: hurt, then dead: each script once, what it targets, and it stays dead in a saved game.
#[test]
fn what_dies_stays_dead() {
    let entities = [START, BORG, END];
    let mut first = play("dies", &entities);
    let one = of(&first, "NPC_Borg");
    let player = first.world.player;
    first.world.hurt_at(one, 5., Some(player), "bullet", None);
    assert!(fight(&mut first, 0.2).contains(&"hurt".to_owned()));
    assert_eq!(health(&first, one), 35.);
    first.world.hurt_at(one, 50., Some(player), "bullet", None);
    assert!(fight(&mut first, 0.2).contains(&"dead".to_owned()));
    let left = |play: &Play| play.world.ents[play.find("end")].key("count").map(str::to_owned);
    assert_eq!(left(&first).as_deref(), Some("8"));
    let kept = serde_json::to_string(&savestate::capture(&first.world, None, "m", first.feet, 0., 0., Vec::new())).unwrap();
    let mut back = play("dies-back", &entities);
    savestate::apply(&serde_json::from_str(&kept).unwrap(), &mut back.world, None, &mut back.assets);
    let said = fight(&mut back, 1.);
    assert!(said.is_empty(), "{said:?}");
    let e = &back.world.ents[one];
    assert!(e.removed || e.figure.as_ref().is_some_and(|f| f.state.dead));
    assert_eq!(left(&back).as_deref(), Some("8"));
}

/// C3: the crew told to fight shoot the enemy.
#[test]
fn the_crew_beside_the_player_shoot_the_enemy() {
    let guard = &[("classname", "NPC_Starfleet"), ("npc_type", "security"), ("npc_targetname", "guard"), ("origin", "200 0 24"), ("angle", "180"), ("spawnflags", "2")][..];
    let mut play = play("beside", &[START, BORG, guard]);
    play.feet = vec3(0., 5000., 0.);
    let (one, guard) = (of(&play, "NPC_Borg"), of(&play, "NPC_Starfleet"));
    super::super::fighting::set(&mut play.world, guard, "SET_BEHAVIOR_STATE", "BS_STAND_AND_SHOOT", 0.);
    super::super::fighting::set(&mut play.world, guard, "SET_ENEMY", "one", 0.);
    let before = health(&play, one);
    fight(&mut play, 10.);
    assert!(health(&play, one) < before || play.world.ents[one].figure.as_ref().is_some_and(|f| f.state.dead));
}

/// C1: what targets those who are there from the start by their `npc_targetname` rouses them, and one
/// yet to come by itself isn't brought by it. After a load too.
#[test]
fn a_trigger_rouses_those_there_from_the_start() {
    let mut one = BORG.to_vec();
    one.push(("usescript", "anger"));
    let mut later = one.clone();
    later.push(("delay", "50"));
    let entities = [START, &one, &later];
    let mut first = play("roused", &entities);
    first.go(0.1);
    let people = |play: &Play| play.world.ents.iter().filter(|e| e.figure.is_some()).count();
    let said = |play: &mut Play| {
        play.world.centerprint = None;
        play.world.fire_named("one", None);
        play.go(0.1);
        play.world.centerprint.take().map(|p| p.0)
    };
    assert_eq!(said(&mut first).as_deref(), Some("angry"));
    assert_eq!(people(&first), 1);
    let kept = serde_json::to_string(&savestate::capture(&first.world, None, "m", first.feet, 0., 0., Vec::new())).unwrap();
    let mut back = play("roused-back", &entities);
    savestate::apply(&serde_json::from_str(&kept).unwrap(), &mut back.world, None, &mut back.assets);
    assert_eq!(said(&mut back).as_deref(), Some("angry"));
}

/// TC-1 (R-EF-008.C4): each one brought sets off the place's `npc_target` as it falls, which brings
/// the next; as the last comes, the place's `target` goes off, and what the last one sets off is the
/// place's `closetarget`.
#[test]
fn the_last_one_brought_sets_off_the_closetarget() {
    let place = &[("classname", "NPC_Borg"), ("npc_type", "borg"), ("targetname", "more"), ("npc_target", "more"), ("closetarget", "end"), ("target", "came"), ("count", "2"), ("origin", "0 0 24"), ("spawnflags", "32"), ("health", "40")][..];
    let came = &[("classname", "target_counter"), ("targetname", "came"), ("count", "9")][..];
    let mut play = play("last", &[START, place, END, came]);
    play.feet = vec3(0., 5000., 0.);
    play.world.fire_named("more", None);
    let left = |play: &Play| ["came", "end"].map(|name| play.world.ents[play.find(name)].key("count").unwrap().parse::<f32>().unwrap());
    let mut seen = vec![];
    for _ in 0..2 {
        fight(&mut play, 1.);
        seen.push(left(&play));
        let one = play.world.ents.iter().position(|e| !e.removed && e.figure.as_ref().is_some_and(|f| !f.state.dead)).unwrap();
        let player = play.world.player;
        play.world.hurt_at(one, 90., Some(player), "bullet", None);
    }
    fight(&mut play, 1.);
    seen.push(left(&play));
    assert_eq!(seen, [[9., 9.], [8., 9.], [8., 8.]]);
}
