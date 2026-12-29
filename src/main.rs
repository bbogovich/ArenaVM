mod animation_events;
mod arena;
mod assets;
mod audio;
mod background;
mod bink;
mod bsp;
mod cinema;
mod collision;
mod dds;
mod decorations;
mod entity;
mod environment;
mod frame_profile;
mod games;
mod input;
mod ledge;
mod light_grid;
mod lighting;
mod look;
mod materials;
mod model_detail;
mod movement;
mod movie;
mod particles;
mod parts;
mod platform;
mod preferences;
mod render;
mod render_fx;
mod rope;
mod setup;
mod skeletal;
mod sky;
mod tan;
mod texture;
mod traversal;
mod visibility;
mod water;

use anyhow::Result;

fn main() {
    background::from_environment();
    if let Err(error) = run() {
        eprintln!("ArenaVM: {error:#}");
        std::process::exit(1);
    }
}

fn run() -> Result<()> {
    // A drive read from a file (`ARENAVM_DRIVE=@path`) is found from where the command was given,
    // before the working folder moves to the game's home.
    if let Some(path) = std::env::var("ARENAVM_DRIVE").ok().and_then(|v| v.strip_prefix('@').map(str::to_owned)) {
        if let Ok(full) = std::fs::canonicalize(path.trim()) {
            std::env::set_var("ARENAVM_DRIVE", format!("@{}", full.display()));
        }
    }
    platform::init_working_dir()?;
    // The set-up window's own questions, the same for every game.
    if setup::command()? {
        return Ok(());
    }
    // Data check and import commands for the setup helpers, where the game has them. They come
    // before any data is opened, so the game is the one assumed until then.
    if let Some(command) = games::active().rules.setup_command {
        if command()? {
            return Ok(());
        }
    }
    if arena::command()? {
        return Ok(()); // a game other than Alice; Alice keeps the path below
    }
    games::alice::run()
}
