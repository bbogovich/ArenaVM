# Architecture

ArenaVM is one Rust binary, `arenavm` (crate `arenavm`, `src/main.rs`). It holds two game paths
that share the format readers, renderer, collision and audio:

- **The Alice path**: Looking Glass's own game code, unchanged in purpose: hand-written level
  controllers, its own loop in `src/games/alice/viewer.rs`.
- **The arena path** (`src/arena/`): everything else. It runs each game's own data and scripts
  rather than code written per level.

Checked against `arenavm` at `46cb5bf`. Each subsystem page names the specification's `A-` elements
it realizes; the entry point and profiles are A-GEN-001.

## Architecture Overview

### Start-up: which path runs

```mermaid
flowchart TD
    M["main() → run()<br/>src/main.rs<br/>(ARENAVM_BACKGROUND;<br/>@ drive path made absolute)"] --> P["platform::init_working_dir()<br/>app bundle? set working folder, data path"]
    P --> S{"rules.setup_command()<br/>setup-helper commands?"}
    S -->|handled| X["exit"]
    S -->|no| A{"arena::command()<br/>src/arena/mod.rs"}
    A -->|"unknown flag, no data,<br/>or data unreadable"| L["Looking Glass option parser<br/>and loop (Alice)"]
    A -->|"profile.rules.plays_elsewhere (Alice)<br/>and not --extract"| L
    A -->|"EF2, Quake 3 family,<br/>or --extract"| G["games::activate(profile)"]
    G --> C{"which command?"}
    C -->|"--extract"| E["arena::extract::run"]
    C -->|"--arena-*-check, --list,<br/>--arena-model"| K["headless checks"]
    C -->|"otherwise"| V["macroquad window →<br/>arena::viewer::run (game loop)"]
```

### Data flow: from discs to a frame

```mermaid
flowchart LR
    D[("player's discs<br/>*.pk3 under base/")] --> AS["Assets<br/>assets.rs"]
    AS --> PR["games::detect<br/>Profile"]
    AS --> B["Bsp::parse<br/>bsp.rs"]
    AS --> MT["texture::read_materials<br/>materials.rs"]
    AS --> MD["arena::models / actors::rig<br/>TIKI, SKL/SKAN, TAN"]
    AS --> SC["script::compile_script<br/>lang.rs"]
    AS --> UI["arena::ui::Ui<br/>.urc, fonts, .loc"]
    AS --> AU["audio::Audio<br/>music, sounds, speech"]
    B --> SN["render::Scene<br/>batches, lightmaps"]
    B --> CW["collision::World<br/>brushes, patches"]
    B --> WD["script::world::World<br/>entities, triggers"]
    MT --> SN
    MD --> WD
    SC --> VM["script::vm::Vm<br/>threads"]
    VM <--> WD
    WD --> SN
    WD --> CW
    CW --> PL["movement::Player"]
    SN --> F["frame"]
    UI --> F
```

### Logic flow: one frame of the arena game loop

```mermaid
sequenceDiagram
    participant L as viewer::run
    participant UI as Ui (menus)
    participant P as Player / FixedClock
    participant W as World
    participant VM as Vm
    participant A as acting / brain
    participant R as Scene / render_fx
    L->>UI: input, open menus pause play
    L->>L: ARENAVM_DRIVE: Drive::tick adds its controls to the keys
    L->>P: crouch, ladder, Controls → clock.advance (120 Hz steps)
    P-->>L: landings → profile.hard_landing → World::hurt_at
    L->>W: set_skill, player_grounded, scan_target → scanned
    L->>W: tick_puzzle, arsenal::tick_dispensers, triggers fired by Use
    L->>W: arsenal::pull_trigger, tick_view
    L->>VM: script::step(dt)
    VM->>W: Host::command (entity and world commands)
    L->>W: World::tick (motion, binds, trigger volumes, use selection)
    L->>W: carried() moves the player with lifts (World::tick carries characters)
    L->>L: apply_collision if anything moved
    L->>A: acting::tick (clips, walking, speech, state machines)
    W-->>L: events: sound, dialog, music, doors
    L->>L: level change, death, saves, doors, teleports, exits
    L->>R: draw world, characters, HUD, overlay
```

## Subsystems

| Subsystem | Page | Main files | Elements |
|---|---|---|---|
| Asset VFS and pk3 mounting | [assets](assets.md) | `src/assets.rs` | A-GEN-002 |
| Game profiles | [game profiles](game-profiles.md) | `src/games/mod.rs` | A-GEN-001, A-EF2-001, A-EF-001 |
| BSP formats | [bsp](bsp.md) | `src/bsp.rs` | A-GEN-002 |
| Materials and rendering | [rendering](rendering.md) | `src/materials.rs`, `src/texture.rs`, `src/dds.rs`, `src/render.rs`, `src/render/`, `src/render_fx.rs`, `vendor/macroquad/` | A-GEN-003 |
| Collision and movement | [collision and movement](collision-movement.md) | `src/collision.rs`, `src/movement.rs` | A-GEN-004 |
| Models | [models](models.md) | `src/arena/models.rs`, `src/skeletal.rs`, `src/tan.rs`, `src/arena/actors/rig.rs`, `src/arena/gameplay.rs` | A-GEN-002, A-GEN-007 |
| Actors | [actors](actors.md) | `src/arena/actors/`, `src/arena/script/acting.rs`, `src/arena/script/brain.rs` | A-GEN-007 |
| Level scripts | [level scripts](level-scripts.md) | `src/arena/script/lang.rs`, `vm.rs`, `world.rs`, `mod.rs` | A-GEN-007 |
| Player arsenal and items | [arsenal](arsenal.md) | `src/arena/script/arsenal.rs`, `src/arena/script/fx.rs`, `src/arena/script/vehicle.rs` (since `7f46d71`) | A-GEN-007 |
| Interface | [ui](ui.md) | `src/arena/ui.rs`, `src/arena/ui_model.rs`, `src/arena/bindings.rs` | A-GEN-006 |
| Game loop | [game loop](game-loop.md) | `src/arena/viewer.rs`, `src/arena/viewer/`, `src/arena/movers.rs`, `src/arena/crash.rs` (since `22fdee4`) | A-GEN-006 |
| Saves | [saves](saves.md) | `src/arena/script/savestate.rs` | A-GEN-007 |
| Audio | [audio](audio.md) | `src/audio.rs`, `src/audio/` | A-GEN-005 |
| Extractor | [extractor](extractor.md) | `src/arena/extract.rs`, `src/arena/gltf.rs`, `tools/blender/` | A-GEN-008 |
| Platform layer | [platform](platform.md) | `src/platform/`, `macos/shim/` | A-GEN-006 |
| Inherited Alice code | [alice](alice.md) | `src/games/alice/` | A-ALICE-001 |
| Gate, app builder and source tools | [testing](../testing.md), [packaging](../build/packaging.md) | `scripts/check.sh`, `tools/` | A-GEN-009 |

Every module is listed with one line in the [code map](../code-map.md).

## Shared concepts

| Concept | Meaning |
|---|---|
| Units and axes | Quake units (about an inch), Z up. The extractor converts to glTF's Y-up metres (`gltf::Space`, default 0.0254 m per unit). |
| Profile | What a game *is*: speeds, body heights, falling damage. Never what happens in it. One is active per run (`games::active()`). |
| Entity | A map entity's key/value pairs (`Bsp::entities`), turned into `script::world::Ent` for play. Names are groups: a command to a name reaches every entity with it. |
| Inline model | A brush model `*N` in the map (doors, lifts, triggers). EF2 stores them around their entity's origin; `Bsp::parse` moves them into world space. |
| Placed model | A TIKI model an entity draws. Batch ids for these start at `world::PLACED_BASE` (1,000,000). |
| Thread | A running script function. Threads are cooperative: each runs until it waits. |
| Host | The VM's view of the world (`vm::Host`), implemented by `world::Binding`. |
| Event | What the world asks the game loop to do: play a sound or line, open a door, change music (`world::Event`). |
| Deferred command | A script command that belongs to a later phase. Accepted, counted, does nothing (`world::LATER`). |
| Check | A headless run over real data that prints a summary ([testing](../testing.md)). |

## Key Symbols

| Symbol | File | Role |
|---|---|---|
| `run` | `src/main.rs` | Start-up order: an `ARENAVM_DRIVE=@file` path made absolute (since `af83148`), platform, setup commands, arena path, then Alice |
| `arena::command` | `src/arena/mod.rs` | Parses arena options; true when the arena path handled the run |
| `arena::Args` | `src/arena/mod.rs` | Every option the arena path accepts |
| `games::detect`, `games::active` | `src/games/mod.rs` | Profile from the first map's magic; the running profile |
| `arena::viewer::run` | `src/arena/viewer.rs`, `src/arena/viewer/` | The arena game loop; installs the crash hook (`arena::crash::install`, since `22fdee4`) and keeps levels left by script level changes (since `c0ccc52`) |
| `games::alice::run` | `src/games/alice/mod.rs` | Alice's command line, then Looking Glass's loop (`src/games/alice/viewer.rs`) |

## API Reference

```rust
// src/arena/mod.rs
pub fn command() -> anyhow::Result<bool>;           // true: the arena path handled this run
pub fn maps(assets: &Assets) -> Vec<String>;        // map names under maps/, no subfolders

// src/games/mod.rs
pub fn detect(assets: &mut Assets) -> Result<Profile>;
pub fn activate(profile: Profile);
pub fn active() -> Profile;                          // Alice unless activated
```

## Debugging

| Symptom | Look at |
|---|---|
| The Alice game opens instead of EF2 | `arena::command` returns `false` on any option it doesn't know, when no data path is given or configured, or when `Assets::open` fails. Check the flags and `--data`. |
| "is not a map format this engine knows" | `games::detect` read the first `maps/*.bsp` and its magic was not `FAKK`, `EF2!` or `IBSP`. |
| Anything in a level | Developer overlay (Caps Lock) and debug dump (F8): [developer overlay](../features/developer-overlay.md). |
| Whole-data regressions | The [gate](../testing.md#the-gate) and the [checks](../testing.md#checks-with-game-data). |
