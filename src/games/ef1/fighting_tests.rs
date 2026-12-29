//! TC-1 (R-EF-008), TC-1 (R-EF-006): what the game's lists and scripts make of its fighters.
use super::*;

const WEAPONS: &str = "{\nweapontype WP_PHASER\nweaponmodel models/made/phaser.md3\nflashsound sound/made/zap.wav\n}\n{\nweapontype WP_SCAVENGER_RIFLE\nweaponmodel models/made/rifle.md3\n}\n{\nweapontype WP_BORG_ASSIMILATOR\nweaponmodel models/made/arm.md3\n}\n{\nweapontype WP_TRICORDER\n}\n";
fn tables() -> Tables {
    Tables { weapons: super::super::weapons::read_weapons(WEAPONS).0, ..Tables::default() }
}
fn clips(names: &[&str]) -> BTreeMap<String, Clip> {
    let clip = |name: &&str| (name.to_string(), Clip { first: 0, count: 4, looping: false, speed: 10. });
    names.iter().map(clip).collect()
}
fn of(team: &str, kind: &str) -> State {
    State { team: team.into(), kind: kind.into(), ..State::default() }
}

/// C3: the lists, the maps and the scripts write one side in several ways.
#[test]
fn a_side_has_one_name() {
    for (text, name) in [("TEAM_STARFLEET", "starfleet"), ("starfleet", "starfleet"), ("TEAM_FREE", ""), ("8472", "species8472"), ("Klingon", "klingon")] {
        assert_eq!(team(text), name);
    }
}

/// C2: what each class carries, by its side and its map's flags.
#[test]
fn each_class_carries_its_weapon() {
    let cases = [("borg", "borgbig", "NPC_Borg", 0, "borg_assimilator"), ("borg", "borgbig", "NPC_Borg", 4, "borg_weapon"), ("borg", "borgthin", "NPC_Borg", 8, "borg_taser"), ("klingon", "klingon", "NPC_Klingon", 0, "scavenger_rifle"), ("klingon", "klingon", "NPC_Klingon", 1, "klingon_blade"), ("starfleet", "security", "NPC_Starfleet", 0, ""), ("starfleet", "security", "NPC_Starfleet", 2, "compression_rifle"), ("starfleet", "security", "NPC_Starfleet", 4, "phaser")];
    for (side, kind, class, flags, weapon) in cases {
        assert_eq!(carries(&of(side, kind), class, flags), weapon, "{class} {flags}");
    }
}

/// C2: every shot that flies has a flight the shared code finds, and tools harm nobody.
#[test]
fn a_weapon_in_a_characters_hand_does_less() {
    let tables = tables();
    let arm = |name: &str, single| arm(tables.weapons.iter().find(|d| d.name == name).unwrap(), single, &State::default(), 1);
    let phaser = arm("phaser", false).unwrap();
    assert_eq!(phaser.attack, Attack::Ray { damage: 1., chance: 0.5, stray: 0. });
    assert_eq!(phaser.sound, "sound/made/zap.wav");
    let rifle = arm("scavenger_rifle", false).unwrap();
    let Attack::Shot(key) = &rifle.attack else { panic!("{:?}", rifle.attack) };
    assert!(rounds(&tables).iter().any(|(name, round)| name == key && round.direct == 7. && round.means == "scavenger_rifle"));
    assert_eq!((rifle.burst, arm("scavenger_rifle", true).unwrap().burst), ((3, 3), (1, 1)));
    assert_eq!(arm("borg_assimilator", false).unwrap().attack, Attack::Blow { damage: 1. });
    assert!(arm("tricorder", false).is_none());
}

/// C1, C2: the list's figures, and its defaults where it gives none.
#[test]
fn one_sees_and_aims_as_the_list_says() {
    let entry: Entry = [("aim", "5"), ("hfov", "90"), ("reactions", "2")].map(|(k, v)| (k.to_owned(), v.to_owned())).into();
    let borg = fight(&entry, &of("borg", "borgbig"), &clips(&["BOTH_PAIN1", "BOTH_PAIN3"]), 1);
    assert_eq!((borg.across, borg.up, borg.sight, borg.hearing, borg.error), (90., 45., 1024., 1024., 1.));
    assert_eq!((borg.reaction, borg.stance, borg.charges), (0.1, Stance::Chases, false));
    assert_eq!(borg.pains, ["BOTH_PAIN1", "BOTH_PAIN3"]);
    assert_eq!(borg.shield, Some(Shield { after: 10, sound: SHIELD_SOUND.into(), never: vec!["imod".into()] }));
    let crew = fight(&Entry::new(), &of("starfleet", "security"), &clips(&[]), 1);
    assert_eq!((crew.stance, crew.error, crew.shield), (Stance::Quiet, 3., None));
}

/// TC-1 (R-EF-006.C2), C2: a weapon is given and taken away, and used by the clips its holder has.
#[test]
fn a_weapon_is_given_and_taken_away() {
    let mut state = of("klingon", "klingon");
    state.fight = Some(Box::new(fight(&Entry::new(), &state, &clips(&[]), 1)));
    give(&mut state, &weapon_named("WP_SCAVENGER"), false, &tables(), 1);
    practise(&mut state, &clips(&["BOTH_ATTACK2", "BOTH_ATTACK3", "TORSO_WEAPONIDLE1"]));
    let arm = state.fight.as_ref().unwrap().arm.as_ref().unwrap();
    assert_eq!((state.holds.as_str(), arm.clips.as_slice(), arm.ready.as_deref()), ("scavenger_rifle", &["BOTH_ATTACK2".to_owned()][..], Some("TORSO_WEAPONIDLE1")));
    give(&mut state, &weapon_named("WP_NONE"), false, &tables(), 1);
    assert!(state.holds.is_empty() && state.fight.unwrap().arm.is_none());
}

/// C2, C3: what a script's state means depends on the side.
#[test]
fn the_crew_fight_when_they_are_told_to() {
    assert_eq!(stance("BS_DEFAULT", "starfleet"), Some(Stance::Quiet));
    assert_eq!(stance("BS_DEFAULT", "klingon"), Some(Stance::Chases));
    assert_eq!(stance("BS_HUNT_AND_KILL", "starfleet"), Some(Stance::Chases));
    assert_eq!(stance("BS_STAND_AND_SHOOT", "starfleet"), Some(Stance::Stands));
    assert_eq!(stance("BS_REMOVE", "klingon"), None);
}
