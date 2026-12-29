//! What Elite Force II calls the files, screens, classes and animations that the shared code asks for.
use super::super::{Classes, Clips, Files, SaveScreens, Screens};

pub const FILES: Files = Files {
    language: Some(("loc/", "eng/")),
    font_pictures: Some("sysimg/fonts/"),
    packages: Some("global/behaviorpackages.txt"),
    flares: Some("global/lensflare1.txt"),
    view_modes: Some("global/viewmodes.txt"),
    objectives: Some("global/objectiveslist.txt"),
    scenes: Some("cins/"),
    skill_damage: Some("SkillLevel-PlayerDamage"),
    reflection: Some("ReflectionModel-"),
    holding: Some("Hold"),
};

pub const SCREENS: Screens = Screens {
    health: Some("healthhud"),
    weapons: Some("weaphud"),
    zoom: Some("zoomhud"),
    boss: Some("bosshud"),
    pause: Some("pausehud"),
    level_exit: Some("levelexit"),
    no_timer: Some("emptyhud"),
    pause_menu: Some("ingame_singleplayer"),
    failure: Some("missionfailure"),
    choice: Some(["branchdialog", "branchquestion", "branchoption"]),
    loading: Some("loading"),
    saves: Some(&SaveScreens {
        load: "loadgame",
        save: "savegame",
        delete: "deletesavegame",
        erase: "ui_deletesavegame",
        lists: &["loadgamelist", "savegamelist"],
        pick: "ui_promptsavegame",
    }),
};

pub const CLASSES: Classes = Classes {
    helper_nodes: &["info_helpernode"],
    used: &["trigger_use", "trigger_useonce"],
    secrets: &["trigger_secret"],
    once: &["trigger_useonce", "trigger_secret"],
    push_any: &["trigger_pushany"],
    call_volumes: &["trigger_volume_callvolume"],
    ladders: &["trigger_ladder"],
    entry_and_exit: &["trigger_entryandexit"],
    toggled: &[],
    breaking: &["func_explodeobject", "func_explodingwall"],
    spawn_unseen: &["func_spawnoutofsight"],
    puzzles: &["puzzle_object"],
    armor: &["shieldarmor", "basicarmor"],
    secret_items: &["secretitem"],
    shield_armor: Some("ShieldArmor"),
};

pub const CLIPS: Clips = Clips {
    raise: &["raise"],
    lower: &["putaway"],
    charge: &["charge"],
    charge_idle: &["charge_idle"],
    reload: &["reload_normal"],
    empty: [&["fire_noammo"], &["alternatefire_noammo"]],
    broken: [&["fire_broken"], &["alternatefire_broken"]],
    fire: [&["fire1", "fire", "fire-mode1-1"], &["alternatefire", "fire2"]],
    release: [&["fire1", "fire"], &["alternatefire", "fire2"]],
    muzzle: &["fire", "fire1", "fire-mode1-1"],
    on_ground: &["onground"],
    alcove: Some(["alcove_deactivate", "alcove_idle", "alcove_activate"]),
    pain: &["snd_pain1", "snd_pain2", "snd_pain3"],
    land: Some("sndland"),
    hand: Some("tag_rhand"),
    mouth: &["morph_a-i", "morph_m-b-p", "morph_o", "morph_c-t", "morph_e", "morph_f-v", "morph_l-th", "morph_q-w", "morph_u"],
    blink: &["morph_lid-lshut", "morph_lid-rshut"],
    effects: &["transportin", "transportout"],
    arriving: Some("transportin"),
    effect_shader: Some("transport"),
    night_vision: Some("nightvision"),
};
