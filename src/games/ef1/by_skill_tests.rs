//! TC-3 (R-EF-008): the figures of the lowest, the middle and the highest skill.
use super::super::fighting::{arm, rounds};
use super::super::weapons::{read_weapons, Tables};
use super::*;
use crate::arena::script::fighters::Attack;
use crate::arena::script::world::Ent;

const WEAPONS: [&str; 10] = ["SCAVENGER_RIFLE", "CHAOTICA_GUARD_GUN", "BOT_WELDER", "BOT_ROCKET", "PALADIN", "DESPERADO", "KLINGON_BLADE", "BORG_ASSIMILATOR", "MELEE", "BORG_WEAPON"];
fn tables() -> Tables {
    let text: String = WEAPONS.iter().map(|w| format!("{{\nweapontype WP_{w}\nweaponmodel models/made/{w}.md3\n}}\n")).collect();
    Tables { weapons: read_weapons(&text).0, ..Tables::default() }
}
fn of(team: &str, kind: &str) -> State {
    State { team: team.into(), kind: kind.into(), ..State::default() }
}

/// C7: what a shot or a blow does, how fast it flies and how long until the next.
#[test]
fn weapons_do_more_at_a_higher_skill() {
    let tables = tables();
    let rounds = rounds(&tables);
    let cases: &[(&str, State, [f32; 3], Option<[f32; 3]>, [f32; 3])] = &[
        ("scavenger_rifle", of("klingon", "klingon"), [3., 7., 9.], Some([1500.; 3]), [1.5, 1., 0.5]),
        ("chaotica_guard_gun", of("imperial", "chaoticaguard"), [3., 7., 9.], Some([1500.; 3]), [1.5, 1., 0.5]),
        ("bot_welder", of("dreadnought", "scoutbot"), [4., 8., 10.], Some([500., 650., 800.]), [2., 1.5, 1.]),
        ("bot_rocket", of("dreadnought", "hunterseeker"), [10.; 3], Some([250., 325., 400.]), [1.; 3]),
        ("paladin", of("imperial", "paladin"), [4., 8., 12.], Some([700.; 3]), [2.; 3]),
        ("desperado", of("imperial", "desperado"), [3., 6., 9.], None, [2.; 3]),
        ("klingon_blade", of("klingon", "klingon"), [1., 3., 5.], None, [1.; 3]),
        ("borg_assimilator", of("borg", "borgbig"), [1., 1., 5.], None, [5.; 3]),
        ("borg_weapon", of("borg", "borgbig"), [10.; 3], Some([500.; 3]), [2.; 3]),
        ("melee", of("species8472", "species8472"), [7., 10., 14.], None, [1.; 3]),
        ("melee", of("dreadnought", "warriorbot"), [10., 30., 50.], None, [1.; 3]),
        ("melee", of("forge", "harvester"), [1., 3., 5.], None, [1.; 3]),
    ];
    for (name, who, harm, speed, pause) in cases {
        let def = tables.weapons.iter().find(|d| d.name == *name).unwrap();
        for skill in 0..SKILLS {
            let arm = arm(def, false, who, skill).unwrap();
            let (does, flies) = match &arm.attack {
                Attack::Ray { damage, .. } | Attack::Blow { damage } => (*damage, None),
                Attack::Shot(key) => {
                    let round = &rounds.iter().find(|(name, _)| name == key).unwrap().1;
                    (round.direct, Some(round.speed))
                }
            };
            assert_eq!((does, flies, arm.pause), (harm[skill], speed.map(|s| s[skill]), pause[skill]), "{name} at {skill}");
        }
    }
    let rifle = tables.weapons.iter().find(|d| d.name == "scavenger_rifle").unwrap();
    assert!((0..SKILLS).all(|skill| arm(rifle, true, &cases[0].1, skill).unwrap().pause == 1.5), "one shot at a time");
}

/// C7: pain stops them less at a higher skill, and they turn on the player and run more.
#[test]
fn characters_are_bolder_at_a_higher_skill() {
    let winces = |team, kind| [0, 1, 2].map(|skill| winces(&of(team, kind), skill)).map(|w| (w.small, w.big));
    assert_eq!(winces("klingon", "klingon"), [(0.75, 1.), (0.35, 1.), (0.05, 1.)]);
    assert_eq!(winces("starfleet", "security"), [(0.25, 1.); 3]);
    assert_eq!(winces("hirogen", "hirogen"), [(1., 1.); 3]);
    assert_eq!(winces("dreadnought", "scoutbot"), [(0., 0.375), (0., 0.175), (0., 0.025)]);
    assert_eq!(winces("dreadnought", "warriorbot")[1], (0.35, 1.));
    assert_eq!(winces("forge", "reaver"), [(0., 0.); 3]);
    assert_eq!([0, 1, 2].map(turns), [0.1, 0.5, 1.]);
    let hurry = |team, kind| [0, 1, 2].map(|skill| hurry(&of(team, kind), skill));
    assert_eq!(hurry("borg", "borgbig"), [0., 25., 50.]);
    assert_eq!(hurry("stasis", "stasis"), [0., 20., 40.]);
    assert_eq!(hurry("klingon", "klingon"), [0.; 3]);
}

/// C7: the Forge's turrets, and not the dreadnought's.
#[test]
fn the_forges_turrets_do_more_at_a_higher_skill() {
    let mut harm = Vec::new();
    for skill in 0..SKILLS {
        let mut world = World::default();
        world.set_skill(skill as f32);
        let turrets = ["2", "0"].map(|flags| {
            let keys = [("classname", "misc_turret"), ("spawnflags", flags)].map(|(k, v)| (k.to_owned(), v.to_owned())).into();
            let mut e = Ent::default();
            e.fit(super::super::turrets::fixture(&keys));
            world.add_named(e)
        });
        arm_turrets(&mut world);
        harm.push(turrets.map(|id| world.ents[id].fixture.as_ref().unwrap().turret.as_ref().unwrap().damage));
    }
    assert_eq!(harm, [[2., 5.], [5., 5.], [8., 5.]]);
}
