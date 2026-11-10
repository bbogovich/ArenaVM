# Actors

Characters and animated props in play: their clips, walking, faces and lip-sync, the game's own
`.st` state machines, getting around the map, and armature cinematics. Plan phase:
[6 Actors](../implementation-plan/phase-6-actors.md) (first pass). Files:

| File | Role |
|---|---|
| `src/arena/actors/mod.rs` | `Actor`: body and torso clip tracks with crossfades, walking, turning, head watching, morph targets, lip-sync, blinking, skinning |
| `src/arena/actors/rig.rs` | `Rig`: the character as data (see [models](models.md)) |
| `src/arena/actors/fsm.rs` | Parses `.st` state machines and their shared `.ai` parts into `StateMap` |
| `src/arena/actors/nav.rs` | `Nav`: the map's path nodes as a graph; edges tested on first use; routes |
| `src/arena/actors/cin.rs` | `.cin` armature cinematics and `.kfc` camera paths |
| `src/arena/script/acting.rs` | Script commands that act on a character; per-frame running of characters and cinematics; harm |
| `src/arena/script/brain.rs` | Runs the state machines: states, conditions, behaviours |

The state machines are the game's. ArenaVM implements what their words mean; no behaviour is
written per character.

## Architecture Overview

### Data flow

```mermaid
flowchart LR
    MAP["map entities"] --> PC["acting::place_cast"]
    PC --> RIG["acting::rig_for → Rig"]
    RIG --> GB["acting::give_body → Actor"]
    GB --> NB["World::new_bodies → Scene::add_live"]
    ST[".st / .ai files"] --> SM["brain::state_map → fsm::StateMap"]
    SM --> BR["Brain: master and package layers"]
    PN["path nodes in entities"] --> NAV["Nav::from_entities"]
    SCR["level script commands"] --> AC["acting::command"]
    AC --> ACT["Actor"]
    BR --> ACT
    NAV --> BR
    LIP[".lip files"] --> LP["parse_lip → Lip"] --> ACT
    DLG[".dlg"] --> SUB["subtitles"]
    CIN[".cin + .kfc"] --> CR["CinRun: cast, clips, camera cuts"]
    ACT --> SK["Actor::skin → live mesh"]
```

### Logic flow: one frame of characters

```mermaid
sequenceDiagram
    participant T as acting::tick
    participant C as tick_cinematic
    participant B as brain::think
    participant A as Actor
    T->>C: run the cinematic, if any (cast clips, camera)
    loop each character
        T->>B: think (every 0.1 s, within 4000 units of the player, AI on, no cinematic)
        B->>B: rules → next state; behaviour → walk, face, fire, play clip
        T->>A: walk along route at the clip's travel speed
        T->>A: advance tracks → clip events (sounds, speech, morphs, weapon changes, shots, blows)
        T->>A: face: morph targets, lip-sync, blink; head turns to target
        T->>A: skin (only within 6000 units of the camera, DRAW_DISTANCE)
    end
```

### State machines

| Piece | Meaning |
|---|---|
| Master layer | The character's own map (`masterstatemap`) |
| Package layer | A behaviour package the master switches in (`usebehaviorpackage`) |
| State | Behaviour, torso behaviour, animation, time limit, rules |
| Rule | Conditions that move the character to another state |
| Think | Every 0.1 s (`THINK`); looks for enemies every 0.5 s (`LOOK`); vision 1500 units unless set (`VISION`); idle beyond 4000 units of the player (`ACTIVE_RANGE`) |

Behaviours with a stand-in: closing in on an enemy or the player, wandering, backing away,
helper nodes, patrol and work, attacks (`doattack`, `simplemelee`, `stationaryfirecombat`,
`dobeamattack`), playing an animation. Behaviours with no stand-in hold position: strafing, cover,
dodging, alarms, leaps, teleports. Conditions about things that don't exist yet (bone damage,
damage type, incoming fire, being in the way) are false.

Characters fire instant lines from about chest height (`HEIGHT` = 56) with a fixed 50% accuracy;
no projectiles, grenades or beams (known gap).

### Faces

Morph targets come from `.skm` files. Expressions in the definition name sets of targets. A
`.lip` file gives a mouth envelope while a line plays (`Actor::speak`). Blinks are scheduled;
the head turns towards a watch target at up to 360°/s. Speech said twice in quick succession,
once for the face and once for the sound, plays once.

### Death and spawning

A character dies when its health first drops to zero (`World::hurt`), with or without a state
machine: its brain, walk and turn stop, it stops being solid and plays a `death…` clip, and
`World::died` runs its `killthread` and, if it was the last of its group alive, the group's
`groupdeaththread`. Spawners make characters through `spawn_from`, which replays the spawner's
`spawnkey:` commands on the new character. See
[death threads and spawning](../features/death-threads.md).

### Cinematics

A `.cin` names actors, the long clips they play and the cuts between cameras. Each camera's path
is a `.kfc` file with one sample per frame, played at 20 frames a second (`CIN_RATE`). While a
cinematic runs (`World::cin_run`) saving is blocked and the AI does not think.

## Key Symbols

| Symbol | File | Role |
|---|---|---|
| `Actor` | `actors/mod.rs` | Tracks, walk, turn, head, face weights, lip, health, actor type, weapons, `brain`, `scripted_until` |
| `Actor::play`, `play_torso`, `rest`, `morph`, `unmorph`, `speak`, `advance`, `skin` | `actors/mod.rs` | Per-character operations |
| `Track` | `actors/mod.rs` | A clip being played: time, looping, events |
| `parse_lip`, `parse_dialogue` | `actors/mod.rs` | `.lip` envelopes; `.dlg` lines (used for subtitles) |
| `StateMap`, `State`, `Rule`, `Cond`, `Call` | `actors/fsm.rs` | Parsed state machine |
| `fsm::expand`, `parse_packages` | `actors/fsm.rs` | Includes and defines; behaviour packages |
| `Nav`, `Nav::route`, `nearest`, `helper` | `actors/nav.rs` | Path-node graph, routes, helper nodes |
| `cin::parse`, `parse_kfc`, `sample` | `actors/cin.rs` | Cinematics and camera samples |
| `place_cast`, `give_body`, `rig_for`, `spawned` | `script/acting.rs` | Put characters and props in the world |
| `spawn_from`, `run_spawners`, `SPAWN_KEY` | `script/acting.rs` | Spawners (`func_spawn`): fired, or `spawnnow` |
| `acting::command` | `script/acting.rs` | Character commands from scripts (`anim`, `walkto`, `runto`, `warpto`, `headwatch`, `morph`, `playdialog`, `ai_on`, `ai_off`, `statemap`, `giveactorweapon`, `actortype`, `health`, …) |
| `acting::tick`, `report` | `script/acting.rs` | Per-frame running; text report for traces |
| `World::hurt`, `hurt_at`, `body_colliders`, `walker_near` | `script/acting.rs` | Harm, bodies for collision, door sensing |
| `World::died` | `script/world.rs` | Death and group death threads |
| `World::aim_point` | `script/acting.rs` | Nearest live enemy or target in sight, for `ARENAVM_AIM` |
| `World::create_cinematic`, `begin_cinematic`, `end_cinematic`, `CinRun` | `script/acting.rs` | Cinematics |
| `Brain`, `Layer`, `Library`, `think`, `state_map`, `fire` | `script/brain.rs` | State-machine runner |

## API Reference

```rust
// script/acting.rs
pub fn place_cast(world: &mut World, assets: &mut Assets, map: &Bsp);
pub fn command(binding: &mut Binding<'_>, id: usize, name: &str, args: &[Value]) -> Option<Reply>;
pub fn tick(world: &mut World, assets: &mut Assets, solid: Option<&Solid>, camera: Vec3, dt: f32);
pub fn report(world: &World, near: Vec3) -> Vec<String>;
pub fn spawn_from(world: &mut World, assets: &mut Assets, spawner: usize) -> Option<usize>;
impl World {
    pub fn hurt(&mut self, target: usize, amount: f32, from: Option<usize>);
}
// script/world.rs
impl World {
    pub fn died(&mut self, id: usize);
}
// script/brain.rs
pub fn think(world: &mut World, assets: &mut Assets, solid: Option<&Solid>, id: usize, actor: &mut Actor);
// actors/nav.rs
impl Nav {
    pub fn from_entities(entities: &[BTreeMap<String, String>]) -> Self;
    pub fn route(&mut self, solid: &Solid, from: Vec3, to: Vec3) -> Option<VecDeque<Vec3>>;
}
```

`acting::command` returns `None` when the entity has no actor or the command isn't a character
command, so the general handling in `world::Binding` applies.

## Debugging

| Symptom | Check |
|---|---|
| What are the characters in a level doing? | `ARENAVM_TRACE=<map> arenavm --data <discs> --arena-script-check` prints `acting::report` every 5 s for 90 s. |
| Counts across all levels | `--arena-script-check` prints characters, those with state machines, those fighting at the end, and levels that played a cinematic. |
| A character stands still | Its behaviour may have no stand-in, or a condition is about something not implemented (false). AI off (`ai_off`) or a script clip (`scripted_until`) also hold it. |
| A fight goes wrong | `--arena-fight-check <map>` fires a real weapon at each live enemy in turn, from four sides, and prints shots, hits, deaths and any level change. |
| A fight never ends | The death threads: `killthread`, `setgroupid`, `groupdeaththread` keys in the F8 dump. A spawned wave missing: does the spawner have a `modelname`? (`spawnnow` returns `NULL` without one.) |
| Characters don't follow a path | `followpath` works only for things that are not characters (known gap). |
| In the game | The F8 dump lists every character with its state. |
| Effects on clips missing | Emitters, tag spawns, attached models and render effects on clips aren't run (known gap). |
