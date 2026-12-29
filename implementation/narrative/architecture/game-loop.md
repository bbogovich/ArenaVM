# Game loop (EF2 viewer)

The arena path's game loop: Phase 1's free-flight map viewer, grown into the game. It owns the
player, the camera, the doors, level changes, death, saves and the developer tools, and calls
every other subsystem once a frame. Plan phases: [1](../implementation-plan/phase-1-disc-and-world.md)
(viewer), [4](../implementation-plan/phase-4-walk.md) (walking, doors),
[7](../implementation-plan/phase-7-game.md) (game). Files:

| File | Role |
|---|---|
| `src/arena/viewer.rs` | `run` (the loop: one call per step of a frame), `config`, and what the steps share: `Game`, `Hands`, `Stance`, `Travel`, `Sounds`, `Screen`, `Frame`, `Camera` |
| `src/arena/viewer/startup.rs` | `Game::start`: arguments, settings, menus, the first level or a save |
| `src/arena/viewer/level.rs` | `Level`, `load_level`, `show_loading`, `Carry`, the level change |
| `src/arena/viewer/input.rs` | Frame time, pause, Esc, the view turned by mouse, stick and keys |
| `src/arena/viewer/player.rs` | The drive's step, the player's movement and lean, landing and pain sounds |
| `src/arena/viewer/step.rs` | Use and traces, aim, weapons, the script world's tick, doors, teleporters |
| `src/arena/viewer/events.rs` | World events (sound, dialogue, music, doors), conversation choices, death, sound loops |
| `src/arena/viewer/menus.rs` | Main menu, controller navigation, menu sounds, the words the interface hands back |
| `src/arena/viewer/saves.rs` | Writing, loading and restoring saves and kept levels |
| `src/arena/viewer/draw.rs` | The camera for the frame and the drawing of the world |
| `src/arena/viewer/hud.rs` | The interface, `Subtitles` |
| `src/arena/viewer/report.rs` | Developer keys, overlay and dump, the end of a frame |
| `src/arena/viewer/checks.rs` | `Checks`: every `ARENAVM_*` hook the loop reads, and `Presses` |
| `src/arena/viewer/sweep.rs` | `--arena-sweep`, `--arena-walk-check` |
| `src/arena/movers.rs` | Doors and other brush entities from the map's keys; teleporters and level exits |
| `src/arena/drive.rs` | `ARENAVM_DRIVE`: routes of player actions played through the loop (since `425d449`) |
| `src/arena/crash.rs` | The panic hook: crash reports from the loop (since `22fdee4`) |

Alice does not use this loop; it keeps Looking Glass's (`src/games/alice/viewer.rs`), see
[inherited Alice code](alice.md).

**Items.** Realizes A-GEN-006; implements R-EF2-003 (C2, C6, C7, C9).

**A frame.** `run` calls these in order, each a method of `Game`; where this page says that
`run` does something, it is one of these steps: `begin_frame`, `menu_keys`, `turn_view`,
`drive_step`, `move_player`, `lean`, `use_and_traces`, `use_held`, `aim_view`, `work_weapons`,
`tick_world`, `handle_events`, `follow_scripts`, `interface_words`, `save_and_load`,
`leave_to_menu`, `work_doors`, `loop_sounds`, `touch_triggers`, `developer_keys`, `change_level`,
then `shot`, `draw_world`, `draw_interface`, `end_frame`. The order is part of the behaviour:
recorded drive routes depend on it, and on the order of random-number draws.

## Architecture Overview

`Level` holds everything that belongs to the map being played and is replaced whole on a level
change: the `Scene`, the `Movers`, the script `World`, the `Vm`, the `Player`, and `arrival`
(where the player arrived: eye and facing). `load_level(name)` builds it: scene, movers,
`script::start_level` (world, cast and script), `World::arrive` at the `$spot` in `name` or the
default start (falling back to `Bsp::spawn`), collision, the player at that eye, live bodies
dressed, one `acting::tick` to pose everyone. `start(level)` makes the camera from `arrival`.

### Logic flow: a frame

```mermaid
flowchart TD
    Z["frame time clamped 0..0.1 s"] --> A
    A["input.update; ARENAVM_PRESS advanced (real time);<br/>pause key: game_paused, pausehud;<br/>menus pause play (scripted screens don't)"] --> B["Esc / Start: skip a scene that has<br/>a skipthread, else game menu"]
    B --> C["look: mouse, right stick, keys;<br/>invert and sensitivity from settings;<br/>held still while paused"]
    C --> DR["ARENAVM_DRIVE: Drive::tick → controls<br/>added to keys (walk, face or aim by name, jump,<br/>crouch, use, fire, weapon, tp)"]
    DR --> D{"flying (V)?"}
    D -->|yes| E["free camera; Q/E down/up; Shift faster"]
    D -->|no| F["crouch, ladder, Controls<br/>FixedClock::advance → Player"]
    F --> G["landing → hard_landing damage + sound"]
    G --> LN["lean: eased offset (cut by shot_sweep) and roll"]
    E & LN --> H["set_skill; player_grounded; scan_target → World::scanned;<br/>tick_puzzle, work_puzzle (the item out on Use), tick_dispensers,<br/>teleports (hook); push triggers on the player"]
    H --> AIM["ARENAVM_AIM: face World::aim_point;<br/>ARENAVM_LOOK: face a named entity"]
    AIM --> NV["nightvision key or ARENAVM_NIGHTVISION:<br/>World::toggle_night_vision"]
    NV --> I["tick_player_body (played through a camera);<br/>weapons: fire, cycle, warpinv, reload, holster;<br/>Arsenal::aiming from +aim; tick_view"]
    I --> J["script::step; World::tick (characters carried by lifts);<br/>pain sounds; carried() for the player;<br/>apply_collision if anything moved; acting::tick"]
    J --> K["events → audio, subtitles, doors, music"]
    K --> L["player_warp; next_level → carry inventory and game. variables;<br/>keep the $spot to arrive at"]
    L --> M["death/failure → death thread → missionfailure screen after 2 s"]
    M --> CH["conversation choice: ARENAVM_CHOICE answers,<br/>else Ui::push_choice"]
    CH --> N["interface words: map, quit, disconnect, load, save, serverthreadtorun"]
    N --> O["quick save F5 / quick load F9"]
    O --> P["doors: Use or approach; blocked doors stop;<br/>apply_collision if anything moved"]
    P --> Q["teleporters, level exits;<br/>script loops → Audio::loops"]
    Q --> R["dev keys: F2, F6, F1 (+ ` [ ])"]
    R --> S["pending level: keep the level left (script change)<br/>or clear the kept ones → show_loading → load_level;<br/>return_to a kept level; autosave 'auto'"]
    S --> T["camera: script view (fov at 4:3 height) or player<br/>(leaned eye and roll; fov eased to the weapon's zoom);<br/>farplane fog and clear colour; Scene::fades, beams,<br/>sky view; draw world, characters, viewmodel"]
    T --> TV["view mode: full bright if useFullBright;<br/>hud/ shader as a full-screen quad"]
    TV --> U["state report kept each second (crash::keep);<br/>ARENAVM_CRASH_AT; Settings::add_secrets; HUD (also when played<br/>through a camera; zoomhud while zoomed), menus, subtitles<br/>(not over a script's screen), overlay (fps, draws, cluster);<br/>ARENAVM_TRACE_FRAME, _ACTORS; ARENAVM_CAPTURE_EVERY"]
```

### Data flow

```mermaid
flowchart LR
    IN["Input + Bindings"] --> PL["Player"]
    PL --> W["script World<br/>(player origin)"]
    W --> MV["Movers (doors)"]
    W --> AU["Audio"]
    W --> SUB["Subtitles (.dlg)"]
    W --> UI["Ui"]
    MV --> COL["collision::World (dynamic)"]
    W --> COL
    COL --> PL
    W --> SC["Scene.draw"]
    PL --> CAM["camera"]
    W -->|"view() during scenes"| CAM
    CAM --> SC
```

### Scene cameras

When a script camera or cinematic holds the view (`World::view()`, ignored while flying), its fov
is horizontal across the games' 4:3 screen. The loop converts it to macroquad's vertical fov
with `aspect = min(window width / height, 4/3)`: `fovy = 2·atan(tan(fov/2) / aspect)`, the fov
clamped to 10–150°. A window wider than 4:3 keeps the 4:3 height and shows more at the sides
(Hor+), and the letterbox bars cover what they did on 4:3. Until `4650e3f` the window's own
aspect was used, which cropped every scene top and bottom on a wide window. The player's own
view is a vertical 75° (`ARENAVM_FOV` changes it for checks), narrowed since `cda5733` by a
weapon's zoom, which is horizontal across 4:3 like a scene camera's (below). See
[script cameras](../features/script-cameras.md).

Since `bde9ede` a cued camera that doesn't hold the player (`World::played_through_camera`) is
not treated as a scene: the loop calls `acting::tick_player_body` to draw the player in their
model, lets the player fire (`fighting`), and draws the full interface (`in_scene` is false).
Movement stays relative to the player's own facing. See
[fixed-camera levels](../features/fixed-camera-levels.md).

Each frame, before drawing, the loop also hands the scene the entities part way through a fade
(`level.scene.fades = level.world.fades()`; [fading](../features/fading.md)), and shows any
waiting conversation choice ([branching dialogue](../features/branching-dialogue.md)).

### What the loop hands the renderer

Since the `ac76418` merge, also before drawing:

| Step | From | To | Feature |
|---|---|---|---|
| Distance fog, when `farplane` > 0 | `World::farplane` | `Scene::atmosphere.distance`; the clear colour | [skies](../features/skies.md) |
| Transporter beams | `World::beams` | `Scene::prepare_beam` per shader, then `Scene::beams` | [transporter beam](../features/transporter-beam.md) |
| The script's sky camera, if any | `World::sky_view` | `Scene::set_sky_view` | [skies](../features/skies.md) |

`dress_new_bodies` also gives the renderer what was made in play: characters from
`World::new_bodies` (`Scene::add_live`) and, since `09d4e3d`, models with no skeleton from
`World::new_props` (`Placement::spawned`, then `Scene::add_prop`;
[rendering](rendering.md#models-made-in-play)). It runs at level load, after restoring a save and
each frame.

Since `e212c35` Esc or Start with no menu open first offers the scene to `World::skip_scene`, and
opens the game menu only when there is nothing to skip; a drive's `skip` step does the same
through `drive::Controls::skip` ([scene skipping](../features/scene-skipping.md)).

Since `b03b4dd`, while drawing: the weapon effects (`fx::draws`) go to `Scene::draw_effects`,
those in the world after the two `Scene::draw` passes and those over the hands after
`Scene::draw_overlay`; lines (`World::tracers`) and balls are drawn only for shots and
projectiles nothing else shows ([weapon effects](../features/weapon-effects.md)). Since
`ca3e78e` a tricorder view mode adds its `hud/` tint to the draws over the hands
([tricorder view modes](../features/tricorder-view-modes.md)). The reload key calls
`arsenal::reload_view`, so the hands play their reload clip
([weapon animations](../features/weapon-animations.md)).

Since `360c147`, after the doors and collision, every entry of `World::loops` whose entity still
exists becomes a `LoopCue` handed to `Audio::loops` ([audio](audio.md#looping-sounds-from-scripts)).
Since `1bedc2a` the loop passes `World::secrets` to `Settings::add_secrets` and fills the
statistics `secrets_found` and `secrets_total` before drawing the interface
([secrets](../features/secrets.md)).

### The player's view: pause, lean and zoom

Since `cda5733` the loop acts on four commands the controls screen had bound but nothing read
([lean, holster and pause](../features/lean-holster-pause.md), [aim and zoom](../features/aim-zoom.md)):

| Command | In `run` |
|---|---|
| `pause` | With no menu open, turns `game_paused` over. While set: `pausehud` is in `Ui::huds`, the frame's game time step is 0 (`paused`, as with a menu open), and the yaw and pitch are put back after the mouse is read |
| `+leanleft`, `+leanright` | `lean` (-1 to 1) eases towards what is held at `1 / LEAN_TIME` a second, 0 while flying, paused, frozen or under a scene camera. `lean_offset` is the camera's right times `lean × LEAN_DISTANCE`, cut short by a `shot_sweep` of a 4-unit box from the eye; `lean_roll` is `lean × LEAN_ANGLE`. The offset is added to the drawn eye and `Arsenal::eye`; the roll turns `Arsenal::rotation` and the camera's up direction about the facing |
| `+holster` | When the player can fight, turns `Arsenal::holstered` over; the crosshair isn't drawn while holstered. Every weapon choice goes through `Arsenal::choose`, which clears it |
| `+aim` | `Arsenal::aiming` while the player can fight and it is held. `Arsenal::zoom_fov` (horizontal across 4:3) is turned into a vertical fov; `player_fovy` moves towards it at a rate that covers the normal view to 10 degrees in the weapon's `setzoomtime` (0.2 s if none, **assumed**), on real time. While zoomed `zoomhud` is in `Ui::huds`. A scene camera's fov is used as before |

Each command also answers `ARENAVM_PRESS`, whose `Presses` counts the run's real time, so a
pause it presses can be ended by a later press. Since issue #19 the clock starts in the main menu, and
the menus' keys go by name (`Input::script`), counted without the keyboard's focus.

### Frame counters

`run` smooths the frame time (`frame_ms`, 0.9 old + 0.1 new) and puts it in `Facts` for the
overlay and dump, whose first line adds fps, ms and `Scene::stats` (surfaces, tris, draws,
cluster). With `ARENAVM_TRACE_FRAME` set it notes the time when the frame starts, when the
simulation is done (just before drawing) and when the world is drawn, and prints one `frame …`
line per frame with `sim`, `world` and `ui` times (`c5d0a79`). See
[performance and draw batching](../features/performance.md).

### Loading screens

`show_loading(ui, assets, map)` draws the map's loading screen (`Ui::loading_screen`) alone for
one frame. It runs before each `load_level` in `run`: the first level, a save loaded during play,
a save chosen on the main menu, and a level change (`0404192`;
[loading screens](../features/loading-screens.md)).

### Doors

`Movers::load` reads every door entity: its direction and travel from its angle, lip and size,
wait, sounds, and whether it opens on approach. `spawnflags` bit 64 is taken to mean "opens as
someone approaches" (`DOOR_AUTO_OPEN`), **inferred** from how widely it is used, including
corridor doors no script names. Each frame a door is wanted if Use was pressed near it (96
units), a script requested it, or it opens on approach and someone is near. A door blocked by the
player stops. Scripts lock, open and close doors through `World` events.

Since `4fb4bb2` a door's open time is `door_wait`: none (it stays open until a script closes it)
with `spawnflags` bit 32 (`DOOR_TOGGLE`, **inferred**: every door a script both opens and closes
has it), else its `wait`, else 3 s. Since `7eb72a5` a script firing one `func_door` sends
`Event::OpenDoor` for every `func_door` of that name, unless the fired one has bit 4 (**assumed**,
Quake's "don't link"), so both leaves of a door open ([doors](../features/doors.md)). Since
`ad05f01` a door's bounds, which the approach test uses, come from its brushes
(`Collider::extent`): a door whose model has an origin brush (`m4l1a`'s `jimmyjuicer`) had its
BSP bounds about that origin, so its near box sat at the world's centre and it never opened.

### Gravity, vehicles and pushing

Each frame, before the player moves, `run` hands the world's state to the player and back
(since 0.9.3's commits):

- **Gravity** (`ee84af6`): `player.gravity = level.world.gravity`, the value a level's
  `physicsvar("gravity", n)` set, so the player falls by it; none is the profile's own
  ([level gravity](../features/gravity.md)).
- **A vehicle** (`7f46d71`): while `World::vehicle` is set the walking input is zero, the
  player's feet are put one eye height below the vehicle's origin with no velocity, and after the
  camera turns `Vehicle::clamp_view` holds yaw and pitch within the vehicle's limits; since
  `1380a29` the vehicle's entity is then turned to the clamped view (`Vehicle::turned`), so its
  model follows. Use (`+use`) in an unlocked vehicle calls `World::leave_vehicle`. Since
  `1380a29` the next, previous and slot weapon keys go through `World::player_switch_weapon`,
  which ignores them in a vehicle with `disableinventory` ([turrets](../features/turrets.md)).
- **The push** (`7eb72a5`): the walking input, at most length 1, goes to `World::player_push`,
  which `acting::pushing::push_aside` uses to move pushable characters out of the way
  ([pushing characters aside](../features/pushing-characters.md)).
- **Push triggers** (`5e4bff7`): `World::push_at(player.feet, height)`; out of a vehicle, a
  `Throw` replaces the player's velocity (`Player::knockback`), a `Blow` adds what the velocity
  lacks along it ([push triggers and breakable brushes](../features/push-triggers.md)).
- **Puzzles worked with Use** (`6eead51`): `arsenal::work_puzzle` brings out the puzzle's item
  and holds its fire while Use is held ([clip sounds](../features/clip-sounds.md)).

In 0.9.5, also in `run`: script loops and clips' own loops become `LoopCue`s (clips' from
`CLIP_LOOP_IDS`, `6eead51`), with `loop`/`loop end` lines under `ARENAVM_TRACE_SOUND`; subtitles
are drawn only while no screen a level script opened is up (`5fd1a84`); `ARENAVM_TRACE_ACTORS`
prints the characters near the player (`37f91fa`); and the `feet` trace marks `frozen` and
`immobile` (`5e4bff7`). A drive whose player dies ends there (`2bf6b77`;
[trace hooks](../features/trace-hooks.md)).

### Level changes and what carries

A level ends when a trigger or script sets `World::next_level`, the interface asks for `map`, or
the player walks into a level exit. A `$spot` suffix on the map name is kept in `arrive_at` and
passed to `load_level`, so the player arrives at that named start and its thread runs
([spawn spots](../features/spawn-spots.md); until `1ffd7d8` the suffix was dropped). `--map
name$spot` does the same for the first level. `Carry` takes health, armour, weapons, current
weapon, ammunition pools, clips, `game.` variables and, since `1bedc2a`, the secrets taken this
game into the new level, on top of what its
script gives ([game variables](../features/game-variables.md)). Each level change writes the
`auto` save, which since `c0ccc52` holds the kept levels too.

Since `c0ccc52` a level change asked for by the script world (`World::next_level`) keeps the
level being left: `run` captures it as a `Save` into `kept`, by map name (not while a scene holds
the camera). A change after `noIntermission`, or any other change (the interface's `map`
word, a level exit `Movers` finds, the menu, a developer key), clears them. After the next level
loads fresh, its kept entry, if any, is taken out and `return_to` restores it, re-queues the fresh
arrival threads, empties the arsenal for the carried one, and stands the player at the fresh
arrival, printing `Back to <map> as it was left`. The rule is **assumed**
([levels kept across level changes](../features/kept-levels.md)). `ARENAVM_LOAD=<save>` starts
the loop from a save, whose kept levels and flags it takes.

A save made while the player stands on a moving platform (a lift, or a cab bound to one) records both
where they are, and the ride goes on after a load (since `73b7b3e`). Before `1863f06` a game saved
during `m4l1b`'s opening lift ride loaded with the player over the empty shaft, and they fell 3000
units ([saves](saves.md)). Since `2fc2c6c` the EF2 player's eye is 85 over the feet,
the game DLL's default view height (88 assumed before; [game profiles](game-profiles.md)).

### Frame time and crash reports

Since `22fdee4` the frame time the loop steps with is `get_frame_time().clamp(0., 0.1)`, and the
overlay's is never below 0: macroquad measures it by the wall clock, so a clock correction could
make it negative and every rate built on it clamp with crossed bounds (the likely cause of a
"min > max" panic in `m2l2`). `run` installs `crash::install` before the first level; each second
it keeps the full state report (`crash::keep`), and a panic writes the panic, a backtrace and that
text to `<home>/<game>/crash-<Unix seconds>.txt`, then exits with code 101 on the main thread.
`ARENAVM_CRASH_AT=<seconds>` panics at that time of play
([crash reports](../features/crash-reports.md)).

When the loop runs with `--frames`, its last line reads `At the end: <map> at <t> s of play,
<shots> shots, <hits> hits, health <n>, armour <n>, ammunition {…}, player at …, objectives …`
(health and armour since `ff7879c`, ammunition since `e26a6f3`). When the game disconnects to the
menu, it prints the map and time it ended at and returns, as there is no one to use the menu.

With no map named, `opening` (`viewer/startup.rs`) decides what a start opens on: the main menu, or the list of
maps where the game has none. A counted run goes to the first map when there is a main menu, and otherwise shows the
list for its frames and ends with no level loaded (since issue #6).

## Key Symbols

| Symbol | File | Role |
|---|---|---|
| `run` | `viewer.rs` | The loop (async; macroquad) |
| `config` | `viewer.rs` | Window configuration (title `ArenaVM <version>`) |
| `Level`, `Level::arrival`, `load_level`, `start`, `apply_collision`, `dress_new_bodies` | `viewer/level.rs` | Per-map state; where the player arrived; the camera at arrival; `apply_collision` also runs before `acting::tick` when anything moved (since `c8c725d`); `dress_new_bodies` builds characters and (since `09d4e3d`) models made in play |
| `night_vision_at` | `viewer/checks.rs`, `viewer/step.rs` | `ARENAVM_NIGHTVISION`: the time of play at which night vision is switched on, once (since `7d1539a`) |
| `Camera` | `viewer.rs` | Position, yaw, pitch |
| `crate::render::save_capture` | `src/render/checks.rs` | Writes a capture; the loop calls it every `ARENAVM_CAPTURE_EVERY` frames as `<stem>-<frame, six digits>.png` |
| `Carry` | `viewer/level.rs` | What travels between levels; `secrets` since `1bedc2a` |
| `Subtitles`, `PlayerVoice` | `viewer/hud.rs`, `viewer/player.rs` | Spoken lines as text; the player's own pain and landing sounds |
| `write_save`, `capture`, `load_save`, `restore`, `save_screen`, `save_rows`, `delete_save` | `viewer/saves.rs` | Saves glue; `write_save` writes the kept levels and flags, `capture` makes a `Save` (since `c0ccc52`) |
| `kept`, `keep_left`, `return_to` | `viewer/saves.rs`, `viewer/level.rs` | Levels left by a script level change, kept by map; whether the pending change keeps; restoring a kept level on return (since `c0ccc52`) |
| `drive_save`, `ARENAVM_LOAD` | `viewer/player.rs`, `viewer/saves.rs`, `viewer/checks.rs` | A drive's `save` step, taken where saves are made; a save to start from (since `c0ccc52`) |
| `crash::install`, `crash::keep`, `crash_at`, `kept_at` | `crash.rs`, `viewer/startup.rs`, `viewer/report.rs` | The panic hook; the state kept each second; `ARENAVM_CRASH_AT` (since `22fdee4`) |
| `state_report`, `draw_report`, `write_dump`, `Facts` (`frame_ms`) | `viewer/report.rs` | Overlay and dump, with the frame counters |
| `show_loading` | `viewer/level.rs` | A level's loading screen for one frame before it loads |
| `main_menu`, `choose_map`, `menu_pad`, `menu_sounds`, `MenuChoice` | `viewer/menus.rs` | Menus outside a level, the list of saves among them (since issue #19); the list of maps, for developer mode and games with no main menu; `viewer/newgame.rs` (since #58) adds "New Game" and the choice of skill to it for a game that asks |
| `sweep`, `walk_check` | `viewer/sweep.rs` | `--arena-sweep`, `--arena-walk-check` |
| `LADDER_SPEED` (150), `PAD_YAW` (3.2), `PAD_PITCH` (2.2) | `viewer/player.rs`, `viewer/input.rs` | Climb speed (a guess); stick turn rates in radians a second |
| `LEAN_DISTANCE` (24), `LEAN_ANGLE` (12), `LEAN_TIME` (0.2) | `viewer/player.rs` | How far the eye moves and the view rolls at full lean, and how long it takes (all **assumed**; since `cda5733`) |
| `game_paused`, `lean`, `lean_offset`, `lean_roll`, `player_fovy` | `viewer.rs` (`Game`, `Stance`) | The pause command's state; the lean and what it does to the view; the player's vertical fov, eased to the weapon's zoom (since `cda5733`) |
| `Presses` (`from_env`, `advance`, `now`, `clock`, `pressed`, `held`) | `viewer/checks.rs` | `ARENAVM_PRESS`: bound commands pressed and held at set times of the run (since `cda5733`); menu keys, in the main menu too (since issue #19) |
| `Drive`, `drive::Controls`, `drive::Seen` | `drive.rs` | `ARENAVM_DRIVE`: a route of player actions, what it asks of the controls (a scene skip since `e212c35`), what it sees (since `425d449`); the `aim <targetname>` step (`World::aim_centre`, since `3d8aa2a`) and the view kept on its target (`Drive::tracking`, since `aa96a4e`) |
| `drive_done_at` | `viewer/checks.rs`, `viewer/player.rs` | When the drive finished; with `--frames`, the run ends 4 s later |
| `Movers`, `Door`, `State`, `DOOR_AUTO_OPEN`, `near`, `travel`, `direction` | `movers.rs` | Doors, teleporters, level exits |
| `DOOR_TOGGLE` (32), `door_wait` | `movers.rs` | Doors that wait for a script to close them (inferred); a door's open time (since `4fb4bb2`) |
| `player.gravity`, `World::vehicle`, `World::player_push` | `viewer/player.rs`, `viewer/step.rs` | The level's gravity handed to the player (since `ee84af6`); the vehicle the player is in, its view limits and getting out (since `7f46d71`), its model turned with the view and the weapon keys through `World::player_switch_weapon` (since `1380a29`); the walking input for pushing characters (since `7eb72a5`) |
| `World::push_at`, `Push` | `viewer/player.rs`, `script/world.rs` | Push triggers on the player (since `5e4bff7`) |
| `CLIP_LOOP_IDS`; `ARENAVM_TRACE_ACTORS` in `run` | `viewer/events.rs`, `viewer/report.rs` | Clips' loop voices (since `6eead51`); characters traced near the player (since `37f91fa`) |

## API Reference

```rust
// viewer.rs (walk_check is re-exported from viewer/sweep.rs)
pub fn config() -> macroquad::conf::Conf;
pub async fn run(assets: Assets, args: Args) -> Result<()>;
pub fn walk_check(assets: &mut Assets) -> Result<()>;
// viewer/player.rs
const LEAN_DISTANCE: f32 = 24.;   // units; assumed (cda5733)
const LEAN_ANGLE: f32 = 12.;      // degrees; assumed
const LEAN_TIME: f32 = 0.2;       // seconds to full lean; assumed
// viewer/checks.rs
struct Presses { clock: f32, list: Vec<(f32, String, f32)>, pressed: Vec<String> }   // ARENAVM_PRESS
impl Presses {
    fn from_env() -> Self;                  // "seconds command [hold], …"
    fn advance(&mut self, dt: f32);         // real time, so a pause can be ended
    fn now(&self) -> &[String];             // everything pressed this frame (issue #19)
    fn clock(&self) -> f32;
    fn pressed(&self, command: &str) -> bool;
    fn held(&self, command: &str) -> bool;
}
// crash.rs (since 22fdee4)
pub fn install();              // panic hook: <home>/<game>/crash-<time>.txt, exit 101 on main
pub fn keep(text: String);     // the state report kept for a crash report
// viewer/saves.rs (since c0ccc52)
fn capture(level: &Level, map: &str, camera: &Camera, flying: bool) -> savestate::Save;
fn write_save(level: &Level, map: &str, camera: &Camera, flying: bool,
              kept: &BTreeMap<String, savestate::Save>, flags: &BTreeSet<String>, name: &str) -> Result<()>;
fn return_to(level: &mut Level, assets: &mut Assets, save: &savestate::Save, camera: &mut Camera);
// drive.rs (since 425d449)
impl Drive {
    pub fn from_env() -> Option<Self>;                     // ARENAVM_DRIVE, or @file
    pub fn tick(&mut self, dt: f32, seen: &Seen) -> Controls;
    pub fn finished(&self) -> bool;
}
pub struct Seen<'a> { pub map: &'a str, pub eye: Vec3, pub feet: Option<Vec3>, pub grounded: bool,
                      pub frozen: bool, pub world: &'a World }
// movers.rs
impl Movers {
    pub fn load(map: &Bsp) -> Result<Self>;
    pub fn colliders(&self) -> Vec<Collider>;
    pub fn door_mut(&mut self, model: usize) -> Option<&mut Door>;
}
impl Door {
    pub fn tick(&mut self, dt: f32, wanted: bool, blocked: bool) -> Option<&str>;   // a sound to play
}
const DOOR_TOGGLE: u32 = 32;                        // inferred (4fb4bb2)
fn door_wait(flags: u32, wait: Option<f32>) -> f32; // -1 (stay open) with DOOR_TOGGLE, else wait or 3
```

## Debugging

| Symptom | Check |
|---|---|
| A door with an origin brush never opens on approach | Fixed in `ad05f01`: door bounds come from the brushes. |
| A drive's output stops | Since `2bf6b77` a dead player ends the drive with `the player died during [n] <step>`; otherwise read the last `drive` line and `ARENAVM_TRACE_FEET` (`frozen`, `immobile`, `drive: held up at`). |
| Anything about the current state | Caps Lock overlay; F8 dump ([developer overlay](../features/developer-overlay.md)). |
| Slow frames | `ARENAVM_TRACE_FRAME=1` splits each frame into `sim`, `world` and `ui` ([how to measure](../features/performance.md#how-to-measure)). |
| A black screen while a level loads | No `loading-*` screen matched and no plain `loading`: `ARENAVM_MENU=loading-<name>` opens one to check. |
| Play a level as a player would, without hands | `ARENAVM_DRIVE=@scripts/drives/ef2/<map>.drive` with `--map <map> --frames 200000`: the real loop driven step by step, printing steps, objectives and scans ([drive routes](../features/drive-routes.md)). |
| Reproduce a hand test without hands | `ARENAVM_DRIVE`, `ARENAVM_TELEPORT`, `ARENAVM_USE`, `ARENAVM_TRACE_FEET`, `ARENAVM_GIVE` (a list), `ARENAVM_FIRE` (`2`: alternate), `ARENAVM_FIRE_AT`, `ARENAVM_SWITCH`, `ARENAVM_GOD`, `ARENAVM_TRACE_WEAPON`, `ARENAVM_TRACE_SOUND` (sounds, lines spoken and loops), `ARENAVM_WALK`, `ARENAVM_AIM`, `ARENAVM_LOOK`, `ARENAVM_FOV`, `ARENAVM_CAPTURE_EVERY`, `ARENAVM_CHOICE`, `ARENAVM_TRACE_FRAME`, `ARENAVM_MENU`, `ARENAVM_NIGHTVISION`, `ARENAVM_PRESS` (bound commands at set times) with `--map` and `--frames` ([hooks](../testing.md#hooks-for-hands-free-runs)). |
| A fixed-camera level shows no player, or no HUD | `World::played_through_camera` is false: a cinematic, freeze or letterbox is in force. `ARENAVM_WALK="2 30"` walks and turns from 2 s to try it without hands. |
| A scene is cropped or framed oddly | `ARENAVM_TRACE_VIEW=1` prints the scene camera each frame. Compare a 4:3 and a wide window: the picture should match top to bottom. |
| Watch one character closely | `ARENAVM_LOOK=<targetname> ARENAVM_FOV=12 ARENAVM_CAPTURE_EVERY=<frames> --capture out.png` writes `out-<frame>.png` (frame in six digits) zoomed on its face. |
| A panic in play | Since `22fdee4` the report is in `<home>/<game>/crash-<time>.txt`: panic, backtrace, state from up to a second before. `ARENAVM_CRASH_AT=3` checks the hook ([crash reports](../features/crash-reports.md)). |
| A level returned to replays its arrival, or comes back as left when it shouldn't | Was the change asked for by the script world (only those keep)? Was a scene holding the camera when it was left? Was `noIntermission` called (`World::no_intermission`)? `Back to <map> as it was left` is printed on a return ([levels kept across level changes](../features/kept-levels.md)). |
| Try a late level again without replaying the chain | `ARENAVM_LOAD=auto` (or a name a drive's `save` step gave) with `--frames`. |
| Arrived at the wrong start after a level change | The trigger's `map$spot` or `spawnspot`; try `--map 'name$spot'`. An unknown spot gives the default start. |
| A door shuts before the team comes through, or never shuts | Its `spawnflags`: bit 32 waits for a script to close it, others close after `wait` (3 s). A save made before `4fb4bb2` keeps the old state ([doors](../features/doors.md)). |
| Only one leaf of a door opens | The leaves must share a name and be `func_door`s; bit 4 on the fired leaf keeps it alone (since `7eb72a5`). |
| The player can't move or turn freely | In a vehicle: the F8 dump's `in vehicle …` line; locked until the script unlocks it ([turrets](../features/turrets.md)). |
| A jump falls short or floats | The F8 dump's `gravity <n> (set by the level)` line ([level gravity](../features/gravity.md)). |
| A map won't draw or stand | `--arena-sweep <folder>`, `--arena-walk-check`. |
| "The script asked for a map that isn't there" | `next_level` named a map not in the data (after dropping any `$spot`). |
| Jump to another map | F1, then backquote for the list, or `[` and `]`. |
| A scene drags | With developer mode on, hold Return: script and world run eight times faster. |
| The game stays still and the pause sign shows | The `pause` command was pressed (P by default); press it again. It isn't taken while a menu is open. In a drive, a dead player's mission-failure screen also pauses play. |
| Lean, holster or aim does nothing | Lean is 0 while flying, paused, frozen or under a scene camera; holster and aim need the player able to fight. Aim zooms only a weapon with `setzoomfov`. Try `ARENAVM_PRESS="1 +leanright 3"` with `--capture`. |
| The view stays zoomed, or the scope stays up | `Arsenal::zoom_fov` must fall to 0: let go of aim, or the zoom stage must come back to none (`endzoom` or a weapon change ends it). `ARENAVM_TRACE_WEAPON=1` shows the hands' clips. |
