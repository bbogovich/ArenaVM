//! The game path for everything that isn't Alice. Alice keeps the Looking Glass game code in
//! `games/alice/`; this module is reached first and hands back when the data is Alice's.
pub mod actors;
pub mod approach;
pub mod drive;
pub mod extract;
pub mod gameplay;
pub mod gltf;
pub mod models;
pub mod movers;
pub mod teleports;
pub mod options;
pub mod radar;
pub mod rows;
pub mod script;
pub mod bindings;
pub mod crash;
pub mod ui;
pub mod ui_model;
pub mod viewer;
use crate::assets::Assets;
use crate::bsp::Bsp;
use crate::games;
use anyhow::{Context, Result};
use std::path::PathBuf;

/// Everything a command can ask of this path. Unknown flags stop it, so Alice's own option
/// parser reports them as it always has.
#[derive(Default)]
pub struct Args {
    pub data: Option<PathBuf>,
    pub map: Option<String>,
    pub check: bool,
    pub list: bool,
    pub capture: Option<PathBuf>,
    pub frames: Option<u64>,
    pub at: Option<[f32; 5]>,
    pub no_audio: bool,
    pub fly: bool,
    /// Load and draw every map through the GPU path, writing one capture per map here.
    pub sweep: Option<PathBuf>,
    /// Explain how one TIKI definition loads.
    pub explain: Option<String>,
    /// Drop a player into every map and let them land, with no window.
    pub walk_check: bool,
    pub script_check: bool,
    /// Read every level script of a game that has a machine of its own for them.
    pub level_script_check: bool,
    pub save_check: bool,
    pub fight_check: Option<String>,
    pub visit_check: Option<String>,
    pub path_check: Option<String>,
    /// Print a map of floor heights over an area, to plan a drive.
    pub floor_map: Option<String>,
    /// List where a player can stand and shoot a point, to find how a target is reached.
    pub sight_check: Option<String>,
    /// Print the path-node route between two points, as drive steps.
    pub route_check: Option<String>,
    /// `--extract map|model|files <name>`: export instead of playing.
    pub extract: Option<(String, String)>,
    pub out: Option<PathBuf>,
    pub relight: bool,
    pub anims: Vec<String>,
    pub scale: Option<f32>,
}

fn parse() -> Result<Option<Args>> {
    let mut parsed = Args::default();
    let mut args = std::env::args().skip(1);
    while let Some(arg) = args.next() {
        match arg.as_str() {
            "--data" => parsed.data = Some(args.next().context("--data requires a folder")?.into()),
            "--map" => parsed.map = Some(args.next().context("--map requires a name")?),
            "--arena-check" => parsed.check = true,
            "--arena-walk-check" => parsed.walk_check = true,
            "--arena-script-check" => parsed.script_check = true,
            "--arena-level-script-check" => parsed.level_script_check = true,
            "--arena-save-check" => parsed.save_check = true,
            "--arena-fight-check" => parsed.fight_check = args.next().map(|v| v.to_string()),
            "--arena-path-check" => parsed.path_check = args.next(),
            "--arena-floor-map" => parsed.floor_map = args.next(),
            "--arena-sight-check" => parsed.sight_check = args.next(),
            "--arena-route-check" => parsed.route_check = args.next(),
            "--arena-visit-check" => parsed.visit_check = args.next().map(|v| v.to_string()),
            "--list" => parsed.list = true,
            "--capture" => parsed.capture = Some(args.next().context("--capture requires a path")?.into()),
            "--frames" => parsed.frames = Some(args.next().context("--frames requires a count")?.parse()?),
            "--view-from" => {
                let text = args.next().context("--view-from requires \"x y z yaw pitch\"")?;
                let v = text.split_whitespace().map(str::parse).collect::<Result<Vec<f32>, _>>()?;
                anyhow::ensure!(v.len() == 5, "--view-from requires \"x y z yaw pitch\"");
                parsed.at = Some([v[0], v[1], v[2], v[3], v[4]]);
            }
            "--no-audio" => parsed.no_audio = true,
            "--fly" => parsed.fly = true,
            "--extract" => {
                let kind = args.next().context("--extract needs map, model or files")?;
                let name = if kind == "files" {
                    String::new()
                } else {
                    args.next().context("--extract needs a name, or all")?
                };
                parsed.extract = Some((kind, name));
            }
            "--out" => parsed.out = Some(args.next().context("--out requires a folder")?.into()),
            "--lighting" => {
                let mode = args.next().context("--lighting needs original or relight")?;
                anyhow::ensure!(matches!(mode.as_str(), "original" | "relight"), "--lighting needs original or relight");
                parsed.relight = mode == "relight";
            }
            "--anims" => {
                parsed.anims = args.next().context("--anims needs a comma-separated list")?
                    .split(',').map(str::to_owned).collect();
            }
            "--unit-scale" => {
                parsed.scale = Some(args.next().context("--unit-scale needs metres per unit")?.parse()?);
            }
            "--arena-model" => parsed.explain = Some(args.next().context("--arena-model requires a TIKI path")?),
            "--arena-sweep" => parsed.sweep = Some(args.next().context("--arena-sweep requires a folder")?.into()),
            _ => return Ok(None),
        }
    }
    Ok(Some(parsed))
}

fn configured_data() -> Option<PathBuf> {
    std::fs::read_to_string("private/data-path.txt")
        .ok()
        .map(|p| PathBuf::from(p.trim()))
        .filter(|p| !p.as_os_str().is_empty())
}

/// True when this path handled the run.
pub fn command() -> Result<bool> {
    let Some(args) = parse()? else { return Ok(false) };
    let Some(data) = args.data.clone().or_else(configured_data) else { return Ok(false) };
    let Ok(mut assets) = Assets::open(&data) else { return Ok(false) };
    let profile = games::detect(&mut assets)?;
    if profile.rules.plays_elsewhere && args.extract.is_none() {
        return Ok(false);
    }
    games::activate(profile);
    assets.localise(profile.rules.files.language);
    if let Some((kind, name)) = &args.extract {
        let options = extract::Options {
            out: args.out.clone().context("--extract needs --out <folder>")?,
            lighting: if args.relight { extract::Lighting::Relight } else { extract::Lighting::Original },
            anims: args.anims.clone(),
            scale: args.scale.unwrap_or(0.0254),
        };
        return extract::run(&mut assets, kind, name, &options).map(|_| true);
    }
    if args.list {
        for map in maps(&assets) {
            println!("{map}");
        }
        return Ok(true);
    }
    if args.check {
        return check(&mut assets).map(|_| true);
    }
    if args.save_check {
        return script::save_check(&mut assets).map(|_| true);
    }
    if let Some(spec) = &args.floor_map {
        return script::floor_map(&mut assets, spec).map(|_| true);
    }
    if let Some(spec) = &args.route_check {
        return script::route_check(&mut assets, spec).map(|_| true);
    }
    if let Some(spec) = &args.sight_check {
        return script::sight_check(&mut assets, spec).map(|_| true);
    }
    if let Some(spec) = &args.path_check {
        return script::path_check(&mut assets, spec).map(|_| true);
    }
    if let Some(map) = &args.visit_check {
        return script::visit_check(&mut assets, map).map(|_| true);
    }
    if let Some(map) = &args.fight_check {
        let weapon = profile.rules.check_weapon.context("this game names no weapon for the fight check")?;
        return script::fight_check(&mut assets, map, weapon).map(|_| true);
    }
    if args.script_check {
        return script::check(&mut assets).map(|_| true);
    }
    if args.level_script_check {
        let scripts = profile.rules.level_scripts.context("this game has no level scripts of its own kind")?;
        return (scripts.check)(&mut assets).map(|_| true);
    }
    if args.walk_check {
        return viewer::walk_check(&mut assets).map(|_| true);
    }
    if let Some(path) = &args.explain {
        models::explain(&mut assets, path)?;
        return Ok(true);
    }
    macroquad::Window::from_config(viewer::config(), async move {
        if let Err(error) = viewer::run(assets, args).await {
            eprintln!("ArenaVM: {error:#}");
            std::process::exit(1);
        }
    });
    Ok(true)
}

/// Every map, those in folders too (Elite Force's `tour/deck01`).
pub fn maps(assets: &Assets) -> Vec<String> {
    assets
        .names()
        .filter_map(|n| n.strip_prefix("maps/")?.strip_suffix(".bsp").map(str::to_owned))
        .collect()
}

/// Load every map and every material it names, with no window. A failure names the map.
fn check(assets: &mut Assets) -> Result<()> {
    let specs = crate::texture::read_materials(assets)?;
    let mut failed = 0;
    let (mut named, mut found) = (0usize, 0usize);
    let names = maps(assets);
    for name in &names {
        let result = (|| -> Result<(usize, usize)> {
            let map = Bsp::parse(&assets.read(&format!("maps/{name}.bsp"))?)?;
            let world = crate::collision::World::from_bsp(&map)?;
            let _ = world;
            let mut seen = (0, 0);
            for shader in &map.shaders {
                seen.0 += 1;
                seen.1 += crate::texture::resolve(assets, &shader.name, &specs).is_some() as usize;
            }
            println!(
                "OK {name:<34} {:>7} vertices {:>6} surfaces {:>5} entities {:>4}/{:<4} materials",
                map.vertices.len(), map.surfaces.len(), map.entities.len(), seen.1, seen.0
            );
            Ok(seen)
        })();
        match result {
            Ok(seen) => {
                named += seen.0;
                found += seen.1;
            }
            Err(error) => {
                failed += 1;
                println!("FAIL {name}: {error:#}");
            }
        }
    }
    println!("{} maps, {failed} failed; {found} of {named} map materials resolve to an image", names.len());
    models::census(assets)?;
    anyhow::ensure!(failed == 0, "{failed} maps failed to load");
    Ok(())
}
