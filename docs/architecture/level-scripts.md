# Level scripts

ArenaVM runs each game's own level scripts: a compiler for the C-like `.scr` language of Ritual's
later games, a virtual machine of cooperative threads, and the world the scripts act on. No level
logic is written in the engine. Plan phase: [5 Scripts](../implementation-plan/phase-5-scripts.md).
Files:

| File | Role |
|---|---|
| `src/arena/script/lang.rs` | Lexer and parser straight to bytecode (`Program`, `Function`, `Op`). Written from the scripts themselves; names are case-insensitive |
| `src/arena/script/vm.rs` | `Vm`: runs threads until they wait; the `Host` trait for everything the VM doesn't own |
| `src/arena/script/world.rs` | `World`: entities, motion, triggers, camera, fades, dialogue timing, variables, events. `Binding` implements `Host` |
| `src/arena/script/mod.rs` | `start_level`, `step`, and the headless checks (`check`, `save_check`, `fight_check`, `visit_check`, `path_check`) |
| `src/arena/script/objectives.rs` | Objectives named in `global/objectiveslist.txt`, shown and completed by scripts |

## Architecture Overview

### Compiling

`lang::compile(path, read)` compiles one script and the files it includes, each include taken
once (the shared scripts include each other freely). A first pass collects every function and
global, so declaration order never matters. A function that fails to compile is recorded in
`Program::errors` and does nothing when called; the rest of the script still runs. Global
variables with initial values get an `init` function that runs before `main`.

Text is read as Windows-1252 (`ui::game_text`), as the game's files are.

Statements are `if`/`else`, `while`, `do … while ( … );`, `for`, `return`, `break`, `continue`,
declarations and expressions. `do` is a statement keyword only when a `{` follows it; the body
runs once before the first test, and `break` and `continue` work in it (`continue` goes to the
test). Until `3801d26` the compiler didn't know `do`, compiled the word as an expression and
the trailing `while` as a loop with an empty body, which spun until cut short by `BUDGET`.

### Running

```mermaid
flowchart LR
    SCR["maps/<map>.scr"] --> CO["compile_script → Program"]
    CO --> VM["Vm::new; start init; start main"]
    MAP["Bsp entities"] --> W["World::new(map)<br/>+ acting::place_cast"]
    VM -->|"Op::Host / Op::Method"| B["Binding (Host)"]
    B --> W
    W -->|"take_threads: trigger and use threads"| VM
    W --> EV["events: Sound, Dialog, Music,<br/>OpenDoor, CloseDoor, LockDoor,<br/>VertexClip, StopVoices"]
    W --> UIC["ui_commands"]
    W --> NL["next_level, player_warp"]
    EV & UIC & NL --> GL["game loop"]
```

### A thread's life

```mermaid
stateDiagram-v2
    [*] --> Ready: Vm::start(name) or World::take_threads
    Ready --> Running: Vm::step
    Running --> Waiting: Reply::Wait(Wake)
    Running --> Ready: over 10,000 ops (BUDGET): runaway, resumes next step
    Running --> [*]: function returns
    Waiting --> Ready: Time passed / entity motion done / speech done / thread done / condition holds
```

`Wake` is one of `Ready`, `Time(t)`, `Entity(id)` (its queued motion is done), `Thread(id)`,
`Dialog(id)` (it finished speaking) or `Condition(name)`. The world answers `Host::waiting`.

### Where a command goes

```mermaid
flowchart TD
    C["command(name, args) from a thread"] --> T{"entity in front?<br/>(Op::Method)"}
    T -->|"no (Op::Host)"| V{"VM builtin?<br/>wait, killthread, maths…"}
    V -->|yes| R["reply"]
    V -->|no| WC
    T -->|yes| M["Binding::method on that entity"]
    M --> G{"named entity, and not a get*/is*<br/>or once-only command?"}
    G -->|yes| GA["repeat on every entity with the same name"]
    M --> P1["arsenal::player_command ($player)"]
    P1 -->|None| P2["acting::command (characters)"]
    P2 -->|None| P3["entity commands in world.rs"]
    WC["world commands in Binding::command"]
    P3 & WC -->|unknown| L{"in LATER?"}
    L -->|yes| D["count in World::deferred, succeed"]
    L -->|no| U["count in World::unknown, succeed"]
```

A command aimed at a name that has no entity is skipped and counted in
`World::missing_targets`. Unknown commands succeed, so a level keeps running; the counts are
the worklist printed by `--arena-script-check`.

### Variables

| Prefix | Kept | Example use |
|---|---|---|
| `game.` | For the whole game: carried to the next level with the inventory, and saved | Mission and Enterprise-visit numbers, story choices |
| `level.` or none | This level only | Level state |

`World::vars` picks the map and key. Added in `ce446af` ("Game variables last the whole game").
Saves from before keep working: their variables are sorted into the two scopes by name. Feature
page: [game variables](../features/game-variables.md).

### Triggers

`World::tick` moves entities with queued motion, keeps bound entities at their offset, then tests
trigger volumes against the whole body (feet to head, the profile's `body` height). Use triggers
(`trigger_use`, `trigger_useonce`) answer the Use key from 64 units; others from 15. Touch,
use and fire threads start; `fire` follows `target` names and asks for a map on
`trigger_changelevel`, as `map$spot` when the trigger names a spawn spot. See
[use selection](../features/use-selection.md) and [lifts and riders](../features/lifts.md).

`fire` keeps the entities a fire is passing through (`World::firing`) and skips any it reaches
again within the same chain, so entities that target their own name, directly or through
others, fire once per chain instead of recursing until the stack overflows (`53d498d`). After its
targets, anything fired with a `killtarget` key removes every entity of that name.

A trigger with `triggerondeath` and a durability is not fired by touch: it fires when damage
destroys it (see [death threads and spawning](../features/death-threads.md)). Things that are
not characters can travel a spline path (`followpath`, `Ent::follow`); `World::tick` moves them
first, at the path nodes' speeds.

### Arrival

`World::arrive(spot)` places the player at a level's start: the `info_player_start` named `spot`,
otherwise the default start (the one with no `targetname`). It queues that start's `thread` and
gives the eye and facing. The game loop and every headless check arrive through it. Feature page:
[spawn spots](../features/spawn-spots.md).

### Deaths and spawners

`killthread`, `setgroupid` and `groupdeaththread`, whether from the map or a script, are entity
keys (`Ent::key` reads them case-insensitively). `World::hurt` (in `acting.rs`) calls
`World::died` when a character's health first reaches zero; `died` starts its `killthread` and,
when no member of its group is left alive, the group's `groupdeaththread`. Spawners keep the
commands for what they spawn under `spawnkey:` keys (`acting::SPAWN_KEY`); `acting::spawn_from`
makes the character and replays them, and `spawnnow` returns it. Feature page:
[death threads and spawning](../features/death-threads.md).

### Headless checks

The checks in `mod.rs` run a level with no window, stepping the VM, `World::tick` and
`acting::tick` at 20 steps a second.

| Check | Function | Notes |
|---|---|---|
| `--arena-script-check` | `check` | Arrives at the default start |
| `--arena-save-check` | `save_check` | Save, restore into a fresh level, compare |
| `--arena-fight-check <map>` | `fight_check` | Targets any live, mortal enemy, from each of four sides in turn (every 20 steps); stops at a level change |
| `--arena-visit-check <map[$spot]>` | `visit_check` → `visit_level` | One level per call of `visit_level`; with `ARENAVM_VISIT_LEVELS=n` follows n level changes carrying `game_vars` |

`visit_level` walks to `World::trigger_spots` nearest first (trigger volumes, plus doors and
consoles a script hooked a use thread to; not characters, not `triggerondeath` triggers), then,
once all are visited, to `World::exit_spots` (`trigger_changelevel` volumes). A script's
`stuffcmd` of `map`/`gamemap` ends the level as a level change, `disconnect` as reaching the
exit; any script console command counts as progress. It gives up after 900 s, or after 45 s with
nothing new (240 s while a script camera, cinematic or `cinematic` flag holds the scene). With
`ARENAVM_VISIT_FIGHT` it kills the nearest live enemy within 2000 units, or shoots the nearest
target (something with an `ondamage` thread or `triggerondeath`) once, every second.

## Key Symbols

| Symbol | File | Role |
|---|---|---|
| `compile`, `Program`, `Function`, `Op`, `Value`, `BinOp` | `lang.rs` | Compiler and bytecode |
| `Value::finite` | `lang.rs` | Infinite waits become very large, so saves can write them |
| `Vm`, `Vm::new`, `start`, `step`, `describe`, `snapshot`, `restore` | `vm.rs` | Threads; text description; save state |
| `Host`, `Reply`, `Wake`, `Thread`, `VmState`, `BUDGET` | `vm.rs` | The VM's interface to the world |
| `truthy`, `float`, `text`, `vector` | `vm.rs` | Value conversions |
| `World`, `Ent`, `Event`, `View`, `Fade`, `PathNode` | `world.rs` | The world as scripts see it |
| `World::tick`, `fire`, `run_thread`, `take_threads`, `view`, `fade`, `letterbox` | `world.rs` | Per-frame running and camera state |
| `World::firing` | `world.rs` | Entities the current fire chain passes through (loop guard) |
| `World::arrive`, `start_threads` | `world.rs` | Arrival at a named or default player start; queued threads |
| `World::died`, `Ent::key`, `Ent::triggers_on_death`, `Ent::follow` | `world.rs` | Death and group death threads; case-insensitive keys; destroyed triggers; things following paths |
| `World::hurt`, `World::aim_point` | `acting.rs` | Damage and death; the aim hook's target |
| `spawn_from`, `run_spawners`, `SPAWN_KEY` | `acting.rs` | Spawners |
| `World::colliders`, `solid_places`, `carried`, `transforms` | `world.rs` | What collision and drawing need |
| `World::on_ladder`, `tick_puzzle`, `trigger_spots`, `exit_spots`, `report` | `world.rs` | Ladders, puzzles, checks, the overlay |
| `World::vars`, `level_vars`, `game_vars` | `world.rs` | Variable scopes |
| `LATER`, `PLACED_BASE` | `world.rs` | Deferred commands; batch ids of placed models |
| `Binding` | `world.rs` | `Host` implementation, borrowing the world and the assets for one step |
| `parse_camera_path`, `sound_length`, `sound_path` | `world.rs` | `.cam` paths; sound length from headers; localised dialogue paths |
| `start_level`, `step`, `compile_script` | `mod.rs` | Entry points |
| `check`, `save_check`, `fight_check`, `visit_check`, `visit_level`, `path_check` | `mod.rs` | Headless checks |
| `Parser::do_statement` | `lang.rs` | `do … while` |
| `Objectives`, `parse_list` | `objectives.rs` | Objectives |

## API Reference

```rust
// lang.rs
pub fn compile(path: &str, read: &mut dyn FnMut(&str) -> Option<String>) -> Result<Program>;
// vm.rs
pub trait Host {
    fn named(&mut self, name: &str) -> Value;
    fn command(&mut self, current: Option<usize>, target: Option<usize>, name: &str, args: &[Value]) -> Reply;
    fn waiting(&self, wake: &Wake) -> bool;
    fn take_threads(&mut self) -> Vec<(String, Option<usize>)>;
    fn missing_target(&mut self, _name: &str) {}
}
impl Vm {
    pub fn new(program: Program) -> Self;
    pub fn start(&mut self, name: &str, current: Option<usize>) -> bool;
    pub fn step(&mut self, dt: f32, host: &mut dyn Host);
}
// world.rs
impl World {
    pub fn fire(&mut self, id: usize);
    pub fn arrive(&mut self, spot: &str) -> Option<(Vec3, f32)>;   // eye, yaw
    pub fn died(&mut self, id: usize);
    pub fn trigger_spots(&self) -> Vec<(usize, Vec3, String)>;
    pub fn exit_spots(&self) -> Vec<(usize, Vec3, String)>;
}
impl Ent {
    pub fn key(&self, name: &str) -> Option<&str>;
    pub fn triggers_on_death(&self) -> bool;
}
// acting.rs
pub fn spawn_from(world: &mut World, assets: &mut Assets, spawner: usize) -> Option<usize>;
pub const SPAWN_KEY: &str = "spawnkey:";
impl World {
    pub fn aim_point(&self, solid: Option<&Solid>, eye: Vec3, reach: f32) -> Option<Vec3>;
}
// mod.rs
pub fn start_level(assets: &mut Assets, map: &Bsp, name: &str) -> (World, Option<Vm>);
pub fn step(vm: &mut Vm, world: &mut World, assets: &mut Assets, dt: f32);
pub fn fight_check(assets: &mut Assets, name: &str, weapon: &str) -> Result<()>;
pub fn visit_check(assets: &mut Assets, name: &str) -> Result<()>;   // name may end in $spot
```

## Debugging

| Symptom | Check |
|---|---|
| What doesn't the engine do yet? | `--arena-script-check`: scripts compiled (all 245; four functions in `m7l1b-attrexian_colony.scr` fail, cause unknown), levels run, threads still waiting, runaway loops, commands aimed at absent entities, and the unimplemented commands most used first. |
| A level stops part way | `--arena-visit-check <map>` walks into each trigger and prints objectives, the level's end, or the threads still waiting (`Vm::describe`). Add `ARENAVM_VISIT_FIGHT=1` where enemies or targets must be shot, `ARENAVM_VISIT_LEVELS=n` to follow level changes. |
| A level starts at the wrong place, or its set-up never runs | The level change's spot: `--map 'name$spot'`; `World::arrive` runs the start's `thread`. |
| A fight that counts deaths never ends | Is the death thread a key (`killthread`, `setgroupid`, `groupdeaththread`)? F8 dump shows keys; `--arena-fight-check <map>` reports `level ends:` when the fight's thread changes level. |
| Stack overflow while firing | Should not happen since `53d498d`: `World::firing` stops looping chains. |
| What is the script waiting for, in play? | Caps Lock overlay: the first eight threads; F8 dump: all of them. |
| A whole group of props should move | A command to a name reaches every entity with it (since 0.8.3), except `get…`, `is…` and once-only commands. |
| A loop freezes nothing but never ends | Over `BUDGET` operations a thread is cut short and counted in `Vm::runaway` and `Vm::spinners`. A `do … while` loop that spins was a compiler gap before `3801d26`. |
