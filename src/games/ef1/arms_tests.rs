//! TC-1 (R-EF-007): weapons and items from made-up tables, and a census of the real ones.
use super::*;
use crate::arena::script::arms::{Arms, Refill, Stock};
use crate::arena::script::fixtures::Version;
use crate::arena::script::world::Ent;
use crate::games::ef1::{display, ARMS, RULES};

const WEAPONS: &str = "// a comment { with a brace\n{\nWEAPONTYPE WP_NONE\n}\n\
{\nweapontype\tWP_PHASER // first\nweaponclass weapon_phaser\nweaponIcon icons/p\nfiringsound Sound/hum.wav\nflashsound sound/zap.wav\nstopsound sound/stop.wav\nammotype 3\nenergypershot 1\nfiretime 100\nrange 8192\naltenergypershot 3\naltfiretime 100\naltrange 8192\n}\n\
{\nweapontype WP_COMPRESSION_RIFLE\nweaponIcon icons/r\nflashsound sound/bang.wav\nammotype 1\nenergypershot 2\nfiretime 100\nfiretime 400\nrange 8192\naltenergypershot 40\naltfiretime 1000\naltrange 8192\n}\n\
{\nweapontype WP_SCAVENGER_RIFLE\nammotype 2\nenergypershot 2\nfiretime 100\nmissileHitSound sound/hit.wav\naltenergypershot 8\naltfiretime 700\n}\n\
{\nweapontype WP_STASIS\nammotype 2\nenergypershot 6\nfiretime 750\naltenergypershot 10\naltfiretime 900\naltrange 8192\n}\n\
{\nAMMOTYPE AMMO_NONE\nAMMOMAX 0\n}\n{\nAMMO AMMO_STARFLEET\nAMMOMAX 300\n}\n{\nAMMO AMMO_ALIEN\nAMMOMAX 300\n}\n{\nAMMO AMMO_PHASER\nAMMOMAX 100\n}\n";
const ITEMS: &str = "{\nclassname weapon_scavenger_rifle\ncount 50\npickupname \"A Rifle\"\ntag WP_SCAVENGER_RIFLE\n}\n{\nclassname weapon_Stasis\ncount 50\ntag WP_STASIS\npickupsound sound/other.wav\n}\n{\nclassname ammo_crystal\ncount 100\ntag AMMO_ALIEN\n}\n";

fn made_up() -> Tables {
    let (weapons, ammo_max) = read_weapons(WEAPONS);
    Tables { weapons, ammo_max, items: items::read_items(ITEMS) }
}
fn named(w: &mut World, name: &str, class: &str, at: Vec3) -> usize {
    let mut e = Ent::default();
    (e.name, e.class, e.origin) = (name.into(), class.into(), at);
    w.add_named(e)
}
/// A world with the player in it, looking along x, with both starting weapons.
fn world() -> (World, Assets) {
    let mut w = World::default();
    (w.rules, w.player_health) = (&RULES, 100.);
    w.player = named(&mut w, "player", "player", Vec3::ZERO);
    (w.arsenal.eye, w.arsenal.forward, w.time) = (vec3(0., 0., 52.), Vec3::X, 10.);
    equip(&mut w, made_up());
    let mut assets = Assets::fixture();
    outfit(&mut w, &mut assets);
    (w, assets)
}
fn place(w: &mut World, class: &str, at: Vec3, keys: &str) -> usize {
    let id = named(w, "", class, at);
    w.ents[id].triggerable = true;
    for (k, v) in keys.split(';').filter_map(|p| p.split_once('=')) {
        w.ents[id].keys.insert(k.into(), v.into());
    }
    id
}
fn step(w: &mut World, assets: &mut Assets, using: bool, dt: f32) {
    let Arms { tick, .. } = ARMS;
    tick(w, assets, &Moment { feet: Vec3::ZERO, using, dt });
    w.time += dt;
}

#[test]
fn the_weapons_file_is_read() {
    let t = made_up();
    assert_eq!(t.weapons.iter().map(|d| d.name.as_str()).collect::<Vec<_>>(), ["none", "phaser", "compression_rifle", "scavenger_rifle", "stasis"]);
    assert_eq!(t.ammo_max, [0, 300, 300, 100]);
    let phaser = &t.weapons[1];
    assert_eq!((phaser.ammo, phaser.shots[0].cost, phaser.shots[1].cost, phaser.shots[0].ms), (3, 1, 3, 100.));
    assert_eq!((phaser.shots[0].loop_sound.as_str(), phaser.stop_sound.as_str()), ("sound/hum.wav", "sound/stop.wav"));
    assert_eq!(t.weapons[2].shots[0].ms, 400., "the last of two stands");
}

#[test]
fn the_items_file_is_read() {
    let t = made_up();
    assert_eq!(t.items.len(), 3);
    assert_eq!(t.items[0].kind, items::Kind::Weapon("scavenger_rifle".into()));
    assert_eq!((t.items[1].class.as_str(), t.items[1].sound.as_str()), ("weapon_stasis", "sound/other.wav"));
    assert_eq!((&t.items[2].kind, t.items[2].count), (&items::Kind::Ammo(2), 100));
}

#[test]
fn a_shot_costs_and_takes_as_long_as_the_file_says() {
    let (mut w, mut a) = world();
    step(&mut w, &mut a, false, 0.016);
    w.arsenal.select("compression_rifle");
    step(&mut w, &mut a, false, 1.);
    assert_eq!((held(&w, 1), w.arsenal.weapon().unwrap().name.as_str()), (100, "compression_rifle"));
    // Two seconds of the trigger at 60 frames a second: a shot at once and then every 0.4 s.
    for _ in 0..120 {
        fire(&mut w, &mut a, None, 0);
        step(&mut w, &mut a, false, 1. / 60.);
    }
    assert_eq!((w.arsenal.shots, held(&w, 1)), (5, 90));
    step(&mut w, &mut a, false, 1.);
    fire(&mut w, &mut a, None, 1);
    assert_eq!(held(&w, 1), 50);
    assert_eq!(w.events.iter().filter(|e| matches!(e, Event::Sound(s, _) if s == "sound/bang.wav")).count(), 5);
}

#[test]
fn a_hit_takes_health() {
    let (mut w, mut a) = world();
    let rig = Rc::new(crate::arena::actors::rig::Rig::fixture(&[("idle", 4)]));
    let foe = named(&mut w, "foe", "actor", vec3(100., 0., 0.));
    w.ents[foe].solid = true;
    crate::arena::script::acting::give_body(&mut w, &mut a, foe, rig, 1., None);
    w.ents[foe].actor.as_mut().unwrap().health = 100.;
    step(&mut w, &mut a, false, 0.016);
    fire(&mut w, &mut a, None, 0);
    assert_eq!(w.ents[foe].actor.as_ref().unwrap().health, 75., "the rifle's 25");
}

#[test]
fn a_loop_goes_on_while_the_trigger_is_held() {
    let (mut w, mut a) = world();
    w.arsenal.select("phaser");
    step(&mut w, &mut a, false, 0.5);
    fire(&mut w, &mut a, None, 0);
    step(&mut w, &mut a, false, 0.016);
    assert_eq!(w.clip_loops.get(&w.player).map(String::as_str), Some("sound/hum.wav"));
    step(&mut w, &mut a, false, 0.016);
    assert!(w.clip_loops.is_empty());
    assert!(w.events.iter().any(|e| matches!(e, Event::Sound(s, _) if s == "sound/stop.wav")));
}

#[test]
fn a_dry_weapon_gives_way_and_the_phaser_never_is() {
    let (mut w, mut a) = world();
    step(&mut w, &mut a, false, 0.016);
    w.arsenal.ammo.insert("starfleet".into(), 1);
    fire(&mut w, &mut a, None, 0);
    assert_eq!((held(&w, 1), w.arsenal.weapon().unwrap().name.as_str()), (1, "phaser"));
    step(&mut w, &mut a, false, 1.);
    w.arsenal.ammo.insert("phaser".into(), 0);
    let before = w.arsenal.shots;
    fire(&mut w, &mut a, None, 0);
    assert_eq!((w.arsenal.shots, held(&w, 3)), (before + 1, 0));
    // Left alone its power comes back, but only so far.
    for _ in 0..400 {
        step(&mut w, &mut a, false, 0.05);
    }
    assert_eq!(held(&w, 3), 50);
}

#[test]
fn missiles_leave_as_the_weapon_sends_them() {
    let (mut w, mut a) = world();
    let t = tables(&w).unwrap();
    give(&mut w, &t, &t.weapons[4]);
    add_ammo(&mut w, &t, 2, 500);
    assert_eq!(held(&w, 2), 300, "no more than it holds");
    w.arsenal.select("stasis");
    step(&mut w, &mut a, false, 1.);
    fire(&mut w, &mut a, None, 0);
    assert_eq!(w.flying.iter().map(|f| (f.damage, f.velocity.length().round())).collect::<Vec<_>>(), [(48., 1200.), (24., 1100.), (24., 1100.)]);
    assert_eq!(held(&w, 2), 294);
}

#[test]
fn items_are_taken_by_touch_only_if_they_do_any_good() {
    let (mut w, mut a) = world();
    let gun = place(&mut w, "weapon_scavenger_rifle", vec3(20., 0., 10.), "count=99");
    let far = place(&mut w, "ammo_crystal", vec3(80., 0., 10.), "");
    step(&mut w, &mut a, false, 0.016);
    assert!(w.ents[gun].removed && !w.ents[far].removed);
    assert_eq!((held(&w, 2), w.arsenal.weapon().unwrap().name.as_str()), (40, "scavenger_rifle"), "forty at the easiest, whatever the map says");
    // They stay in the file's order.
    assert_eq!(w.arsenal.weapons.iter().map(|g| g.name.as_str()).collect::<Vec<_>>(), ["phaser", "compression_rifle", "scavenger_rifle"]);
    w.arsenal.ammo.insert("alien".into(), 300);
    w.ents[far].origin = vec3(0., 0., 10.);
    step(&mut w, &mut a, false, 0.016);
    assert!(!w.ents[far].removed, "full");
    w.arsenal.ammo.insert("alien".into(), 100);
    step(&mut w, &mut a, false, 0.016);
    assert_eq!((w.ents[far].removed, held(&w, 2)), (true, 175));
}

#[test]
fn a_target_gives_and_a_hidden_item_waits() {
    let (mut w, mut a) = world();
    let gun = named(&mut w, "gun", "weapon_stasis", vec3(900., 0., 0.));
    w.ents[gun].triggerable = true;
    let giver = place(&mut w, "target_give", Vec3::ZERO, "target=gun");
    let hidden = place(&mut w, "ammo_crystal", vec3(0., 0., 10.), "spawnflags=32");
    let t = tables(&w).unwrap();
    items::prepare(&mut w, &t, None);
    step(&mut w, &mut a, false, 0.016);
    assert!(!w.ents[gun].removed && !w.ents[hidden].removed);
    // What goes off passes through the level's scripts first.
    (crate::games::ef1::level::SCRIPTS.start)(&mut w, &mut a);
    w.fire(giver);
    w.fire(hidden);
    (crate::games::ef1::level::SCRIPTS.tick)(&mut w, &mut a, None, 0.016);
    step(&mut w, &mut a, false, 0.016);
    assert!(w.ents[gun].removed && w.ents[hidden].removed);
    assert_eq!((held(&w, 2), w.arsenal.weapon().unwrap().name.as_str()), (125, "stasis"));
}

#[test]
fn stations_give_until_they_are_empty_or_the_player_is_full() {
    let (mut w, mut a) = world();
    let health = place(&mut w, "misc_model_borg_health", vec3(40., 0., 52.), "count=50");
    w.player_health = 90.;
    step(&mut w, &mut a, true, 0.05);
    for _ in 0..100 {
        step(&mut w, &mut a, false, 0.05);
    }
    // Ten of health in four goes, each with one of armour, and the forty left into armour.
    assert_eq!((w.player_health, w.arsenal.armor), (100., 44.));
    w.ents[health].removed = true;
    place(&mut w, "misc_model_borg_ammo", vec3(40., 0., 52.), "count=20");
    step(&mut w, &mut a, true, 0.05);
    for _ in 0..100 {
        step(&mut w, &mut a, false, 0.05);
    }
    assert_eq!(held(&w, 1), 120);
    w.events.clear();
    step(&mut w, &mut a, true, 0.05);
    assert!(matches!(&w.events[..], [Event::Sound(s, _)] if s == EMPTY_SOUND));
}

/// TC-19 (R-EF-004.C34): on the cadet's choice a station fills health and armour to 200.
#[test]
fn a_cadets_station_fills_to_two_hundred() {
    let (mut w, mut a) = world();
    (w.skill, w.handicap, w.player_health) = (0., 200., 190.);
    place(&mut w, "misc_model_borg_health", vec3(40., 0., 52.), "count=250");
    step(&mut w, &mut a, true, 0.05);
    for _ in 0..200 {
        step(&mut w, &mut a, false, 0.05);
    }
    assert_eq!((w.player_health, w.arsenal.armor), (200., 200.));
}

/// TC-5 (R-EF-007): a station with a used-up model shows it once it has nothing left.
#[test]
fn an_emptied_station_shows_that_it_is() {
    let (mut w, mut a) = world();
    let ammo = place(&mut w, "misc_model_borg_ammo", vec3(40., 0., 52.), "count=4");
    let crystals = place(&mut w, "misc_model_dn_crystal_station", vec3(0., 0., 24.), "count=6");
    let forge = place(&mut w, "misc_model_forge_ammo", vec3(400., 0., 52.), "count=4");
    step(&mut w, &mut a, false, 0.05);
    assert_eq!([ammo, forge].map(|i| w.ents[i].version), [Version::Whole; 2]);
    assert_eq!(w.ents[crystals].version, Version::Used, "its crystals were taken by touch");
    // It is solid, so the player only ever comes up to its side: that is touching it.
    let beside = place(&mut w, "misc_model_dn_crystal_station", vec3(15. + 12.03, 0., 24.), "count=6");
    w.arsenal.ammo.insert("alien".into(), 0);
    step(&mut w, &mut a, false, 0.05);
    assert_eq!(w.ents[beside].version, Version::Used);
    step(&mut w, &mut a, true, 0.05);
    for _ in 0..10 {
        step(&mut w, &mut a, false, 0.05);
    }
    assert_eq!(w.ents[ammo].version, Version::Used);
}

#[test]
fn a_mega_station_raises_what_can_be_carried() {
    let (mut w, mut a) = world();
    place(&mut w, "misc_model_forge_mega_ammo", vec3(40., 0., 52.), "");
    step(&mut w, &mut a, true, 0.05);
    for _ in 0..300 {
        step(&mut w, &mut a, false, 0.05);
    }
    assert_eq!((held(&w, 1), held(&w, 2)), (999, 999));
    assert_eq!(items::station_of("misc_model_forge_ammo", 0x10), Some(items::Station::Mega));
    assert_eq!(items::station_of("misc_model_forge_ammo", 0), Some(items::Station::Energy));
    assert_eq!(items::station_of("misc_model_dn_crystal_station", 0), Some(items::Station::Crystal));
    assert_eq!(items::station_of("misc_model_static", 0), None);
}

/// A drive is told what a station has for the player as they are, and that crystals are touched.
#[test]
fn a_station_says_what_it_has_for_the_player() {
    let (mut w, mut a) = world();
    let health = place(&mut w, "misc_model_forge_health", vec3(40., 0., 52.), "count=40");
    let crystal = place(&mut w, "misc_model_dn_crystal_station", vec3(400., 0., 52.), "");
    let other = place(&mut w, "misc_model_static", vec3(400., 0., 52.), "");
    (w.arsenal.armor, w.player_health) = (100., 100.);
    assert_eq!(items::refill(&w, health), Some(Refill::default()));
    assert_eq!(items::refill(&w, other), None);
    w.player_health = 60.;
    assert_eq!(items::refill(&w, health), Some(Refill { short: true, more: true, ..Refill::default() }));
    step(&mut w, &mut a, true, 0.05);
    assert!(items::refill(&w, health).unwrap().running);
    for _ in 0..40 {
        step(&mut w, &mut a, false, 0.05);
    }
    assert_eq!((w.player_health, items::refill(&w, health)), (100., Some(Refill::default())));
    w.arsenal.ammo.insert("alien".into(), 0);
    assert!(items::refill(&w, crystal).unwrap().by_touch);
}

#[test]
fn numbers_and_the_wheel_choose_weapons() {
    let (mut w, _) = world();
    command(&mut w, "weapon 1");
    assert_eq!(w.arsenal.weapon().unwrap().name, "phaser");
    command(&mut w, "weapon 4");
    assert_eq!(w.arsenal.weapon().unwrap().name, "phaser", "not carried");
    command(&mut w, "weapnext");
    assert_eq!(w.arsenal.weapon().unwrap().name, "compression_rifle");
    command(&mut w, "weapnext");
    assert_eq!(w.arsenal.weapon().unwrap().name, "phaser");
    w.arsenal.ammo.insert("starfleet".into(), 0);
    command(&mut w, "weapprev");
    assert_eq!(w.arsenal.weapon().unwrap().name, "phaser", "nothing to fire");
}

#[test]
fn a_weapon_is_found_again_by_its_path() {
    let t = made_up();
    let (built, rounds) = build(&t.weapons[3]);
    assert_eq!(built.path, "ext_data/weapons.dat#scavenger_rifle");
    assert_eq!((rounds.len(), rounds[0].1.hit_sound.as_str(), rounds[0].1.means.as_str()), (2, "sound/hit.wav", "scavenger_rifle"));
}

#[test]
fn the_display_shows_health_armour_and_ammunition() {
    let (mut w, _) = world();
    w.arms = Stock { tables: w.arms.tables.take(), ..Stock::default() };
    (w.player_health, w.arsenal.armor) = (50., 7.);
    let shown = display::pictures(&w);
    let find = |image: &str| shown.iter().filter(|p| p.image == image).collect::<Vec<_>>();
    // 50, against the right of three places; 7 small; 100 of ammunition.
    assert_eq!(find("gfx/2d/numbers/five")[0].x, 36.);
    assert_eq!(find("gfx/2d/numbers/t_seven")[0].x, 58.);
    assert_eq!(find("gfx/2d/numbers/one")[0].x, 575.);
    // Half the health bar lit.
    assert!(shown.iter().any(|p| p.image.is_empty() && (p.x, p.y, p.w, p.h) == (72., 429., 37., 25.)));
    // The program's figures for the caps.
    let cap = find("gfx/interface/healthcap1")[0];
    assert_eq!((cap.x, cap.y, cap.w, cap.h), (5., 429., 32., 64.));
}

/// Every sound, icon and model the tables name is in the data, bar those listed: names the
/// published files themselves get wrong.
#[test]
#[ignore = "Requires ARENAVM_EF_DATA pointing to the user's Elite Force BaseEF folder"]
fn the_real_tables_name_what_the_data_has() {
    let mut assets = Assets::open(std::path::Path::new(&std::env::var("ARENAVM_EF_DATA").unwrap())).unwrap();
    let t = read_tables(&mut assets);
    let names: std::collections::BTreeSet<String> = assets.names().map(str::to_ascii_lowercase).collect();
    let mut missing = std::collections::BTreeSet::new();
    let mut looked = 0;
    let mut look = |who: &str, path: &str| {
        if path.is_empty() {
            return;
        }
        looked += 1;
        let stem = path.rsplit_once('.').map_or(path, |(stem, _)| stem);
        if ![".wav", ".mp3", ".md3", ".mdr", ".glm", ".tga", ".jpg", ".png"].iter().any(|end| names.contains(&format!("{stem}{end}"))) {
            missing.insert(format!("{who}: {path}"));
        }
    };
    for d in &t.weapons {
        for path in [&d.model, &d.icon, &d.stop_sound] {
            look(&d.name, path);
        }
        for s in &d.shots {
            for path in [&s.flash_sound, &s.loop_sound, &s.missile, &s.missile_sound, &s.hit_sound] {
                look(&d.name, path);
            }
        }
        for (_, round) in build(d).1 {
            look(&d.name, &round.mark.0);
        }
        look(&d.name, wall_mark(&d.name, 0).0);
    }
    for i in &t.items {
        look(&i.class, &i.model);
        look(&i.class, &i.sound);
    }
    println!("{} weapons, {} items, {looked} files named, missing {missing:#?}", t.weapons.len(), t.items.len());
    assert_eq!(t.ammo_max, [0, 300, 300, 100]);
    let armed: Vec<_> = t.weapons.iter().map(build).filter(|(w, _)| !w.tool).map(|(w, _)| w.name).collect();
    assert_eq!(armed.len(), 12, "{armed:?}");
    // Four files the tables name and the data hasn't: ammunition no map places, and a leftover.
    let known = [
        "ammo_crystal_scavenger: models/mapobjects/scavenger/alien_ammo.md3",
        "ammo_crystal_stasis: models/mapobjects/stasis/alien_ammo.md3",
        "paladin: sound/weapons/crossbow/fly.wav",
        "weapon_forge_proj: models/weapons2/phaser/reaver.md3",
    ];
    assert_eq!(missing.iter().map(String::as_str).collect::<Vec<_>>(), known);
}
