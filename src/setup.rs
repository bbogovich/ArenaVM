//! What every game's set-up uses: where the player's data is configured and writing that down,
//! what each game says about itself in the set-up window, and whether a folder holds a game.
//! The window (`macos/SetupHelper`) is a thin front over these; it names no game itself.
use anyhow::{Context, Result};
use serde_json::json;
use std::fs;
use std::path::{Path, PathBuf};

/// The folder written in `private/data-path.txt`, if one is.
pub fn configured_base(root: &Path) -> Option<PathBuf> {
    let text = fs::read_to_string(root.join("private/data-path.txt")).ok()?;
    let path = PathBuf::from(text.trim());
    (!text.trim().is_empty()).then(|| {
        if path.is_absolute() {
            path
        } else {
            root.join(path)
        }
    })
}

/// Whether the configured data can be played: there is a configured folder, and the running game
/// finds in it what it needs.
pub fn configured_ok(root: &Path) -> bool {
    configured_base(root).is_some_and(|base| crate::games::active().rules.data_ready.is_none_or(|ready| ready(&base)))
}

/// A name in `dir` that nothing else is using.
pub fn unique(dir: &Path, prefix: &str) -> PathBuf {
    let nanos = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |d| d.as_nanos());
    dir.join(format!("{prefix}{:x}{:x}", nanos, std::process::id()))
}

/// Write `text` to `path` through a temporary file and rename, so readers never see half a file.
#[cfg_attr(not(target_os = "macos"), allow(dead_code))]
pub fn save_text(path: &Path, text: &str) -> Result<()> {
    let temp = unique(path.parent().context("no parent folder")?, ".tmp-");
    fs::write(&temp, text)?;
    fs::rename(&temp, path).inspect_err(|_| {
        let _ = fs::remove_file(&temp);
    })?;
    Ok(())
}

/// What a game's package says about it in the set-up window.
pub struct Listing {
    /// The package's `Profile::slug`.
    pub slug: &'static str,
    pub name: &'static str,
    /// How much of it can be played.
    pub playable: &'static str,
    pub sale: Sale,
    /// Whether the game's set-up commands offer a download of it.
    pub download: bool,
    /// The package's own check of a folder with its game: the folder to remember, or why not.
    pub check: Option<fn(&Path) -> std::result::Result<PathBuf, String>>,
}

/// Where a copy can be had.
pub enum Sale {
    /// The game's page at a shop.
    Shop(&'static str),
    /// The words that say it isn't on sale.
    NotSold(&'static str),
}

/// A folder that holds a game the engine can start.
#[derive(Debug)]
pub struct Found {
    pub name: &'static str,
    pub folder: PathBuf,
}

/// The game in `folder`, told as at start-up (R-GEN-005.C4), and passed by its package's own
/// check; or why the folder can't be used.
pub fn recognise(folder: &Path) -> std::result::Result<Found, String> {
    let shown = folder.display();
    if !folder.is_dir() {
        return Err(format!("{shown} is not a folder."));
    }
    let profile = crate::assets::Assets::open(folder)
        .and_then(|mut assets| crate::games::detect(&mut assets))
        .map_err(|error| format!("No supported game in {shown}: {error:#}"))?;
    let listing = crate::games::LISTINGS.iter().find(|listing| listing.slug == profile.slug);
    let folder = match listing.and_then(|listing| listing.check) {
        Some(check) => check(folder)?,
        None => folder.canonicalize().map_err(|error| format!("Cannot read {shown}: {error}"))?,
    };
    // Data of a map format the engine draws that no package claims has no listing.
    Ok(Found { name: listing.map_or(profile.label, |listing| listing.name), folder })
}

/// Whether a start opens the set-up window: a plain start of an app with no game inside that
/// remembers no folder that exists, or with Option held.
#[cfg_attr(not(target_os = "macos"), allow(dead_code))]
pub fn opens_window(game_inside: bool, plain: bool, remembered: bool, option_held: bool) -> bool {
    !game_inside && plain && (option_held || !remembered)
}

/// Remember the folder the window was left with when the player chose to play. A folder without
/// a game is not written down.
#[cfg_attr(not(target_os = "macos"), allow(dead_code))]
pub fn remember(root: &Path, chosen: Option<&str>) -> Result<()> {
    let chosen = chosen.map(str::trim).filter(|path| !path.is_empty()).context("No game folder was chosen.")?;
    let found = recognise(Path::new(chosen)).map_err(anyhow::Error::msg)?;
    save_text(&root.join("private/data-path.txt"), &format!("{}\n", found.folder.display()))
}

/// The window's list of games.
fn games_list() -> serde_json::Value {
    let games: Vec<_> = crate::games::LISTINGS
        .iter()
        .map(|game| {
            let (shop, not_sold) = match game.sale {
                Sale::Shop(page) => (Some(page), None),
                Sale::NotSold(words) => (None, Some(words)),
            };
            json!({ "name": game.name, "playable": game.playable, "shop": shop, "not_sold": not_sold, "download": game.download })
        })
        .collect();
    json!({ "games": games })
}

/// What the window says about a folder.
fn verdict(folder: &Path) -> serde_json::Value {
    match recognise(folder) {
        Ok(found) => json!({ "ok": true, "folder": found.folder.display().to_string(), "download": crate::games::LISTINGS.iter().any(|game| game.download && game.name == found.name),
            "message": format!("{} found in {}", found.name, found.folder.display()) }),
        Err(reason) => json!({ "ok": false, "folder": null, "download": false, "message": reason }),
    }
}

/// The window's commands: `--setup-games` lists the games, `--setup-folder [folder]` says what a
/// folder holds, or the remembered one. True when the run was one of them.
pub fn command() -> Result<bool> {
    let mut args = std::env::args_os().skip(1);
    let answer = match args.next().as_deref().and_then(|arg| arg.to_str()) {
        Some("--setup-games") => games_list(),
        Some("--setup-folder") => {
            let folder = args.next().map(PathBuf::from).or_else(|| configured_base(Path::new(".")).filter(|folder| folder.is_dir()));
            folder.map_or(serde_json::Value::Null, |folder| verdict(&folder))
        }
        _ => return Ok(false),
    };
    println!("{answer}");
    Ok(true)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Write;

    fn temp(name: &str) -> PathBuf {
        let dir = unique(&std::env::temp_dir(), &format!("arenavm-window-{name}-"));
        fs::create_dir_all(&dir).unwrap();
        dir
    }

    /// A folder holding one archive with these files.
    fn folder(name: &str, files: &[(&str, &[u8])]) -> PathBuf {
        let dir = temp(name);
        let mut pack = zip::ZipWriter::new(fs::File::create(dir.join("pak0.pk3")).unwrap());
        for (path, bytes) in files {
            pack.start_file(*path, zip::write::FileOptions::default()).unwrap();
            pack.write_all(bytes).unwrap();
        }
        pack.finish().unwrap();
        dir
    }

    /// R-GEN-007 TC-1: every package is listed, with where its game can be had.
    #[test]
    fn every_package_says_where_to_get_its_game() {
        let packages: Vec<_> = fs::read_dir(Path::new(env!("CARGO_MANIFEST_DIR")).join("src/games"))
            .unwrap()
            .map(|entry| entry.unwrap().path())
            .filter(|path| path.is_dir())
            .collect();
        let listings = crate::games::LISTINGS;
        assert_eq!(listings.len(), packages.len());
        for game in listings {
            assert!(!game.name.is_empty() && !game.playable.is_empty(), "{}", game.slug);
            match game.sale {
                Sale::Shop(page) => assert!(page.starts_with("https://www.gog.com/en/game/"), "{page}"),
                Sale::NotSold(words) => assert!(!words.is_empty()),
            }
        }
        let shop = |slug: &str| listings.iter().find(|game| game.slug == slug).map(|game| match game.sale {
            Sale::Shop(page) => page,
            Sale::NotSold(words) => words,
        });
        assert_eq!(shop("ef2"), Some("https://www.gog.com/en/game/star_trek_elite_force_ii"));
        assert_eq!(shop("ef"), Some("https://www.gog.com/en/game/star_trek_voyager_elite_force"));
        assert_eq!(shop("alice"), Some("Not sold on its own today"));
        let printed = games_list();
        let printed = printed["games"].as_array().unwrap();
        assert_eq!(printed.len(), listings.len());
        for (row, game) in printed.iter().zip(listings) {
            assert_eq!((row["name"].as_str(), row["playable"].as_str()), (Some(game.name), Some(game.playable)));
            assert!(row["shop"].is_string() != row["not_sold"].is_string());
            assert_eq!(row["download"], game.slug == "alice");
        }
    }

    /// R-GEN-007 TC-2: each map format gives its game.
    #[test]
    fn a_folder_is_recognised() {
        let ef2 = folder("ef2", &[("maps/a.bsp", b"EF2!")]);
        let ef = folder("ef", &[("maps/a.bsp", b"IBSP"), ("real_scripts/a.ibi", b"")]);
        let stock = folder("q3", &[("maps/a.bsp", b"IBSP")]);
        for (dir, name) in [(&ef2, "Star Trek: Elite Force II"), (&ef, "Star Trek: Voyager \u{2013} Elite Force"), (&stock, "Quake 3 family data")] {
            let found = recognise(dir).unwrap();
            assert_eq!((found.name, &found.folder), (name, &dir.canonicalize().unwrap()));
            assert_eq!(verdict(dir)["message"], format!("{name} found in {}", found.folder.display()));
        }
        // The window's Play writes the folder down.
        let root = temp("root");
        fs::create_dir_all(root.join("private")).unwrap();
        remember(&root, Some(&format!("{}\n", ef2.display()))).unwrap();
        assert_eq!(configured_base(&root), Some(ef2.canonicalize().unwrap()));
        for dir in [ef2, ef, stock, root] {
            fs::remove_dir_all(dir).unwrap();
        }
    }

    /// R-GEN-007 TC-2: a folder without a supported game is turned down and not remembered.
    #[test]
    fn a_folder_is_turned_down() {
        let empty = temp("empty");
        let mapless = folder("mapless", &[("scripts/a.shader", b"")]);
        let unknown = folder("unknown", &[("maps/a.bsp", b"XXXX")]);
        // Alice by its map format, but not all of her: her own check says what is missing.
        let part = folder("part", &[("maps/a.bsp", b"FAKK")]);
        let root = temp("root");
        fs::create_dir_all(root.join("private")).unwrap();
        for (dir, reason) in [(&empty, "No PK3 archives"), (&mapless, "no maps"), (&unknown, "not a map format"), (&part, "")] {
            let said = recognise(dir).unwrap_err();
            assert!(said.contains(reason) && !said.is_empty(), "{said}");
            assert_eq!(verdict(dir)["ok"], false);
            assert!(remember(&root, dir.to_str()).is_err());
        }
        assert!(recognise(&part.join("pak0.pk3")).unwrap_err().contains("is not a folder"));
        assert_eq!(remember(&root, None).unwrap_err().to_string(), "No game folder was chosen.");
        assert!(!root.join("private/data-path.txt").exists());
        for dir in [empty, mapless, unknown, part, root] {
            fs::remove_dir_all(dir).unwrap();
        }
    }

    /// R-GEN-007 TC-3: what opens first.
    #[test]
    fn what_opens_first() {
        // (game inside, plain start, folder remembered and there, Option held) -> the window
        for (inside, plain, remembered, option, window) in [
            (false, true, false, false, true),
            (false, true, true, false, false),
            (false, true, true, true, true),
            (false, false, false, false, false),
            (true, true, false, false, false),
            (true, true, false, true, false),
        ] {
            assert_eq!(opens_window(inside, plain, remembered, option), window, "{inside} {plain} {remembered} {option}");
        }
    }
}
