//! American McGee's Alice: the game itself (its levels, characters, weapons, story, menus and saves), its
//! viewer and its command line. Written by the Looking Glass project, which ArenaVM is built on. Code that
//! more than one game uses stays in `src/`.
pub mod acting;
pub mod ambient_animation;
#[path = "checks/ambient_check.rs"]
pub mod ambient_check;
#[path = "checks/billboard_check.rs"]
pub mod billboard_check;
#[path = "checks/decoration_check.rs"]
pub mod decoration_check;
#[path = "checks/ledge_check.rs"]
pub mod ledge_check;
#[path = "checks/movement_check.rs"]
mod movement_check;
#[path = "checks/swim_check.rs"]
mod swim_check;
/// Alice's tests of the shared movement and water, which use what only she has.
#[cfg(test)]
#[path = "checks/shared_tests.rs"]
mod shared_tests;
#[path = "checks/traversal_check.rs"]
pub mod traversal_check;
#[path = "checks/fortress_check.rs"]
pub mod fortress_check;
#[path = "checks/portal_check.rs"]
pub mod portal_check;
#[path = "checks/sky_check.rs"]
pub mod sky_check;
#[path = "checks/sky_face_check.rs"]
pub mod sky_face_check;
#[path = "checks/transparency_check.rs"]
pub mod transparency_check;
#[path = "checks/water_check.rs"]
pub mod water_check;
pub mod ant;
pub mod controls;
pub mod emitters;
pub mod pickup_burst;
pub mod skies;
#[path = "checks/audio_check.rs"]
pub mod audio_check;
pub mod beyond;
pub mod beyond_check;
pub mod beyond_render;
pub mod beyond_route;
pub mod boojum;
pub mod burrow;
pub mod camera;
pub mod campaign;
pub mod campaign_chain;
pub mod campaign_playtest;
pub mod campaign_route;
pub mod cards;
pub mod chapters;
pub mod character;
pub mod cheshire;
pub mod checks;
pub mod chess;
pub mod cinematic;
pub mod clockwork;
pub mod combat;
pub mod console;
pub mod data_setup;
pub mod dice;
pub mod dismember;
pub mod drawing;
pub mod duchess;
pub mod duchess_check;
pub mod electric;
pub mod encounters;
pub mod event;
pub mod event_check;
pub mod facial;
pub mod falling_rock;
pub mod fire_imp;
pub mod flight;
pub mod footing;
pub mod fortress;
pub mod fortress_route;
pub mod frozen;
pub mod ground_snap;
pub mod gym;
pub mod hud;
pub mod interaction;
pub mod inventory;
pub mod jabberwock;
pub mod ladybug;
pub mod level;
pub mod levels;
pub mod loot;
pub mod loot_art;
pub mod magma;
pub mod map_props;
pub mod menu;
pub mod movies;
pub mod npc;
pub mod pandemonium;
pub mod pandemonium_render;
pub mod pandemonium_route;
pub mod plants;
pub mod pool;
pub mod pool_check;
pub mod power_pose;
pub mod powerups;
pub mod pickup_effects;
pub mod progression_check;
pub mod progression_render;
pub mod recovery;
pub mod registry_check;
pub mod route;
pub mod save;
pub mod save_check;
pub mod save_legacy_check;
pub mod save_preview;
pub mod school;
pub mod school2;
pub mod school2_quest;
pub mod school2_route;
pub mod school_return;
pub mod school_return_route;
pub mod school_route;
pub mod sky_performance_check;
pub mod sky_sequence;
pub mod skeleton;
pub mod snark;
pub mod sound;
pub mod sounds;
pub mod story;
pub mod targeting;
pub mod ui;
pub mod viewer;
pub mod viewmodel;
pub mod village;
pub mod village_route;
pub mod water_art;
pub mod weapon_rules;
pub mod weapons;
pub mod wildlife;

use crate::collision;
use anyhow::{bail, Context, Result};
use crate::assets::Assets;
use std::path::PathBuf;

/// How Alice's solids were built when her levels' routes were recorded and checked. Her moves are
/// repeated to the last bit, so the smallest of these counts.
const COLLISION: collision::Rules = collision::Rules { curves_two_sided: true, flagged_curves_open: true, grazing_stops: true, no_monster_clips: true, rope_class: Some("func_rope"), accelerator_class: Some("trigger_accelerate"), ..collision::Rules::NONE };

/// What the engine has to know about Alice.
pub const LISTING: crate::setup::Listing = crate::setup::Listing { slug: "alice", name: "American McGee's Alice", playable: "single player", sale: crate::setup::Sale::NotSold("Not sold on its own today"), download: true, check: Some(data_setup::accept) };

pub const PROFILE: super::Profile = super::Profile { id: super::GameId::Alice, slug: "alice", label: "Alice data", walk_speed: crate::movement::WALK_SPEED, run_speed: 320., crouch_speed: crate::movement::WALK_SPEED, jump_speed: crate::movement::GRAVITY * 0.5, crouch_jump: 0., steps: &[18.], steps_in_air: false, body: 56., crouched_body: 56., half_width: 15., round_body: false, eye: crate::movement::EYE_HEIGHT, crouched_eye: crate::movement::EYE_HEIGHT, grabs_ledges: true, one_sided: false, hard_landing: &[], rules: &super::Rules { plays_elsewhere: true, fog_in_map: true, commands: controls::BINDINGS, sounds: &sound::SOUNDS, setup_command: Some(data_setup::command), data_ready: Some(data_setup::data_ready), drawing: &drawing::DRAWING, collision: &COLLISION, ..super::Rules::NONE } };

/// Whether one of the level's controllers moves this brush model.
pub fn moves_submodel(map: &str, e: &std::collections::BTreeMap<String, String>) -> bool {
    match map {
        "skool1" => school::supported_inline(e) || interaction::school_platform(e).is_some(),
        "skool2" => school2::supported(e) || gym::supported(e),
        "fortress1" => fortress::supported(e),
        "fortress2" => beyond::supported(e),
        "gvillage" => village::supported(e),
        "pandemonium" => pandemonium::supported(e),
        "potears1" => pool::supported(e),
        _ => levels::owns_submodel(map, e),
    }
}

/// Whether a controller draws this brush model: those it moves, and two sets of pictures.
pub fn draws_submodel(map: &str, e: &std::collections::BTreeMap<String, String>) -> bool {
    moves_submodel(map, e)
        || (map == "skool1" && school::theatre_picture(e))
        || (map == "potears3" && duchess::supported(e))
        || levels::owns_submodel(map, e)
}

pub struct Options {
    pub difficulty: powerups::Difficulty,
    pub save_dir: PathBuf,
    pub load: Option<save::Slot>,
    pub new_game: bool,
    pub data: PathBuf,
    pub map: String,
    pub direct_map: bool,
    pub entry: Option<String>,
    pub capture: Option<PathBuf>,
    pub frames: Option<u64>,
    pub fly: bool,
    pub no_audio: bool,
    pub audio_capture: Option<PathBuf>,
    pub hud_preview: bool,
    pub weapon_preview: bool,
    pub npc_preview: bool,
    pub combat_preview: bool,
    pub larva_preview: bool,
    pub start_at: Option<macroquad::prelude::Vec3>,
    pub story_preview: Option<String>,
    pub shelf_preview: bool,
}

/// Alice's command line: play, or one of the checks.
pub fn run() -> Result<()> {
    let mut o = Options {
        difficulty: Default::default(),
        save_dir: PathBuf::from("private/saves"),
        load: None,
        new_game: false,
        data: std::fs::read_to_string("private/data-path.txt")
            .ok()
            .filter(|path| !path.trim().is_empty())
            .map(|path| PathBuf::from(path.trim()))
            .unwrap_or_else(|| PathBuf::from("alice_202106/Alice1/bin/base")),
        map: "skool1".into(),
        direct_map: false,
        entry: None,
        capture: None,
        frames: None,
        fly: false,
        no_audio: false,
        audio_capture: None,
        hud_preview: false,
        weapon_preview: false,
        npc_preview: false,
        combat_preview: false,
        larva_preview: false,
        start_at: None,
        story_preview: None,
        shelf_preview: false,
    };
    let mut args = std::env::args().skip(1);
    let mut chosen: Option<&'static checks::Check> = None;
    let mut registry = registry_check::Args::default();
    let mut chain = campaign_chain::Args::default();
    let mut level_check: Option<&'static levels::Check> = None;
    let mut movie = String::new();
    while let Some(arg) = args.next() {
        match arg.as_str() {
            "--difficulty" => {
                o.difficulty = powerups::Difficulty::parse(
                    &args.next().context("--difficulty requires a name")?,
                )?
            }
            "--save-dir" => {
                o.save_dir = args.next().context("--save-dir requires a folder")?.into()
            }
            "--load" => {
                o.load = Some(save::Slot::parse(
                    &args
                        .next()
                        .context("--load requires quick, auto or slot1-slot4")?,
                )?)
            }
            "--entry" => o.entry = Some(args.next().context("--entry requires a named entrance")?),
            "--new-game" => o.new_game = true,
            "--campaign-from" => {
                chain.from = Some(
                    args.next()
                        .context("--campaign-from requires a visit number or map[$entrance]")?,
                )
            }
            "--campaign-to" => {
                chain.to = Some(
                    args.next()
                        .context("--campaign-to requires a visit number or map[$entrance]")?,
                )
            }
            "--campaign-skip-cinematics" => chain.skip_cinematics = true,
            "--campaign-strict" => chain.strict = true,
            "--campaign-allow-retry" => chain.allow_retry = true,
            "--campaign-expect" => {
                chain.expect = Some(args.next().context(
                    "--campaign-expect requires frontier=<n|map[$entrance]> or no-checkpoint",
                )?)
            }
            "--campaign-log" => {
                chain.log = Some(args.next().context("--campaign-log requires a file name")?)
            }
            "--registry-baseline" => {
                registry.baseline = Some(
                    args.next()
                        .context("--registry-baseline requires a hashes file")?
                        .into(),
                )
            }
            "--registry-record" => {
                registry.record = Some(
                    args.next()
                        .context("--registry-record requires an output file")?
                        .into(),
                )
            }
            "--data" => o.data = args.next().context("--data requires a base folder")?.into(),
            "--map" => {
                o.map = args.next().context("--map requires a map name")?;
                o.direct_map = true;
            }
            "--start-at" => {
                o.start_at = Some(
                    crate::bsp::vector(
                        &args
                            .next()
                            .context("--start-at requires quoted feet coordinates x y z")?,
                    )
                    .context("Invalid starting coordinates")?,
                );
            }
            "--capture" => {
                o.capture = Some(args.next().context("--capture requires a PNG path")?.into())
            }
            "--frames" => {
                let n: u64 = args
                    .next()
                    .context("--frames requires a positive count")?
                    .parse()?;
                if n == 0 {
                    bail!("--frames must be positive");
                }
                o.frames = Some(n);
            }
            "--fly" => o.fly = true,
            "--no-audio" => o.no_audio = true,
            "--larva-preview" => {
                o.larva_preview = true;
                o.map = "centipede1".into();
            }
            "--npc-preview" => o.npc_preview = true,
            "--combat-preview" => o.combat_preview = true,
            "--hud-preview" => o.hud_preview = true,
            "--weapon-preview" => o.weapon_preview = true,
            "--shelf-preview" => o.shelf_preview = true,
            "--story-preview" => {
                o.story_preview = Some(args.next().context("--story-preview needs an event name")?)
            }
            flag if flag == checks::MOVIE.flag => {
                movie = args.next().context("--movie needs opening or ending")?;
                anyhow::ensure!(
                    matches!(movie.as_str(), "opening" | "ending"),
                    "--movie needs opening or ending"
                );
                chosen = Some(&checks::MOVIE);
            }
            "--audio-capture" => {
                o.audio_capture = Some(
                    args.next()
                        .context("--audio-capture requires a WAV path")?
                        .into(),
                )
            }
            "--help" | "-h" => {
                println!("Decorations: original map props, vegetation and furnishings use their authored placements. --decorations-check audits accepted/deferred models on every map; --decorations-render-check captures staged before/after views. See docs/DECORATIONS.md for remaining scripted props.");
                println!("--level-swap-check stress-tests full level/actor/effect replacement and character material state on the GPU without using player saves.");
                println!("Rendering: authored portal skies, reflective/animated materials, cutouts, oriented environmental emitters and blend-aware fog are supported. --fidelity-check audits local references; --fidelity-render-check runs staged GPU checks/captures; --fidelity-corpus-check loads and draws all maps. These checks do not use player saves. See docs/RENDERING.md for fidelity limits.");
                println!("Power-ups: Rage Box, Grasshopper Tea and Darkened Looking Glass activate on contact and cannot stack. Their remaining time appears on the HUD. 0 selects an owned Pocket Watch; either mouse button spends 1 Will to stop supported enemies and movers for 20 seconds, with a 360-second recharge. --items-check verifies rules and real school clock behavior. --difficulty easy|normal|hard|nightmare selects a new game's rules; Tab then D changes the next fresh level start. Saves retain difficulty, active effects, Watch recharge and enemy drops (format 12, reads formats 1-11).");
                println!("Pandemonium cinematics: hold Enter to skip a scene; E advances one line; P pauses. F5/F9 retain cinematic clocks and completed skips. --cinematic-check compares watched/skipped progression; --pandemonium-skip-route-check verifies the skipped entrance-to-exit route. Save format 7 also reads formats 1-6.");
                println!("Pandemonium: --map pandemonium restores ropes, the minecart, key/return gates and airship exit. E grabs/releases ropes; Space/Ctrl climb; WASD swings. --pandemonium-check, --pandemonium-route-check and --pandemonium-render-check verify state, normal inputs and staged visuals. Fortress of Doors supports both playable visits; Beyond the Wall supports the connecting main route.");
                println!("Ladybugs: --map potears1 includes flying acorn bombers and scripted patrol/ambush triggers. --ladybug-check validates combat, navigation and activations; --ladybug-render-check captures staged poses. The map's remaining enemy types and full route are unfinished.");
                println!("Shared world events: --event-check validates school activation conditions, entity identities, one-shot/delayed events and saved-state migration. Save format v7 also loads v0.19 through v0.24 saves.");
                println!("Demon Dice: 7 selects owned dice; either mouse button uses the original summon attack for 40 Will. More collected dice can summon stronger demons with melee/ranged attacks. --dice-check validates assets and combat; --dice-render-check captures staged models/effects. Rolls and active summons persist in saves.");
                println!("Saves: F5 quick save; F9 quick load. Launch opens the original main menu; Load/Save resumes a saved game. Automatic saves occur on normal exits and clean quit; loaded games pause. --load quick|auto, --new-game, --save-dir <folder> (default private/saves). Previews cannot save. --save-check-write then --save-check-read verify staged state in separate processes under private/save-check. Original saves are not compatible.");
                println!("Console and hints: ~ / backtick opens the developer console; type help for supported commands. C summons Cheshire using original recordings and hint regions; H remains controls/objectives. --cheshire-check validates all supported hint data and school-two selection. Gameplay cheats: god, noclip, notarget, wuss, give, health and cg_cameradist are available; itemlist lists usable filenames. --console-check validates gameplay command behavior. Wider engine cvars and later scripted hint gates remain partial.");
                println!("Shelf collision: --footing-check tests landings, walking, jumping and tipping riders at 30/60/144 Hz. --shelf-preview stages the skool1 crossing for interactive testing.");
                println!("Fortress of Doors: --map fortress1 plays the airship arrival; --entry fortress1_start2 selects the return and Boojum reveal. Hold Enter/A to skip. --fortress-cinematic-check and --fortress-cinematic-render-check verify scenes; --fortress-route-check verifies both playable routes.");
                println!("Story films: New Game plays the original opening before the village. --movie opening or --movie ending plays a film directly; --movie-check validates all frames and soundtracks. P/Start pauses, hold Enter/A skips.");
                println!("Beyond the Wall: --map fortress2 restores the musical levers, flipping corridor, rolling bridge, raised staircase and shuffled return doors. --beyond-check verifies state/saves; --beyond-route-check verifies normal traversal; --beyond-render-check captures staged visuals. Full cinematic and decorative fidelity remains unfinished.");
                println!("Story: original voices/subtitles in gvillage, skool1 and skool2. E talks or advances a line; P pauses. --story-check validates recordings, subtitles and triggers. --story-preview <event> stages a supported conversation for inspection. --gym-check verifies the skool2 lever and bleachers. Village arrival is now walkable; full cinematic staging remains incomplete.");
                println!("School two: --school2-check validates movers and quest gates; --school2-route-check runs a continuous entrance-to-return route with combat; --school2-render-check saves explicitly staged private captures. H shows objectives; I shows ingredients and rewards.");
                println!("School first visit: theatre/library gate, two lifts, four flying books and recipe exit. H shows the current objective. --school-check tests state/movers; --school-route-check walks the route; --school-render-check saves staged private captures. The return visit restores the observatory lift, globe and potion exit; --map skool1 --entry skool1_start2 starts it fresh. --school-return-check verifies traversal; --school-return-chain-check carries an actual school-two completion into that return; --school-return-render-check stages native visuals.");
                println!("NPCs: placed characters animate and turn toward nearby Alice. E greets friendly characters. --npc-preview stages four characters at the school entrance; --npc-check validates models and placements. Club guards now pursue, attack and take damage; other enemy AI and full story scripting remain pending. --combat-preview stages one guard; --combat-check validates the encounter.");
                println!("Swimming: --swim-check validates liquid volumes and isolated garden swimming; --traversal-check validates currents, updrafts and ropes. --render-check tests occlusion on the GPU.\nWASD swim toward the view; Space rise/climb out; Ctrl dive; Shift swim faster.\nRopes: E grab/release, Space/Ctrl climb, WASD swing. Surface before the air meter runs out.\n");
                println!("World: E opens/closes nearby doors while walking. --world-check validates fog, doors and exits, and walks through the school entrance at 30/60/144 Hz.\nAuthored material effects, swimming and basic triggers are active; scripts and full-map progression remain unfinished.");
                println!("HUD: --hud-check validates weapon/pickup data; --hud-preview shows sample resources and all toys.\nI inventory; 1-0 select an owned toy; wheel or [ / ] cycle; R recovers previous footing while alive; after death Enter/R/Home restores the last save or visit start. --death-retry-check verifies full-world rollback. Home restores the entrance while alive.\nResources, inventory and visited level state carry through normal exits and persistent saves.\nLevel starts include earlier campaign weapons; --loadout-check validates all map/visit profiles.\nTab opens the 39-visit story-order chooser, including separate return visits. Up/Down selects; Home/End jumps to first/last. Enter starts that visit fresh.\nWeapons: --weapon-preview equips all toys; --weapon-check validates models, skins and action clips.\nLeft/right click: Blade, Cards, Mallet and Demon Dice attack supported guards and Boojums. Cards, croquet balls and Dice use Will. Both Dice buttons summon.");
                println!("Audio: --no-audio disables playback; --audio-check validates level sounds.\n--audio-capture <file.wav> captures up to 30s of this app's mix (requires --frames).\nF3 sound settings; M mute; settings are saved locally.\n");
                for line in levels::help() {
                    println!("{line}");
                }
                println!("Registry: --registry-check fingerprints a fresh visit of all 39 campaign entries (snapshot plus event signature) without a window. --registry-record <file> stores the hashes; --registry-baseline <file> fails on any difference. See docs/LEVEL_REGISTRY.md.");
                println!("Campaign chain: --campaign-legs-check runs the eight opening route legs under the chain's assertions and hands each exit to the next visit through the shared transition (--difficulty easy|normal|hard|nightmare); --route-difficulty-check proves that a route's difficulty reaches its world. Both are headless. See docs/CAMPAIGN.md.");
                println!("Campaign chain, whole: --campaign-route-check runs the route legs back to back on one Stats and ledger and prints one PASS line per leg, the reward provenance and FRONTIER <map$entry> (--campaign-from/--campaign-to <n|map[$entry]>, --campaign-strict, --campaign-skip-cinematics, --campaign-allow-retry, --difficulty, and --campaign-expect frontier=<visit>|no-checkpoint, which pins an honest failure so that its check exits 0 only while it holds); it writes private/campaign-chain/NN-<map>-<first|return>.json and report.json and resumes from a checkpoint. --campaign-graph-check checks the exit graph of all 39 visits. Both are headless. --campaign-save-chain-write then --campaign-save-chain-read (two processes) write and reload real saves at each boundary and open a window: they run only in the Anode seat.");
                println!("Looking Glass - Rust movement prototype\n\n  --data <base folder>    Folder containing your PK3 files\n  --map <name>            Level to display; default skool1\n  --list                 List levels without opening a window\n  --inspect              Inspect the selected level\n  --validate-all         Validate every map, collider and FTX image\n  --physics-check        Run a deterministic walking/jump route (skool1)\n  --character-check      Validate Alice mesh and all animation clips\n  --fly                  Start in free flight instead of walking\n  --capture <file.png>    Save a screenshot when the frame limit is reached\n  --frames <count>        Exit after this many frames (for testing)\n\nControls: WASD move; Space jump/climb; Shift run; mouse/arrows look (no button needed).\nV first/third person; F4 walk/fly; Q/E vertical in flight; P pause/release cursor; click to resume; R recover; Enter retry; Home restart.\nTab level chooser in the main menu or game; H brief help; F2 fullbright; F12 screenshot; Esc original main menu; F3 sound settings.\nAlice locomotion and static-world movement. Combat and story are unfinished.");
                return Ok(());
            }
            // Flags a registered visit contributes (`--<id>-check`, `--<id>-route-check`, ...).
            _ => match (checks::find(&arg), levels::find_check(&arg)) {
                (Some(check), _) => chosen = Some(check),
                (None, Some(check)) => level_check = Some(check),
                (None, None) => bail!("Unknown option: {arg}; use --help"),
            },
        }
    }
    if o.capture.is_some() && o.frames.is_none() {
        bail!("--capture requires --frames");
    }
    let mut assets = Assets::open(&o.data)?;
    let request = checks::Request { options: o, chain, registry, movie };
    if let Some(check) = chosen.filter(|c| checks::among(checks::OVER_LEVELS, c)) {
        return check.start(assets, request);
    }
    if let Some(check) = level_check {
        return match check.run {
            levels::Run::Headless(run) => run(&mut assets),
            levels::Run::Windowed(run) => {
                macroquad::Window::from_config(crate::platform::config(), async move {
                    if let Err(e) = run(&mut assets).await {
                        eprintln!("{} failed: {e:#}", check.flag);
                        std::process::exit(1);
                    }
                });
                Ok(())
            }
        };
    }
    if let Some(check) = chosen.filter(|c| checks::among(checks::PLAIN, c)) {
        return check.start(assets, request);
    }
    let o = &request.options;
    if o.audio_capture.is_some() && (o.frames.is_none() || o.no_audio) {
        bail!("--audio-capture requires --frames and enabled audio");
    }
    if let Some(check) = chosen.filter(|c| checks::among(checks::CAPTURE_RULED, c)) {
        return check.start(assets, request);
    }
    if !assets.maps().contains(&o.map) {
        bail!("Unknown map '{}'; use --list", o.map);
    }
    // What is left of the table needs the map.
    if let Some(check) = chosen {
        return check.start(assets, request);
    }
    let o = request.options;
    macroquad::Window::from_config(crate::platform::config(), async move {
        if let Err(e) = viewer::run(assets, o).await {
            eprintln!("Viewer failed: {e:#}");
            std::process::exit(1);
        }
    });
    Ok(())
}
