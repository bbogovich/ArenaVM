//! Alice's checks: the flags that run something other than play, one entry each (`levels::Check` holds the
//! ones a level registers). `run` picks the one the command line names; the table it is in says what
//! must hold before it runs.

use super::{acting, ambient_animation, audio_check, beyond_check, beyond_render, beyond_route, billboard_check, camera, campaign, campaign_chain, campaign_playtest, campaign_route, character, cheshire, console, decoration_check, dice, dismember, duchess_check, event_check, facial, fortress, fortress_check, fortress_route, gym, interaction, inventory, ladybug, ledge_check, loot_art, map_props, movement_check, movies, npc, pandemonium, pandemonium_render, pandemonium_route, pool, pool_check, power_pose, powerups, progression_check, progression_render, recovery, registry_check, save_check, save_legacy_check, save_preview, school, school2, school2_route, school_return, school_return_route, school_route, skeleton, sky_check, sky_performance_check, story, swim_check, targeting, transparency_check, traversal_check, ui, viewer, village, village_route, water_art, water_check, weapons, levels, Options};
use crate::assets::Assets;
use crate::bsp::Bsp;
use crate::{audio, collision, input, preferences, render, texture};
use anyhow::{Context, Result};
use levels::{BoxFuture, VisibilityFixture};

/// What the command line gave, for the checks that look at more than the data.
pub struct Request {
    pub options: Options,
    pub chain: campaign_chain::Args,
    pub registry: registry_check::Args,
    /// The film `--movie` names.
    pub movie: String,
}

/// A check that returns before any window exists.
pub type Headless = fn(&mut Assets, &mut Request) -> Result<()>;
/// A check that needs the window.
pub type Windowed = for<'a> fn(&'a mut Assets, &'a mut Request) -> BoxFuture<'a>;

/// How a check runs. A windowed one names what to report it as when it fails.
#[derive(Clone, Copy)]
pub enum Run {
    Headless(Headless),
    Windowed(&'static str, Windowed),
    /// Windowed, with frames not held to the screen's refresh, to time the drawing.
    Uncapped(&'static str, Windowed),
}

#[derive(Clone, Copy)]
pub struct Check {
    pub flag: &'static str,
    /// What it does, in a line. `--help` prints its own paragraphs, so only the tests read this.
    #[cfg_attr(not(test), allow(dead_code))]
    pub help: &'static str,
    pub run: Run,
}

const fn headless(flag: &'static str, help: &'static str, run: Headless) -> Check {
    Check { flag, help, run: Run::Headless(run) }
}

const fn windowed(flag: &'static str, help: &'static str, failed: &'static str, run: Windowed) -> Check {
    Check { flag, help, run: Run::Windowed(failed, run) }
}

/// Plays a film; its flag takes the film's name, so `run` reads it by itself.
pub const MOVIE: Check = windowed("--movie", "plays the opening or ending film", "Movie playback failed", |a, r| Box::pin(movie(a, r)));

/// Chosen before a level's registered check (`levels::Check`) named on the same command line.
pub const OVER_LEVELS: &[Check] = &[
    windowed("--campaign-playtest", "plays the whole campaign in a window", "Full campaign playtest failed", |a, r| {
        Box::pin(campaign_playtest::run(a, std::mem::take(&mut r.chain), r.options.difficulty))
    }),
];

/// The checks that don't look at `--audio-capture`.
pub const PLAIN: &[Check] = &[
    headless("--save-legacy-check", "loads saves written in older formats", |a, _| save_legacy_check::check(a)),
    headless("--registry-check", "fingerprints a fresh visit of every campaign entry", |a, r| registry_check::check(a, &r.registry)),
    headless("--campaign-legs-check", "runs the opening route legs one into the next", |a, r| campaign_route::check(a, r.options.difficulty, true)),
    headless("--campaign-route-check", "runs the route legs back to back on one ledger", |a, r| campaign_chain::check(a, r.options.difficulty, &r.chain)),
    headless("--campaign-graph-check", "checks the exit graph of all visits", |a, _| campaign_chain::graph_check(a)),
    headless("--route-difficulty-check", "a route's difficulty reaches its world", |a, _| campaign_route::difficulty_check(a)),
    headless("--duchess-check", "the Duchess encounter", |a, _| duchess_check::check(a)),
    headless("--camera-check", "the camera", |a, _| camera::check(a)),
    headless("--blade-cards-check", "Blade and Cards", |a, _| weapons::check::check(a)),
    headless("--heavy-check", "Staff and Blunderbuss", |a, _| weapons::heavy_check::check(a)),
    headless("--ice-jacks-check", "Ice Wand and Jacks", |a, _| weapons::ice_jacks_check::check(a)),
    headless("--mallet-jack-check", "Mallet and Jackbomb", |a, _| weapons::mallet_jack_check::check(a)),
    headless("--weapon-input-check", "weapon actions from input", |a, _| weapons::check_actions(a)),
    headless("--school-check", "first school visit state and movers", |a, _| school::check(a)),
    headless("--footing-check", "footing on tipping shelves", |a, _| school::check_footing(a)),
    headless("--story-check", "recordings, subtitles and triggers", |a, _| story::check(a)),
    headless("--cheshire-check", "Cheshire hint data", |a, _| cheshire::check::assets(a)),
    headless("--gym-check", "the gym lever and bleachers", |a, _| gym::check(a)),
    headless("--school-return-chain-check", "carries the second school visit into the return", |a, _| school_return_route::chain(a)),
    headless("--school-return-check", "the school return traversal", |a, _| school_return_route::check(a)),
    headless("--school-route-check", "walks the first school route", |a, _| school_route::check(a, false)),
    headless("--school-secret-check", "walks the school route through its secret", |a, _| school_route::check(a, true)),
    headless("--fortress-route-check", "both Fortress of Doors routes", |a, _| fortress_route::check(a)),
    headless("--fortress-cinematic-check", "the Fortress of Doors scenes", |a, _| fortress::check::check(a)),
    headless("--movie-check", "every film frame and soundtrack", |a, _| movies::check(a)),
    headless("--beyond-route-check", "walks Beyond the Wall", |a, _| beyond_route::check(a)),
    headless("--beyond-check", "Beyond the Wall state and saves", |a, _| beyond_check::check(a)),
    headless("--pool-check", "Pool of Tears", |a, _| pool_check::check(a)),
    windowed("--potears1-save-write", "writes first Pool of Tears saves", "Pool route failed", |a, _| Box::pin(pool::save_check::run(a, true))),
    windowed("--potears1-save-read", "reads first Pool of Tears saves", "Pool route failed", |a, _| Box::pin(pool::save_check::run(a, false))),
    headless("--potears1-route-check", "walks the first Pool of Tears level", |a, _| pool::route::check(a, false, false)),
    headless("--potears1-skip-route-check", "the same with scenes skipped", |a, _| pool::route::check(a, true, false)),
    windowed("--potears1-render-check", "draws the first Pool of Tears level", "Pool route failed", |a, _| Box::pin(pool::route::render(a))),
    headless("--village-route-check", "walks the village", |a, _| village_route::check(a)),
    headless("--village-cinematic-check", "the village scenes", |a, _| village::cinema::check(a)),
    headless("--village-machinery-check", "the village machinery", |a, _| village::check(a)),
    headless("--progression-check", "campaign progression", |a, _| progression_check::check(a)),
    headless("--event-check", "shared world events", |a, _| event_check::check(a)),
    headless("--friendly-check", "friendly characters", |a, _| interaction::friendly::check::check(a)),
    headless("--opening-dialogue-check", "the opening dialogue", |a, _| npc::opening_check::dialogue(a)),
    headless("--dice-check", "Demon Dice", |a, _| dice::check(a)),
    headless("--ladybug-check", "ladybug bombers", |a, _| ladybug::check(a)),
    headless("--pandemonium-route-check", "walks Pandemonium", |a, _| pandemonium_route::check(a, false)),
    headless("--pandemonium-skip-route-check", "the same with scenes skipped", |a, _| pandemonium_route::check(a, true)),
    headless("--cinematic-check", "watched and skipped Pandemonium scenes agree", |a, _| pandemonium::cinema::check(a)),
    headless("--pandemonium-check", "Pandemonium state", |a, _| pandemonium::check(a)),
    headless("--school2-check", "second school movers and quest gates", |a, _| school2::check(a)),
    headless("--school2-route-check", "walks the second school route", |a, _| school2_route::check(a)),
    headless("--items-check", "power-ups and items", |a, _| powerups::check(a)),
    headless("--traversal-check", "currents, updrafts and ropes", |a, _| traversal_check::check(a)),
    headless("--ledge-check", "ledge grabs", |a, _| ledge_check::check(a)),
    windowed("--ledge-render-check", "draws ledge grabs", "Ledge render failed", |a, _| Box::pin(ledge_check::render_check(a))),
    windowed("--targeting-render-check", "draws the aim marker", "Aim marker render failed", |a, _| Box::pin(targeting::render_check(a))),
];

/// Run only once `--audio-capture`, when given, has `--frames` and sound.
pub const CAPTURE_RULED: &[Check] = &[
    windowed("--save-check-write", "stages states and writes their saves", "Save check failed", |a, _| Box::pin(save_check::check(a, true))),
    windowed("--save-check-read", "reads those saves in a new process and compares", "Save check failed", |a, _| Box::pin(save_check::check(a, false))),
    windowed("--campaign-save-chain-write", "writes real saves at each campaign boundary", "Campaign save chain failed", |a, _| Box::pin(campaign_chain::save_chain_check(a, true))),
    windowed("--campaign-save-chain-read", "reloads the campaign boundary saves", "Campaign save chain failed", |a, _| Box::pin(campaign_chain::save_chain_check(a, false))),
    windowed("--save-preview-check", "save slot preview pictures", "Save preview check failed", |a, _| Box::pin(save_preview::check(a))),
    headless("--presentation-check", "power-up poses and faces", |a, _| {
        power_pose::check(a)?;
        facial::check(a)
    }),
    windowed("--presentation-render", "draws the presentation fixtures", "Presentation render failed", |a, _| Box::pin(character::render_presentation(a))),
    headless("--facial-check", "facial animation data", |a, _| facial::check(a)),
    headless("--animation-check", "actor, ambient and character animations", |a, _| {
        acting::check(a)?;
        ambient_animation::check(a)?;
        npc::check(a)
    }),
    headless("--animation-runtime-check", "movement animation and dismemberment as they run", |a, _| {
        character::check_movement(a)?;
        dismember::check(a)
    }),
    windowed("--animation-runtime-render", "draws movement animation and dismemberment", "Animation runtime failed", |a, _| {
        Box::pin(async move {
            character::render_movement(a).await?;
            dismember::render_check(a).await
        })
    }),
    headless("--decorations-check", "placed models of every map", |a, _| map_props::check(a)),
    windowed("--decorations-render-check", "draws decorations before and after", "Fidelity render check failed", |a, _| Box::pin(decoration_check::check_decorations(a))),
    windowed("--animation-render", "draws the character animations", "Animation render failed", |a, _| Box::pin(character::render_animations(a))),
    windowed("--facial-render", "draws the facial animations", "Facial render failed", |a, _| Box::pin(facial::render(a))),
    headless("--list", "lists the levels", |a, _| list(a)),
    windowed("--duchess-render", "draws the Duchess encounter", "Duchess render failed", |a, _| Box::pin(duchess_check::render(a))),
    headless("--validate-all", "every map, collider, image and material", |a, _| validate(a)),
    headless("--audio-check", "level sounds", |a, _| audio_check::all(a)),
    headless("--character-check", "Alice's mesh and clips", |a, _| skeleton::check(a)),
    headless("--hud-check", "weapon and pickup data", |a, _| inventory::check(a)),
    headless("--loadout-check", "what each visit starts with", |a, _| campaign::check(a)),
    headless("--npc-check", "character models and placements", |a, _| npc::check(a)),
    headless("--npc-placement-check", "where characters are placed", |a, _| npc::check_placement(a)),
    windowed("--npc-placement-render-check", "draws characters where they are placed", "Actor placement render failed", |a, _| Box::pin(npc::render_placement(a))),
    headless("--combat-check", "a guard encounter", |a, _| npc::check_combat(a)),
    headless("--ant-check", "army ants", |a, _| npc::ant_check::check(a)),
    windowed("--magma-render-check", "draws the Magma Man", "Resident check failed", |a, _| Box::pin(npc::resident_check::native(a, "magma-render"))),
    windowed("--magma-save-write", "writes the Magma Man's saves", "Resident check failed", |a, _| Box::pin(npc::resident_check::native(a, "magma-save-write"))),
    windowed("--magma-save-read", "reads the Magma Man's saves", "Resident check failed", |a, _| Box::pin(npc::resident_check::native(a, "magma-save-read"))),
    windowed("--burrow-render-check", "draws the burrowers", "Resident check failed", |a, _| Box::pin(npc::resident_check::native(a, "burrow-render"))),
    windowed("--burrow-save-write", "writes the burrowers' saves", "Resident check failed", |a, _| Box::pin(npc::resident_check::native(a, "burrow-save-write"))),
    windowed("--burrow-save-read", "reads the burrowers' saves", "Resident check failed", |a, _| Box::pin(npc::resident_check::native(a, "burrow-save-read"))),
    windowed("--snark-render-check", "draws the snarks", "Resident check failed", |a, _| Box::pin(npc::resident_check::native(a, "snark-render"))),
    windowed("--snark-save-write", "writes the snarks' saves", "Resident check failed", |a, _| Box::pin(npc::resident_check::native(a, "snark-save-write"))),
    windowed("--snark-save-read", "reads the snarks' saves", "Resident check failed", |a, _| Box::pin(npc::resident_check::native(a, "snark-save-read"))),
    headless("--resident-check", "the residents", |a, _| npc::resident_check::check(a)),
    headless("--wildlife-check", "the creatures", |a, _| npc::wildlife_check::check(a)),
    headless("--wildlife-save-write", "writes the creatures' saves", |a, _| npc::wildlife_check::fresh(a, false)),
    headless("--wildlife-save-read", "reads the creatures' saves", |a, _| npc::wildlife_check::fresh(a, true)),
    windowed("--wildlife-render-check", "draws the creatures", "Creature check failed", |a, _| Box::pin(npc::wildlife_check::native(a))),
    windowed("--resident-render-check", "draws the residents", "Resident check failed", |a, _| Box::pin(npc::resident_check::native(a, "resident-render"))),
    windowed("--resident-save-write", "writes the residents' saves", "Resident check failed", |a, _| Box::pin(npc::resident_check::native(a, "resident-save-write"))),
    windowed("--resident-save-read", "reads the residents' saves", "Resident check failed", |a, _| Box::pin(npc::resident_check::native(a, "resident-save-read"))),
    headless("--clock-check", "the clockwork enemies", |a, _| npc::clock_check::check(a)),
    windowed("--clock-render-check", "draws the clockwork enemies", "Clockwork check failed", |a, _| Box::pin(npc::clock_check::native(a, "clock-render"))),
    windowed("--clock-save-write", "writes the clockwork enemies' saves", "Clockwork check failed", |a, _| Box::pin(npc::clock_check::native(a, "clock-save-write"))),
    windowed("--clock-save-read", "reads the clockwork enemies' saves", "Clockwork check failed", |a, _| Box::pin(npc::clock_check::native(a, "clock-save-read"))),
    headless("--imp-check", "Fire Imps", |a, _| npc::imp_check::check(a)),
    windowed("--imp-render-check", "draws Fire Imps", "Fire Imp check failed", |a, _| Box::pin(npc::imp_check::native(a, "imp-render"))),
    windowed("--imp-save-write", "writes Fire Imp saves", "Fire Imp check failed", |a, _| Box::pin(npc::imp_check::native(a, "imp-save-write"))),
    windowed("--imp-save-read", "reads Fire Imp saves", "Fire Imp check failed", |a, _| Box::pin(npc::imp_check::native(a, "imp-save-read"))),
    headless("--chess-check", "chess pieces", |a, _| npc::chess_check::check(a)),
    windowed("--chess-render-check", "draws chess pieces", "Chess check failed", |a, _| Box::pin(npc::chess_check::native(a, "chess-render"))),
    windowed("--chess-save-write", "writes chess piece saves", "Chess check failed", |a, _| Box::pin(npc::chess_check::native(a, "chess-save-write"))),
    windowed("--chess-save-read", "reads chess piece saves", "Chess check failed", |a, _| Box::pin(npc::chess_check::native(a, "chess-save-read"))),
    windowed("--ant-render-check", "draws army ants", "Ant check failed", |a, _| Box::pin(npc::ant_check::native(a, "ant-render"))),
    windowed("--ant-save-write", "writes army ant saves", "Ant check failed", |a, _| Box::pin(npc::ant_check::native(a, "ant-save-write"))),
    windowed("--ant-save-read", "reads army ant saves", "Ant check failed", |a, _| Box::pin(npc::ant_check::native(a, "ant-save-read"))),
    headless("--weapon-check", "weapon models, skins and clips", |a, _| weapons::check(a)),
    windowed("--blade-cards-render-check", "draws Blade and Cards", "Blade/Cards render failed", |a, _| Box::pin(weapons::check::render(a))),
    windowed("--heavy-render-check", "draws Staff and Blunderbuss", "Staff/Blunderbuss render failed", |a, _| Box::pin(weapons::heavy_check::render(a))),
    windowed("--ice-jacks-render-check", "draws Ice Wand and Jacks", "Ice/Jacks render failed", |a, _| Box::pin(weapons::ice_jacks_check::render(a))),
    windowed("--mallet-jack-render-check", "draws Mallet and Jackbomb", "Mallet/Jackbomb render failed", |a, _| Box::pin(weapons::mallet_jack_check::render(a))),
    headless("--world-check", "fog, doors and exits", |a, _| interaction::check(a)),
    windowed("--cheshire-render-check", "draws Cheshire", "Cheshire render failed", |a, _| Box::pin(cheshire::check::render(a))),
    headless("--console-check", "console commands in play", |a, _| console::gameplay::check(a)),
    windowed("--school-return-render-check", "draws the school return visit", "Return render failed", |a, _| Box::pin(school_return::render_check(a))),
    windowed("--fortress-render-check", "draws the Fortress of Doors", "Fortress render failed", |a, _| Box::pin(fortress_check::fortress_check(a))),
    windowed("--fortress-cinematic-render-check", "draws the Fortress of Doors scenes", "Fortress cinema render failed", |a, _| Box::pin(fortress::check::render_check(a))),
    windowed("--pool-render-check", "draws the Pool of Tears", "Pool render failed", |a, _| Box::pin(pool_check::render(a))),
    windowed("--beyond-render-check", "draws Beyond the Wall", "Beyond render failed", |a, _| Box::pin(beyond_render::check(a))),
    windowed("--village-cinematic-render-check", "draws the village scenes", "Village cinema render failed", |a, _| Box::pin(village::cinema::render_check(a))),
    windowed("--village-gesture-render-check", "draws the gnome's gestures", "Village gesture check failed", |a, _| Box::pin(village::cinema::gnome3::render(a))),
    windowed("--visibility-check", "actors are seen across scenes and levels", "Visibility regression failed", |a, r| Box::pin(visibility(a, &r.options))),
    windowed("--village-machinery-render-check", "draws the village machinery", "Village machinery render failed", |a, _| Box::pin(village::machinery_render::check(a))),
    windowed("--progression-render-check", "draws progression fixtures", "Progression render failed", |a, _| Box::pin(progression_render::check(a))),
    windowed("--opening-audit-check", "audits the opening on screen", "Opening audit failed", |a, _| Box::pin(npc::opening_check::check(a))),
    windowed("--dice-watch-render-check", "draws Demon Dice and Pocket Watch", "Dice/Watch render failed", |a, _| Box::pin(weapons::dice_watch_check::render(a))),
    windowed("--pandemonium-render-check", "draws Pandemonium", "Pandemonium render failed", |a, _| Box::pin(pandemonium_render::check(a))),
    windowed("--pandemonium-machinery-render-check", "draws Pandemonium machinery", "Pandemonium machinery render failed", |a, _| Box::pin(pandemonium_render::check_machinery(a))),
    windowed("--ladybug-render-check", "draws ladybug poses", "Ladybug render check failed", |a, _| Box::pin(ladybug::render_check(a))),
    windowed("--dice-render-check", "draws Demon Dice", "Dice render check failed", |a, _| Box::pin(dice::render_check(a))),
    windowed("--school2-render-check", "draws the second school visit", "School two render check failed", |a, _| Box::pin(school2::check_render(a))),
    windowed("--school-render-check", "draws the first school visit", "School render check failed", |a, _| Box::pin(school::check_render(a))),
    headless("--swim-check", "liquid volumes and swimming", |a, _| swim_check::check(a)),
    windowed("--swim-render-check", "draws swimming", "Swimming presentation check failed", |a, _| Box::pin(water_art::check(a))),
    windowed("--loot-render-check", "draws dropped items", "Dropped item render check failed", |a, _| Box::pin(loot_art::check(a))),
    windowed("--render-check", "occlusion on the GPU", "Render check failed", |_, _| Box::pin(render::check_depth())),
    headless("--fidelity-check", "rendering references in the data", |a, _| sky_check::check(a)),
    windowed("--fidelity-render-check", "staged rendering checks", "Fidelity render check failed", |a, _| Box::pin(sky_check::render_check(a))),
    windowed("--water-render-check", "draws water", "Fidelity render check failed", |a, _| Box::pin(water_check::check(a))),
    windowed("--render-fx-check", "draws transparency and effects", "Fidelity render check failed", |a, _| Box::pin(transparency_check::check(a))),
    windowed("--billboard-check", "draws billboards", "Fidelity render check failed", |a, _| Box::pin(billboard_check::check(a))),
    Check {
        flag: "--sky-performance-check",
        help: "times sky drawing",
        run: Run::Uncapped("Fidelity render check failed", |a, _| Box::pin(sky_performance_check::check(a))),
    },
    windowed("--fidelity-corpus-check", "loads and draws every map", "Fidelity render check failed", |a, _| Box::pin(sky_check::corpus_check(a))),
    windowed("--level-swap-check", "replaces levels, actors and effects on the GPU", "Level swap check failed", |a, r| Box::pin(viewer::check_level_swaps(a, &r.options))),
    windowed("--death-retry-check", "full rollback on retry after death", "Death retry check failed", |a, _| Box::pin(recovery::retry_check::check(a))),
    headless("--audio-test", "plays the selected map's sound on the output", |a, r| audio_check::test_output(a, &r.options.map)),
    headless("--audio-regression-test", "audio output regressions", |a, _| audio_check::output(a)),
    MOVIE,
];

/// As `CAPTURE_RULED`, and only once `--map` names a map the data holds.
pub const MAP_RULED: &[Check] = &[
    headless("--inspect", "describes the selected level", |a, r| inspect(a, &r.options.map)),
    headless("--physics-check", "a walking and jumping route on the selected map", |a, r| physics(a, &r.options.map)),
];

/// Every entry of the tables.
pub fn all() -> impl Iterator<Item = &'static Check> {
    [OVER_LEVELS, PLAIN, CAPTURE_RULED, MAP_RULED].into_iter().flatten()
}

/// The check a command-line flag names.
pub fn find(flag: &str) -> Option<&'static Check> {
    all().find(|c| c.flag == flag)
}

/// Whether the check is one of this table's.
pub fn among(table: &[Check], check: &Check) -> bool {
    table.iter().any(|c| c.flag == check.flag)
}

impl Check {
    /// Runs it. A windowed check that fails ends the process with code 1.
    pub fn start(&'static self, mut assets: Assets, mut request: Request) -> Result<()> {
        let mut config = crate::platform::config();
        let (failed, run) = match self.run {
            Run::Headless(run) => return run(&mut assets, &mut request),
            Run::Windowed(failed, run) => (failed, run),
            Run::Uncapped(failed, run) => {
                config.miniquad_conf.platform.swap_interval = Some(0);
                (failed, run)
            }
        };
        macroquad::Window::from_config(config, async move {
            if let Err(e) = run(&mut assets, &mut request).await {
                eprintln!("{failed}: {e:#}");
                std::process::exit(1);
            }
        });
        Ok(())
    }
}

async fn movie(assets: &mut Assets, request: &Request) -> Result<()> {
    macroquad::prelude::prevent_quit();
    let ui = ui::Ui::load(assets)?;
    let mut audio = audio::Audio::new(request.options.no_audio, request.options.audio_capture.clone());
    let mut input = input::Input::default();
    let preferences = preferences::Preferences::load();
    movies::play(assets, &mut audio, &ui, &mut input, &preferences, &request.movie).await?;
    Ok(())
}

async fn visibility(assets: &mut Assets, options: &Options) -> Result<()> {
    character::check_visibility(assets).await?;
    viewer::check_level_entry(assets, options).await?;
    village::cinema::check(assets)?;
    village::cinema::visibility::check(assets).await?;
    village::cinema::render_check(assets).await?;
    fortress::check::check(assets)?;
    pandemonium::cinema::check(assets)?;
    fortress::check::render_check(assets).await?;
    pandemonium_render::check_cast(assets).await?;
    school_return::render_check(assets).await?;
    duchess_check::render(assets).await?;
    // Registered visits add their own fixtures after the legacy list.
    for VisibilityFixture { name, run } in levels::visibility() {
        println!("Visibility fixture {name}");
        run(assets).await?;
    }
    println!("PASS automated actor visibility suite");
    Ok(())
}

fn list(assets: &Assets) -> Result<()> {
    for map in assets.maps() {
        println!("{map}");
    }
    Ok(())
}

/// Loads every map with its collision, decodes every FTX image and reads the materials.
fn validate(assets: &mut Assets) -> Result<()> {
    let maps = assets.maps();
    let mut vertices = 0;
    let mut surfaces = 0;
    for name in &maps {
        let map = Bsp::parse(&assets.read(&format!("maps/{name}.bsp"))?)
            .with_context(|| name.clone())?;
        let world =
            collision::World::from_bsp(&map).with_context(|| format!("Collision in {name}"))?;
        for surface in &map.surfaces {
            if [1, 2, 3].contains(&surface.kind) {
                let (v, i) = map.triangulate(surface);
                anyhow::ensure!(
                    i.iter().all(|&i| (i as usize) < v.len()),
                    "Invalid generated index in {name}"
                );
            }
        }
        println!(
            "OK {name:16} {:6} vertices {:5} surfaces {:4} entities | {} solid brushes, {} patch facets",
            map.vertices.len(),
            map.surfaces.len(),
            map.entities.len(),world.brush_count,world.patch_count
        );
        vertices += map.vertices.len();
        surfaces += map.surfaces.len();
    }
    let textures = assets
        .names()
        .filter(|n| n.ends_with(".ftx"))
        .map(str::to_owned)
        .collect::<Vec<_>>();
    for name in &textures {
        texture::decode_ftx(&assets.read(name)?).with_context(|| name.to_owned())?;
    }
    let materials = texture::read_materials(assets)?;
    println!(
        "PASS: {} maps, {vertices} vertices, {surfaces} surfaces, {} FTX images, {} materials.",
        maps.len(),
        textures.len(),
        materials.len()
    );
    Ok(())
}

fn physics(assets: &mut Assets, map: &str) -> Result<()> {
    let map = Bsp::parse(&assets.read(&format!("maps/{map}.bsp"))?)?;
    movement_check::check_map(&map)
}

fn inspect(assets: &mut Assets, name: &str) -> Result<()> {
    let map = Bsp::parse(&assets.read(&format!("maps/{name}.bsp"))?)?;
    println!("Map: {}\nFormat: FAKK 42\nArchives: {}\nVertices: {}\nSurfaces: {} (world: {})\nEntities: {}\nLightmaps: {}\nSpawn: {:?}",name,assets.pack_count(),map.vertices.len(),map.surfaces.len(),map.world_surfaces.len(),map.entities.len(),map.lightmaps.len()/49152,map.spawn());
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::BTreeSet;

    #[test]
    fn every_flag_is_named_once_and_described() {
        let mut seen = BTreeSet::new();
        for check in all() {
            assert!(check.flag.starts_with("--"), "{}", check.flag);
            assert!(!check.help.trim().is_empty(), "{} has no help", check.flag);
            assert!(seen.insert(check.flag), "{} is named twice", check.flag);
            assert!(levels::find_check(check.flag).is_none(), "{} is also a level's", check.flag);
        }
        assert!(find(MOVIE.flag).is_some());
        assert!(find("--no-such-check").is_none());
    }

    /// The gate's lists (`tools/alice_checks.py`) name only checks that exist.
    #[test]
    fn every_check_the_gate_lists_is_known() {
        let script = include_str!("../../../tools/alice_checks.py");
        let mut listed = 0;
        for block in script.split("\"\"\"").skip(2) {
            for word in block.split_whitespace().take_while(|w| w.contains('-')) {
                for step in word.split('+') {
                    let flag = format!("--{}", step.split(',').next().unwrap_or(step));
                    if flag.ends_with("-check") || flag.ends_with("-read") || flag.ends_with("-write") {
                        listed += 1;
                        assert!(find(&flag).is_some() || levels::find_check(&flag).is_some(), "{flag}");
                    }
                }
            }
        }
        assert!(listed > 200, "only {listed} read from the script");
    }
}
