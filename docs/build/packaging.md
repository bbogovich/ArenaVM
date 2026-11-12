# Packaging

How an ArenaVM app is made. Apps are for the player's own computer. **An app built with game
data inside is never distributed**: it contains the rights holders' content.

## The bundle tool

`tools/build_bundle.py` (Python standard library only) builds the engine and wraps it in a macOS
app for one game.

```sh
python3 tools/build_bundle.py --game ef2 --data "../games/Elite Force 2"
python3 tools/build_bundle.py --game alice --data ../../LookingGlass-Mac/Alice1
python3 tools/build_bundle.py --game ef2 --no-data
```

| Option | Meaning |
|---|---|
| `--game ef2\|alice\|q3` | Which game the app is for. Written to `Resources/game-id.txt`. |
| `--data <folder>` | The folder the discs were copied into. Every `base` folder holding `.pk3` files is copied into the app. |
| `--no-data` | No game inside; the app asks for the folder on first launch. |
| `--skip-build` | Reuse the last release build. |

Exactly one of `--data` and `--no-data` is required.

## What it does

```mermaid
flowchart TD
    A["cargo build --release --target aarch64-apple-darwin<br/>MACOSX_DEPLOYMENT_TARGET=26.0"] --> B["ArenaVM/dist/ArenaVM-game-version.app"]
    B --> C["Contents/MacOS/arenavm"]
    B --> D["Resources/game-id.txt"]
    B --> E{"--data?"}
    E -->|yes| F["Resources/game-data/base/ (cp -c clones)<br/>Resources/LOCAL-USE-ONLY.txt"]
    E -->|no| G["name ends -nodata"]
    B --> H["Resources/arenavm_tools.py<br/>LICENSE-MIT, THIRD_PARTY_NOTICES.txt"]
    B --> I["Info.plist"]
    I --> J["xattr -cr; codesign --force --sign -; codesign --verify --strict"]
```

| Step | Detail |
|---|---|
| Version | Read from `version` in `Cargo.toml`. The app is `ArenaVM-<game>-<version>.app`, or `...-nodata.app`. |
| Game data | `copy_game` clones each file with `cp -c` (an APFS clone, so almost no disk is used). It skips dot files and `savegame`/`saves` folders, and stops if two discs hold the same path. |
| Notice | With data, `LOCAL-USE-ONLY.txt` says the app is for its owner's use and must not be shared. |
| Info.plist | Bundle id `io.github.bbogovich.arenavm.<game>`, arm64 only, `GCSupportsControllerUserInteraction` for controllers. |
| Signing | **Ad hoc** (`codesign --sign -`), after clearing extended attributes. There is no developer certificate and no notarisation: the app runs on the machine that built it. |
| Vendored macroquad | `cargo build` uses the patched copy in `vendor/macroquad` through `[patch.crates-io]` ([setup](setup.md#the-vendored-macroquad)); the bundle tool needs no change. The `THIRD_PARTY_NOTICES.txt` copied into the app notes the modified copy (since `8c969d5`). |

Output goes to `ArenaVM/dist`, outside the repository.

## How the app finds its data

`platform::arena_bundle` (`src/platform/mod.rs`) runs first at start-up when
`Resources/game-id.txt` exists:

| Situation | Result |
|---|---|
| Working folder | `~/Library/Application Support/ArenaVM/<game>` (or `ARENAVM_HOME`) |
| App has `Resources/game-data/base` | That path is written to `private/data-path.txt` |
| App has no data, plain launch, nothing configured | A folder chooser (AppleScript `choose folder`) asks for the discs |

Saves and settings live per game outside the app, so every version of a game's app shares them.

## Version numbers

Each phase ends with a versioned app; the version is the `Cargo.toml` version, raised per phase or
fix (see [implementation status](../implementation-status.md)).

| Phase | Version |
|---|---|
| 0 Fork | 0.1.0 |
| 1 Disc and world | 0.2.0 |
| 2 Models | 0.3.0 |
| 3 Extractor | 0.4.0 |
| 4 Walk | 0.5.x |
| 5 Scripts | 0.6.0 |
| 6 Actors | 0.7.0 |
| 7 Game | 0.8.x, then 0.9.x (now 0.9.5, at `a74249e`; the local app is `dist/ArenaVM-ef2-0.9.5.app`, built from `a74249e`. 0.9.4's, `dist/ArenaVM-ef2-0.9.4.app`, is built, from `9da9435`; 0.9.3's, `dist/ArenaVM-ef2-0.9.3.app`, is built, from `04bf04d`; 0.9.2's, `dist/ArenaVM-ef2-0.9.2.app`, is built, from `d4db4b4`; 0.9.1's, `dist/ArenaVM-ef2-0.9.1.app`, is built, from `f9a3fd6`; 0.9.0's, `dist/ArenaVM-ef2-0.9.0.app`, is built, at `74c2911`; 0.8.9's, `dist/ArenaVM-ef2-0.8.9.app`, is built, at `0f63681`; 0.8.8's, `dist/ArenaVM-ef2-0.8.8.app`, at `2419813`) |
| 8 Modding | 0.9.0 was planned; the number went to Phase 7's mission 1 release, so Phase 8's is not yet decided ([DEV-14](../deviations/index.md#dev-14-version-090-used-before-phase-8)) |
| 9 More games | 1.0.0 (planned) |

## Other packaging tools (inherited)

| Tool | What it makes |
|---|---|
| `tools/build_macos.py` | Looking Glass's Alice app (`build/macos/Looking Glass.app`) with the Swift Setup helper from `macos/SetupHelper` |
| `tools/package_windows.py` | Looking Glass's Windows package |
| `tools/package_source.py` | Looking Glass's source archive, with `tools/check_source.py` checking the source boundary |

These are kept from Looking Glass and are not part of the ArenaVM app path.
