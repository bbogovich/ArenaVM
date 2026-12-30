//! TC-3 (R-EF-007): a level script's `SET_ARMOR` and `SET_WEAPON` for the player.
use super::*;
use crate::games::ef1::{weapons, RULES};

const WEAPONS: &str = "{\nweapontype WP_PHASER\nammotype 3\n}\n{\nweapontype WP_COMPRESSION_RIFLE\nammotype 1\n}\n{\nweapontype WP_STASIS\nammotype 2\n}\n\
{\nAMMOTYPE AMMO_NONE\nAMMOMAX 0\n}\n{\nAMMO AMMO_STARFLEET\nAMMOMAX 300\n}\n{\nAMMO AMMO_ALIEN\nAMMOMAX 250\n}\n{\nAMMO AMMO_PHASER\nAMMOMAX 100\n}\n";

fn world() -> World {
    let mut w = World::default();
    w.rules = &RULES;
    let (defs, ammo_max) = weapons::read_weapons(WEAPONS);
    weapons::equip(&mut w, weapons::Tables { weapons: defs, ammo_max, items: Vec::new() });
    w
}
fn say(w: &mut World, key: &str, value: &str) -> bool {
    set(w, key, &Value::Text(value.into()))
}
fn out(w: &World) -> Option<&str> {
    w.arsenal.weapon().filter(|_| !w.arsenal.holstered).map(|g| g.name.as_str())
}

#[test]
fn a_weapon_named_is_given_filled_and_taken_out() {
    let mut w = world();
    assert!(say(&mut w, "SET_WEAPON", "WP_STASIS"));
    assert_eq!((out(&w), held(&w, 2)), (Some("stasis"), 250));
    assert!(say(&mut w, "SET_WEAPON", "WP_PHASER"));
    assert_eq!((out(&w), w.arsenal.weapons.len(), held(&w, 3)), (Some("phaser"), 2, 100));
    // One already carried only comes out, filled again.
    w.arsenal.ammo.insert("alien".into(), 10);
    assert!(say(&mut w, "SET_WEAPON", "wp_stasis"));
    assert_eq!((out(&w), w.arsenal.weapons.len(), held(&w, 2)), (Some("stasis"), 2, 250));
}

#[test]
fn none_and_drop_empty_the_hands_and_keep_what_is_carried() {
    for word in ["WP_NONE", "drop"] {
        let mut w = world();
        say(&mut w, "SET_WEAPON", "WP_PHASER");
        assert!(say(&mut w, "SET_WEAPON", word));
        assert_eq!((out(&w), w.arsenal.weapons.len()), (None, 1), "{word}");
        w.arsenal.select("phaser");
        assert_eq!(out(&w), Some("phaser"), "choosing one raises the hands again");
    }
}

#[test]
fn a_weapon_there_is_no_table_for_is_said_not_done() {
    let mut w = world();
    say(&mut w, "SET_WEAPON", "WP_PHASER");
    assert!(!say(&mut w, "SET_WEAPON", "WP_PROTON_GUN"));
    assert_eq!(out(&w), None, "and leaves the hands empty, as the program does");
}

#[test]
fn armour_is_set() {
    let mut w = world();
    assert!(set(&mut w, "SET_ARMOR", &Value::Number(200.)));
    assert_eq!(w.arsenal.armor, 100., "no more than the player may have");
    (w.skill, w.handicap) = (0., 200.);
    assert!(set(&mut w, "SET_ARMOR", &Value::Number(200.)));
    assert_eq!(w.arsenal.armor, 200., "which is more on the easiest choice");
    assert!(say(&mut w, "SET_ARMOR", "0"));
    assert_eq!(w.arsenal.armor, 0.);
    assert!(!say(&mut w, "SET_HEALTH", "5"));
}
