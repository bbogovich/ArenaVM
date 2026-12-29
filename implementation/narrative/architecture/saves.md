# Saves

Saved games for the arena path: the whole state of play as data. The level's own data rebuilds
everything else on load, so a save holds no game content beyond names, and is only as good as the
player's own discs. Plan phase: [7 Game](../implementation-plan/phase-7-game.md). File:
`src/arena/script/savestate.rs`, with glue in `src/arena/viewer/saves.rs`. Feature page:
[saves](../features/saves.md).

Alice's saves are Looking Glass's own, separate system (`src/games/alice/save.rs`, `src/games/alice/save_check.rs`).

**Items.** Realizes the saves of A-GEN-007 (M-GEN-001); implements R-GEN-004. Alice's saves are M-ALICE-001.

## Architecture Overview

### What a save holds

| Field | Contents |
|---|---|
| `version` | `1` (`VERSION`); a save of another version is refused |
| `map`, `label`, `time` | Where and when |
| `feet`, `yaw`, `pitch` | The player |
| `health`, `armor`, `weapons`, `current`, `ammo`, `clips` | The arsenal (weapons by path) |
| `objectives` | Shown, complete, failed |
| `level_vars`, `game_vars` | Script variables; `game_vars` since `ce446af` (`#[serde(default)]`, so older saves load) |
| `secrets`, `secret_areas` | Collectibles taken this game (`map x y z`) and `trigger_secret` areas found on this level; since `1bedc2a`, `#[serde(default)]` ([secrets](../features/secrets.md)) |
| `loops` | Sounds entities loop, by entity (`loopsound` until `stoploopsound` or `stopsound`); since `360c147`, `#[serde(default)]` |
| `branch` | A conversation choice still waiting for its answer (`World::branch`, a `Branch`); since `33c204b`, `#[serde(default)]` |
| `view_modes`, `view_mode` | The tricorder view modes the scripts made available, and the one in use; since `33c204b`, `#[serde(default)]` |
| `night_vision` | Whether night vision is on; since `7d1539a`, `#[serde(default)]` ([night vision](../features/night-vision.md)) |
| `kept` | Levels left by a script level change and kept to come back to, by map, each a whole `Save`; since `c0ccc52`, `#[serde(default)]` |
| `no_intermission` | The level's scripts called `noIntermission`, so the next change drops the kept levels; since `814ec67` |
| `start_threads` | Threads asked for but not yet started (a player start's arrival thread, when saved on arriving); since `c0ccc52`, `#[serde(default)]` |
| `gravity` | The gravity a level's `physicsvar` set, if any; restored only when set; since `ee84af6`, `#[serde(default)]` ([level gravity](../features/gravity.md)) |
| `vehicle` | The vehicle the player is in (`useentity`): entity, facing, view limits, weapon, locked, the weapon held before and the one given; since `7f46d71`, `#[serde(default)]`; `no_inventory` (`disableinventory`) since `1380a29`, `#[serde(default)]` ([turrets](../features/turrets.md)) |
| `cinematic`, `frozen` | World flags |
| `sky_origin`, `farplane` | The script's sky camera (by place in the entity list) and distance fog; since `481551e`, `#[serde(default)]`, applied only when set |
| `ai_held`, `death_thread`, `skip_thread` | `level_ai 0`'s hold on characters, and the threads for the player's death and a skipped scene; since issue #14, `#[serde(default)]` |
| `fade`, `letterbox`, `centerprint` | The screen's fade, letterbox bars and message, as far as they had got; since issue #14, `#[serde(default)]` |
| `vm` | `VmState`: every thread's frames, stack and wait |
| `ents` | Per entity `EntState`: name, class, place, rotation, flags, threads, target, keys, motion, binds (with the parent's rotation when last followed, `bound_turn`, since `9b80be6`; older saves load it unturned), durability, `ActorState` |
| `doors` | Per door: position, state, time left, locked, requested |
| `map_ents` | How many entities the map itself has (the rest were spawned) |

`ActorState` keeps the rig, scale, clip and time, facing, AI flag, health, actor type, state map,
tendencies, weapons, head target, a walk in progress, enemy, stage and state-machine variables;
since `7eb72a5` also `pushable` (`#[serde(default = "pushable")]`, true for older saves); since
`eaeb098` the named actor `flags` (`#[serde(default)]`, none for older saves) and
`cone_distance` (128 for older saves). Since `2fc2c6c` `EntState` keeps `required_means`
(`addrequireddamagemod`; `#[serde(default)]`).

Since issue #14 `EntState` also keeps what play gave the entity: `size` (`setsize`), `pickup`, `alpha_fade`,
`beam` (a transporter beam), `over_at`, `next_fire`, `inside` and `activator` (triggers), `speaking_until`,
`remark_until`, and a camera's `camera`, `camera_speed`, `orbit_height`, `watch`, `fov`, `fov_blend` and `ring` (the
path of a circling camera; other paths are laid out again from their nodes by `relay_paths`). `ActorState` keeps
`turn` and `scripted_until`, and its `scale` is applied also to a body the level already gave the character. All are
`#[serde(default)]`, so older saves load and these start afresh.

The player's feet are saved where they stand, and a moving thing where it is, with the rest of its move
(`73b7b3e`), so a rider goes on with the platform. Before `73b7b3e` a move was finished in the save, and
`1863f06` put a rider at the ride's end to match (`World::ride_remaining`, gone since).

Door state is saved as it is, so a save made before `4fb4bb2` keeps the door and brush state of
its time: `m3l1a`'s airlock clip solid and its doors closing after 3 s ([doors](../features/doors.md)).

### Data flow

```mermaid
flowchart LR
    W["World + Vm + Movers"] --> C["savestate::capture"]
    C --> S["Save"]
    S --> J["serde_json"]
    J --> T["<name>.tmp"] --> R["rename → <name>.json"]
    R --> F[("~/Library/Application Support/ArenaVM/<br/>saves/<game>/")]
    F --> RD["savestate::read (version check)"]
    RD --> LL["load_level(map) — fresh from the discs"]
    LL --> AP["savestate::apply + restore doors,<br/>camera and player"]
```

### Logic flow

```mermaid
flowchart TD
    Q["F5, a save button, or a level change"] --> B{"blocked?<br/>a script camera or a cinematic"}
    B -->|yes| N["'Can't save during a scene'"]
    B -->|no| C["capture: everything where it is,<br/>with moves and paths under way (73b7b3e);<br/>the viewmodel, the player's body and<br/>carried weapons left out"]
    C --> W["write (atomic rename)"]
    L["F9, a load button, the menu"] --> RD["read"]
    RD --> FL["load the map fresh"]
    FL --> AP["apply: drop the fresh arrival thread, queue the save's<br/>start_threads; entities, actors,<br/>variables (old saves sorted by name), secrets,<br/>waiting choice, view modes, sound loops, threads"]
    AP --> D["doors, camera, feet + 0.5"]
```

Names: `quick` (F5/F9), `auto` (written at every level change), names chosen on the save
screen, and since `c0ccc52` names a drive's `save <name>` step gives. `list` gives saves most
recent first. `ARENAVM_LOAD=<name>` (since `c0ccc52`) starts a run from a save through
`load_save`, before `--map` or the menu is considered.

`apply` replaces `World::start_threads` with the save's: loading a level queues its player
start's thread (`World::arrive`, see [spawn spots](../features/spawn-spots.md)), but a restored
level has already arrived, so only the saved threads run, with those the save was waiting to
start. Until `c0ccc52` `apply` cleared them, and a save made in the frame a level arrived lost
the arrival thread.

Since `c0ccc52` the game loop keeps levels left by a script level change as `Save`s
(`viewer::capture`) and restores one on return with `return_to`; `write_save` puts these
(`kept`) and the flags in every save it writes, and loading a save restores both into the loop.
A kept level is captured only when `blocked` is false. See
[levels kept across level changes](../features/kept-levels.md) and
[game loop](game-loop.md#level-changes-and-what-carries). Script-set death threads and group ids
(`killthread`, `setgroupid`, `groupdeaththread`) and spawner commands are entity keys, so they are
saved with `EntState`'s keys.

Since `bde9ede` the `playerbody` entity drawn in fixed-camera levels is, like the viewmodel,
saved as removed and without its actor; it is made again when needed
([fixed-camera levels](../features/fixed-camera-levels.md)). The secret count itself
(`g_secretcount`) is a setting, not part of a save, as is Elite Force II's skill level (`skill`).
The first Elite Force's saves hold the skill (`Save::skill`, since #58), since the map is loaded for it
([skill levels](../features/skill-levels.md#the-first-elite-force)).

Since `33c204b` `apply` restores `World::branch`, so a conversation choice that was waiting is
asked again: the game loop opens the choice screen whenever a choice waits and the screen isn't
open ([branching dialogue](../features/branching-dialogue.md)). `World::view_modes` and
`World::view_mode` come back with it; `tick_view` still ends the mode if the tricorder isn't in
hand ([tricorder view modes](../features/tricorder-view-modes.md)). `Branch` derives `Serialize`
and `Deserialize` for this.

Since `09d4e3d`, when `apply` re-creates an entity the level didn't have (something made in play)
whose `model` key names a `.tik` and which has no actor, it calls `acting::show_prop`, so the
item or static model is drawn again after loading ([rendering](rendering.md#models-made-in-play)).
Since `9060cfa`, a re-created entity of class `cinematic` (made by `createcinematic`, saved by its
name `cinematic:<name>` only) has its `.cin` read again (`World::read_cinematic`), so
`beginCinematic` plays after a load. Before, it had no cinematic data and `beginCinematic` did
nothing: `m3l2`'s transporter scene, which fades to black first, held the player there for good
([saves](../features/saves.md)).
The scene's skip thread (`World::skip_thread`, since `e212c35`) is saved since issue #14, though saves can't be
made during a scene.

## Added between 2fc2c6c and 7f62fbd

| Change | Where it is described |
|---|---|
| Followed paths and unfinished moves are kept (`73b7b3e`) | [saves](../features/saves.md) |
| Kept levels are dropped at a change after `noIntermission` | [levels kept across level changes](../features/kept-levels.md) |

## Key Symbols

| Symbol | Role |
|---|---|
| `Save`, `EntState`, `ActorState` | The record; `Save::branch`, `view_modes`, `view_mode` since `33c204b`; `night_vision` since `7d1539a`; `kept`, `start_threads` since `c0ccc52`, `no_intermission` since `814ec67` (`Save` derives `Clone` for `kept`); `gravity`, `vehicle` since `ee84af6`, `7f46d71`; `ActorState::pushable` since `7eb72a5` |
| `world::Branch` | A waiting conversation choice, saved as it is |
| `VERSION` | Save format version (1) |
| `blocked` | True while a script camera or cinematic runs |
| `capture`, `apply` | World to save; save into a freshly loaded level |
| `differences`, `empty_hands` | The save check's comparison (since issue #14): everything a save holds, captured before and after and compared field by field, with what is drawn and solid; then, a step later, held weapons and attached models |
| `home`, `folder` | `~/Library/Application Support/ArenaVM` (or `ARENAVM_HOME`); `<home>/saves/<game>` |
| `write`, `read`, `list` | Files |
| `Vm::snapshot`, `Vm::restore`, `VmState` | Script threads (in `vm.rs`) |
| `write_save`, `capture`, `load_save`, `restore`, `return_to` | Glue in `viewer/saves.rs`; `write_save` takes the kept levels and flags, `capture` makes a `Save` without writing it, `return_to` restores a kept level (since `c0ccc52`) |

## API Reference

```rust
pub fn blocked(world: &World) -> bool;
pub fn capture(world: &World, vm: Option<&Vm>, map: &str, feet: Vec3, yaw: f32, pitch: f32,
               doors: Vec<(f32, u8, f32, bool, bool)>) -> Save;
pub fn apply(save: &Save, world: &mut World, vm: Option<&mut Vm>, assets: &mut Assets);
pub fn differences(before: (&World, Option<&Vm>), after: (&World, Option<&Vm>)) -> anyhow::Result<Vec<String>>;  // issue #14
pub fn empty_hands(before: &World, after: &World) -> Vec<String>;
pub fn home() -> PathBuf;
pub fn folder() -> PathBuf;
pub fn write(save: &Save, name: &str) -> anyhow::Result<PathBuf>;
pub fn read(name: &str) -> anyhow::Result<Save>;
pub fn list() -> Vec<String>;
pub struct Save {
    // …
    #[serde(default)] pub branch: Option<super::world::Branch>,   // since 33c204b
    #[serde(default)] pub view_modes: Vec<String>,
    #[serde(default)] pub view_mode: String,
    #[serde(default)] pub night_vision: bool,   // 7d1539a
    #[serde(default)] pub kept: BTreeMap<String, Save>,                 // c0ccc52
    #[serde(default)] pub start_threads: Vec<(String, Option<usize>)>,  // c0ccc52
    #[serde(default)] pub gravity: Option<f32>,                         // ee84af6
    #[serde(default)] pub vehicle: Option<super::vehicle::Vehicle>,     // 7f46d71
    // …
}
```

## Debugging

| Symptom | Check |
|---|---|
| A level differs after loading | `--arena-save-check`: every level saved part way, restored into a fresh copy, compared, then run on. It names each entity and field that differs, up to 20 a level, and exits 1. State that no save holds is not compared: add it to `EntState` or `Save` first. |
| A level's set-up runs again after loading | `apply` drops the fresh level's arrival thread (since `1ffd7d8`) and queues only the save's `start_threads` (since `c0ccc52`). |
| An arrival thread doesn't run after loading an arrival save | The save's `start_threads`; a pre-`c0ccc52` save has none. |
| A level returned to comes back fresh, or comes back stale | The save's `kept` entry for it, and whether `noIntermission` was called before the change ([levels kept across level changes](../features/kept-levels.md)). |
| A looping sound missing or stuck after loading | The save's `loops` (entity index → sound path); a pre-`360c147` save has none. |
| Secrets taken this game lost after loading | The save's `secrets`; the overall count is in `settings.cfg`, not the save. |
| A conversation choice or view mode lost after loading | The save's `branch`, `view_modes` and `view_mode`; a pre-`33c204b` save has none. Unit test `a_waiting_choice_and_the_view_modes_are_saved`. |
| Story state lost after loading | Check the save's `game_vars`; a pre-`ce446af` save has them in `level_vars` under `game.` names, sorted on load. |
| "This save is from a different version" | `version` is not 1. |
| A scene after a load fades to black and never plays | Since `9060cfa` a cinematic object's `.cin` is read again on load; a missing file is counted as `missing cinematic <name>` in `World::unknown`. |
| Save refused | `blocked`: a camera or cinematic is running (by design for now). |
| Inspect a save | It is plain JSON in `<home>/saves/<game>/`. |
| Known gaps | No saving during scenes; a character's state machine restarts from its first state on load; since `73b7b3e` followed paths and unfinished moves are saved and go on after a load; upper-body clips, clip blends, drift, throws and a weapon's grown spread start afresh. |
