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
| `src/arena/script/mod.rs` | `start_level`, `step`, and the headless checks (`check`, `save_check`, `fight_check`, `visit_check`, `path_check`, `floor_map`, `sight_check`, `route_check`) |
| `src/arena/script/objectives.rs` | Objectives named in `global/objectiveslist.txt`, shown and completed by scripts |
| `src/arena/script/fx.rs` | What weapons', projectiles' and explosions' definitions play: sounds and effects (`World::fx`), since `17f8def` and `b03b4dd` ([arsenal](arsenal.md#effects-and-sounds)) |

**Items.** Realizes A-GEN-007.

**Known debt.** The script commands are all in `world.rs` (#16).

**Pending.** Elite Force's ICARUS scripts (R-EF-004, #9).

## Architecture Overview

### Compiling

`lang::compile(path, read)` compiles one script and the files it includes, each include taken
once (the shared scripts include each other freely). A first pass collects every function and
global, so declaration order never matters. A function that fails to compile is recorded in
`Program::errors` and does nothing when called; the rest of the script still runs. Global
variables with initial values get an `init` function that runs before `main`.

Since `2fc2c6c` a statement the compiler can't read doesn't fail its whole function
(`Parser::recovering_statement`): the code it had produced is dropped, the parser skips to the
statement's `;` (staying inside its block), the rest of the function compiles, and the slip is
recorded in `Program::skipped`, printed on load (`Script <map>: in <function>: left out a
statement …`) and counted by `--arena-script-check`. A block left open at the end of the file
still fails the function. `m7l1b-attrexian_colony.scr`'s four sewer-sighting threads each have a
stray `)` and failed before; they now compile. That the original's compiler gets past such a
slip is **assumed** from the level playing there; how it recovers isn't known.

Text is read as Windows-1252 (`ui::game_text`), as the game's files are.

Statements are `if`/`else`, `while`, `do … while ( … );`, `for`, `return`, `break`, `continue`,
declarations and expressions. `do` is a statement keyword only when a `{` follows it; the body
runs once before the first test, and `break` and `continue` work in it (`continue` goes to the
test). Until `3801d26` the compiler didn't know `do`, compiled the word as an expression and
the trailing `while` as a loop with an empty body, which spun until cut short by `BUDGET`.

Since `75ee751` a name ending `_x`, `_y` or `_z` that isn't a variable itself reads that component
of the vector variable before it (`Parser::load`: `vec_x` compiles as `vectorgetx(vec)`). The
Academy's turbolift script reads positions this way; before, the name compiled as unknown (0)
and the lift warped the player to the map's origin.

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
    P1 -->|None| P2a["talk::command (Use, remarks)"]
    P2a -->|no| P2["acting::command (characters)"]
    P2 -->|None| P3["entity commands in script/commands/"]
    WC["world commands in Binding::global"]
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

Whether a level left behind is kept doesn't depend on these variables: since `814ec67` it is
decided by the command `noIntermission` (`World::no_intermission`; **assumed** rule,
[levels kept across level changes](../features/kept-levels.md)).

An entity's own variables (`setfloatvar`, `getfloatvar` and their string and vector kinds) live on
the entity. Since `75ee751` reading one that no script has set falls back to the map's key of
that name (`Ent::keys`), as a float, text or three-number vector: the turbolift doors' direction
and the cab panels' destinations are the map's `uservar1` to `uservar4` keys. Before, they read
0 or empty, so both doors slid the same way and the panels sent the cab nowhere.
Saves from before keep working: their variables are sorted into the two scopes by name. Feature
page: [game variables](../features/game-variables.md).

### Triggers

`World::tick` moves entities with queued motion, keeps bound entities with what they are bound to
([below](#bound-entities-and-turning-lift-cabs)), then tests trigger volumes against the whole body (feet to head, the profile's `body` height). Use triggers
(`trigger_use`, `trigger_useonce`) answer the Use key from 64 units; others from 15. Touch,
use and fire threads start; `fire` follows `target` names and asks for a map on
`trigger_changelevel`, as `map$spot` when the trigger names a spawn spot. See
[use selection](../features/use-selection.md) and [lifts and riders](../features/lifts.md).

Since `75ee751` a trigger's volume goes with its entity: the test shifts the volume by how far
the entity has moved from where the map put it (`origin − start_origin`), so a panel bound to a
lift's cab can be used at the cab's other stop.

Since `ca64ba5` a thing with a touch thread (`ontouch`) and no trigger volume (a scripted model,
such as the rifle on its stand that starts deck 8's holodeck lesson) is touched by the player too:
when the player's body (22 units round the feet for EF2, feet to head) meets its `setsize` box, or a box
16 units round its origin when it has none (**assumed**), its thread starts with the player as
activator, once per entry, as a trigger's does. Before, only trigger volumes ran touch threads.

Since `8f87d91` touch triggers (`trigger_once`, `trigger_multiple`) read two `spawnflags` bits,
both **inferred** from how the maps use them:

| Bit | Meaning | Where the maps use it |
|---|---|---|
| 1 | The player doesn't set it off | Every damage trigger of a power coupling or plasma conduit, which the player could walk into before |
| 8 | Characters set it off | Consoles a teammate walks to (`m1l1b`'s elevator console, spawnflags 12), small doors creatures open |

Each tick `World::tick` collects the characters on their feet (live, shown, with an actor rig) and,
for a trigger with bit 8, tests their origins against the volume with no reach; the first inside
sets it off and becomes its activator. The player, when not kept out by bit 1, is tested as
before and is the activator when both are inside. Since `8f1d2c5` the flags that say whom a trigger answers are read, all but 16, projectiles ([triggers](../features/triggers.md)). Use triggers
answer only the player.

```mermaid
flowchart TD
    T["touch trigger volume"] --> F{"spawnflags & 1?"}
    F -->|no| P{"player's body inside<br/>(15-unit reach)?"}
    F -->|yes| X["player ignored"]
    T --> E{"spawnflags & 8?"}
    E -->|yes| W{"a live character's origin inside?"}
    P -->|yes| A["fire; activator = player"]
    W -->|yes| B["fire; activator = that character"]
```

Since `be65fb2` a call volume (`trigger_volume_callvolume`, a lift's floor) waits for its
passengers. `Ent::required` reads its `requiredentity` key as a list of names; a script's
`requiredentity <name>` adds a name to the key (`Ent::require`) rather than replacing it, so
scripts that call it several times (`m1l1c`, `m1l2b`, `m1l2c`, `m3l1a`, `m5l2a`) name everyone
they list (**inferred**; `m5l2a`'s script comment says all must be in it), and saves keep the
list with the keys. The volume fires only when the player is inside and every entity of every
name has its origin inside too. While the player stands in one, `World::call_volume_for` tells
the characters it names (or everyone, when it names no one) to come aboard
([actors](actors.md#lifts-and-the-players-way)).

Since `3947729` two more things happen as script movers move. `World::tick` calls
`World::carry_riders`, so characters standing on what moved ride with it as the player does
([characters on lifts](../features/characters-on-lifts.md)); since `aa96a4e` anything standing
up to 8 units over a moving platform's top rides it (`RIDE_GAP`, **assumed**), as scripts place
characters a little over a floor. And `moveto` measures its move from
`Ent::destination`, where a move under way ends, so a lift told again on the way (a call volume
fires about every half second) stops at its goal; before, `m1l1c`'s start lift went 16 units past.

Since `bde9ede` a trigger that fires remembers who set it off (`Ent::activator`, the player), and
`getLastActivatingEntity` answers it. `getTargetName` answers the name with its `$` (`$player`),
as scripts compare it, and `getRawTargetname` the bare name. Since `1bedc2a` `trigger_secret`
fires once, like `trigger_once`, and each fire adds one to `World::secret_areas`
([secrets](../features/secrets.md)).

`fire` keeps the entities a fire is passing through (`World::firing`) and skips any it reaches
again within the same chain, so entities that target their own name, directly or through
others, fire once per chain instead of recursing until the stack overflows (`53d498d`). After its
targets, anything fired with a `killtarget` key removes every entity of that name.

A trigger with `triggerondeath` and a durability is not fired by touch: it fires when damage
destroys it (see [death threads and spawning](../features/death-threads.md)). A trigger's
durability comes from its `health`; since `8a7088c` a trigger volume with no health that the map
marks `destructible` or `triggerondamage` (not `0`), or that a script tells `triggerondamage 1`,
gets the smallest durability there is, so the first hit destroys it: its `thread` runs (or it
fires, with `triggerondeath`) and it is removed. `m1l1b`'s and `m1l1c`'s plasma conduits open the
way on this way; before, shots passed through them and nothing ran. Things that are
not characters can travel a spline path (`followpath`, `Ent::follow`); `World::tick` moves them
first, at the path nodes' speeds. Characters take `followpath` and `blindlyfollowpath` in
`acting::command` instead and walk the node chain (since `578ec73`, see
[actors](actors.md#paths)).

### Push triggers and breakable brushes

Since `5e4bff7` (driving `m4l1a`'s shuttle bay) push triggers and breakable brushes act
([push triggers and breakable brushes](../features/push-triggers.md)):

| Entity | What happens | Where |
|---|---|---|
| `trigger_push`, `trigger_pushany` | `World::push_at(feet, height)` gives a `Push`: `Throw` toward the `target` (an arc topping out there with no `speed`, as Quake 3's jump pads; else straight at it), or `Blow` along the `angles`; speed 1000 without one (**assumed**); spawnflags not read. The game loop applies it to the player (`run`), `acting::pushed_by_triggers` to characters (`Actor::thrown`, not saved) | `world.rs`, `acting.rs`, `viewer/player.rs` |
| `func_explodeobject`, `func_explodingwall` | Fired, or shot past their health: `World::break_apart` removes the brush, rebuilds collision and queues its `doexplosion` in `World::bursts`, at the middle of `World::box_at`, played by `tick_all`. Debris, `dmg` and earthquake not done | `world.rs`, `acting.rs` |
| Touch triggers flagged for characters (8) | A character sets one off with its whole body, 15 units round its origin (the player uses 22) | `World::tick` |

Scripts also gained three ways to do harm: `suicide` (a character command, `ad05f01`), and `hurt
<amount>` and `kill` on any entity, the player included (`e99c0bd`), through `World::hurt_at`
([death threads](../features/death-threads.md)).

Since `2fc2c6c` `addrequireddamagemod <means>` on an entity adds a means of death (a weapon's
`meansofdeath`, compared without case) to `Ent::required_means`. While the list isn't empty,
`World::hurt_at` lets only those means through: any other harm does nothing, not even the
entity's `ondamage` thread (the check's place before `ondamage` is **assumed**; the game DLL's
event `0x103e6420` documents only what it does). The welding panels' shared script
(`global_weld.scr`, used by `m5l2a`, `m5l2b` and `m7l2b`) asks for the phaser and the vaporizer
this way. The list is saved (`EntState::required_means`).

Since `2fc2c6c` `fakeplayer` and `removefakeplayer` (no longer in `LATER`) make and remove a
stand-in for the player, and `model` given to a character changes its body
([the player's stand-in](../features/player-stand-in.md)). Since `eaeb098` a character's
unknown script commands are tried as named-flag commands (`setactorflag`, `disable`, `cripple`,
`setturretmode`, `in_alcove`, `notifyothersatdeath`, `flags +x/-x`,
`setcheckconeoffiredistance`; [named actor flags](../features/actor-flags.md)).

### Bound entities and turning lift cabs

`bind` keeps an entity at an offset from another (`Ent::bound`: parent and offset in the
parent's frame); `World::tick` puts it back there after the parent moves. Three changes let the
Academy's turbolifts run (`9b80be6`, `83d2152`):

| Change | How | Why it was needed |
|---|---|---|
| A `script_origin` starts at its map angles | `World::new` gives `script_origin` entities the rotation of their `angles` (or `angle`) key (`map_angles`); other entities' angles are read elsewhere | `m2l1`'s lecture hall cab turns 180 degrees between stops by turning the pivot it is bound to; `getangles` read 0, so the pivot never turned |
| A bound entity turns as its parent turns | `Ent::bound_turn` holds the parent's rotation when last followed (set by `bind`); when the parent has turned since, the child turns by the difference. Kept in saves (`EntState::bound_turn`; older saves load unturned) | The cab stayed facing one way while its pivot turned |
| A bound, turned inline model collides turned | `Ent::placed` turns its collider by its rotation about where the map put it (`Collider::placed`, [collision](collision-movement.md#turned-inline-models)), cached per rotation (`Ent::turned`); `World::colliders`, `solid_at` and the rider test use it. Spinning props stay translated only; since `38f7dc8` an unbound brush model a script turned is turned too, other unbound entities stay translated only | The turned cab's back wall stood across the doorway at the top |
| A bound entity follows its own script move | While a bound entity has motion under way (`Ent::motion`), its bind offset is recomputed from where the move has taken it, instead of the move being undone | `m2l2`'s first lift binds its north doors to the cab, then slides them open with a script move; they never moved, and the player was shut in at the bottom |
| A bound entity's own move is made on its parent (since `ad05f01`) | A move started while bound records its offset (`Motion::bound_from`); the bound pass places it at that offset plus the share of the move done, in the parent's frame, so the parent goes on carrying it, and re-binds it at the new offset when the move ends. A thing bound after its move began still goes where the move takes it | `m4l1a`'s cart body tips (`rotateXdown`) while the cart runs; it stood still in the world for the move and dropped the player riding the cart short of the derail |

```mermaid
flowchart TD
    P["parent moved or turned"] --> M{"child on a script move?"}
    M -->|"yes, began while bound (ad05f01)"| B["child = parent + parent rotation · (bound_from + share of move)"]
    M -->|"yes, began before the bind"| H["offset = parent⁻¹ · (child − parent): it stays where the move took it"]
    M -->|no| O["child = parent + parent rotation · offset"]
    B & H & O --> T{"parent turned since bound_turn?"}
    T -->|yes| R["child rotation turned by the difference; bound_turn updated"]
    R --> C["Ent::placed: collider turned about start_origin (cached)"]
```

### Scene cameras

`cuecamera` makes a camera entity the view, `cueplayer` gives it back; `$cam.load` reads a
`.cam` path, `follow` puts a camera on a path and `cut` restarts it; `fov` and `interpolatefov`
set the field of view. `World::view()` gives the view at this moment (a running cinematic's own
camera first). `letterbox`/`clearletterbox` move bars to 0.14 of the height each (**assumed**)
and back; `cam_fadeout`/`cam_fadein` darken the screen (`World::fade`). The game loop turns the
script's horizontal fov into a vertical one at no more than a 4:3 aspect (see
[game loop](game-loop.md#scene-cameras)). Feature page: [script cameras](../features/script-cameras.md).

Since `bde9ede`, `watch <entity>` on a camera (`Ent::watch`) makes `World::view()` turn it
towards that entity, at the middle of the body for the player or a character, whatever its path
or `angles` say. `World::played_through_camera()` is true when a camera is cued with no `.cin`,
`cinematic` flag, frozen player or letterbox: the level is then played through the camera, the
player drawn, fighting and with the HUD. Feature page:
[fixed-camera levels](../features/fixed-camera-levels.md).

### Skipping scenes

Since `e212c35`, `skipthread <name>` (no longer in `LATER`) keeps the thread a skip runs in
`World::skip_thread`; `Null` or an empty name clears it. `World::skip_scene` runs it once, and
only while a scene holds the player (`World::cinematic` or `World::frozen`); the game loop calls it
for Esc or Start with no menu open (the key **assumed**) and for a drive's `skip` step. It isn't
saved. A game whose rules say `LevelScripts::hurries_scenes` has no skip threads: `World::skip_scene` sets `World::hurrying`,
and the game loop runs the scene fast until the camera is given back (#84). Feature page: [scene skipping](../features/scene-skipping.md).

### Sounds

`playsound` queues a one-shot `Event::Sound` at the entity. Since `360c147` `loopsound` keeps a
sound going at the entity (`World::loops`) until `stoploopsound` or `stopsound`, and loops are
saved; the game loop hands them to the audio each frame ([audio](audio.md#looping-sounds-from-scripts)).

### Fades

`cam_fadeout`/`cam_fadein` take the colour's strength as their fifth argument (#75).

`alpha`, `fadein`, `fadeout`, `fade` and `displayeffect TransportIn`/`TransportOut` set an
entity's opacity (`Ent::alpha`) and where it is heading (`Ent::alpha_fade`); `World::tick` moves
it on. Below 0.05 the entity is neither drawn (`World::render_id`) nor solid. `World::fades()`
hands the renderer what is part see-through. The transport fades take 1.5 s
(`TRANSPORT_TIME`, **assumed**). Feature page: [fading](../features/fading.md).

Since `e24fcb9` a transport `displayeffect` also sets `Ent::beam` to a beam shader chosen from
the effect's kind by name (`beam_shader`: `transport`, or `transport-<kind>`; **inferred**), and
`World::beams()` lists the beams under way with a strength of `sin(π·t)` over the 1.5 s. Feature
page: [transporter beam](../features/transporter-beam.md).

### Sky camera and farplane

Since `481551e`, `rendereffects` on an entity acts on the sky camera only: `+skyorigin` makes it
`World::sky_origin`, `-skyorigin` clears it if it holds it, and any other render effect is counted
in `World::deferred`. `World::sky_view()` gives the chosen camera's origin (a `script_skyorigin`
until a script chooses) and the renderer id of its marker brush. `$world.farplane <distance>` and
`farplane_color <r g b>` set `World::farplane` (no fog at 0). Both are saved. Feature page:
[skies and sky cameras](../features/skies.md).

### Tricorder view modes

Since `ca3e78e`, `$world.addAvailableViewMode <mode>`, `removeAvailableViewMode` and
`clearAvailableViewModes` keep `World::view_modes` (lower case; before, they were only counted in
`World::deferred`), and `viewmode <mode>` on an entity other than the player sets
`Ent::view_mode` (`none`, `normal` or empty clear it). `World::view_mode` is the mode in use,
set by the tricorder ([arsenal](arsenal.md#tricorder-view-modes)). `World::render_id` gives no
renderer id to an entity whose view mode isn't the one in use, so it is drawn only in its mode.
Since `33c204b` the modes made available and the one in use are saved. Feature page:
[tricorder view modes](../features/tricorder-view-modes.md).

Since `7d1539a` `start_level` also reads `global/viewmodes.txt` into `World::view_mode_defs`
(`parse_view_modes`: per mode, `useFullBright` and `sendWhenNotInMode`), and `World::night_vision`
is the player's own view mode, switched by the `nightvision` key (`World::toggle_night_vision`)
without any script making it available. `World::shown_view_mode` is night vision when it is on,
else `World::view_mode`; turning night vision on clears the tricorder's mode and stepping the
tricorder turns night vision off. `render_id` compares an entity's mode with the mode showing,
and draws it outside its mode when that mode has `sendWhenNotInMode`. `World::full_bright` tells
the renderer to draw unlit ([rendering](rendering.md#view-modes-full-bright-and-the-screen-shader)).
Night vision is saved (`Save::night_vision`) and the dump shows `view mode: <mode>`. Feature page:
[night vision](../features/night-vision.md).

### Puzzles and the scan

Since `425d449` a `puzzle_object`'s settings and threads are entity keys under the map's own
names (`puzzleobject_itemtouse`, `_timetouse`, `_solvedthread`, `_itemusedthread`,
`_canceledthread`, `_failedthread`, `_timerhudname`), whether the map gave them or a script
command did; before, script commands kept them under private names and the map's keys were never
read. `World::puzzle_open` is true for a puzzle that is there, not done and told its item.
`World::tick_puzzle` starts one on Use within 128 units or when the tricorder's scan is on it
(`World::scanned`), runs its item-used thread, goes on while Use is held or the scan stays, runs
the canceled thread when let go, and after its time marks it done and runs the solved thread.
`puzzleobject_deactivate` marks it done; `_activate` and `_reset` open it. A script's
`puzzleobject_solved`, `_failed` and `_canceled` (a minigame's end) run the matching thread, and
only `_solved` marks it done (before, setting the failed thread marked it solved).

`setsize <min> <max>` gives a thing a box (`Ent::size`; `getmins` and `getmaxs` answer it), and
`archetype` on a thing that isn't a character is kept as a key: the scan finds things by them
and shows the archetype's descriptions (`World::scan_lines`). Feature page:
[puzzles and tricorder scanning](../features/puzzles-scanning.md).

### Settings and the player's footing

Since `425d449` `$player.isplayeronground` answers `World::player_grounded`, which the game loop
keeps from the player body each frame and the headless checks keep true; every `ent-training3`
lesson after the console waits on it. Since `33c204b` `getcvarfloat`, `getcvarint` and
`getcvar` answer the setting `skill` with `World::skill` (other settings: 0 or empty), and
`World::set_skill` sets the skill level and the harm scale it gives
([skill levels](../features/skill-levels.md)); `start_level` starts at Normal (1).

### Conversation choices

`branchdialog <name>` looks the name up in every `dialog/*.blg` (`find_branch`, `parse_branches`)
and leaves the `Branch` (question; options as text and thread) on `World::branch`. The game loop
shows it ([interface](ui.md#conversation-choices)); `World::choose(n)` makes choice `n` for
checks, and `World::run_thread` of any option's thread clears it. Since `33c204b` a choice still
waiting is saved and asked again on load.
Feature page: [branching dialogue](../features/branching-dialogue.md).

### Arrival

`World::arrive(spot)` places the player at a level's start: the `info_player_start` named `spot`,
otherwise the default start (the one with no `targetname`). It queues that start's `thread` and
gives the eye and facing. The game loop and every headless check arrive through it. Feature page:
[spawn spots](../features/spawn-spots.md).

Since `c0ccc52` the entity command `map` sets the entity's `map` key, the level a
`trigger_changelevel` goes to: the Enterprise turbolift points its deck's level change at the
next deck this way (**inferred** from the scripts' use; before, ignored). `World::start_thread_public`
lets the game loop queue a thread as a player start's is, for a level returned to.

Since `4b6d8cc` `waitforplayer` waits (`Wake::Condition("player")`) until the level's first frame
has run, as the player appears only after it, so the start's thread sees what `main` set up.
On `ent-deck8` the start's `justLoadedDeckThread` loads the visit's objectives by the visit
number `main` sets; returning at once, it loaded the objectives of visit 0 and visit 1 showed
none.

Since `2d3e1ae` `level_ai(0)` holds every character's AI and `level_ai(1)` lets it go
(`World::ai_held`; [actors](actors.md#state-machines)). Before, it was in `LATER` and ignored.

Since `4fb4bb2` `World::new` starts a brush entity as its map keys say: not solid when its
`notsolid` key is set (not 0), hidden when its `hide` key is, as the script commands of those
names would (48 hidden and 6 not-solid brushes across the maps; `m3l1a`'s airlock clip is one).
Since `7eb72a5` `World::fire` on a `func_door` opens every `func_door` of its name, unless the
fired one has `spawnflags` bit 4 (**assumed**) ([doors](../features/doors.md)).

Commands added in 0.9.3's commits:

| Command | On | What it does | Since |
|---|---|---|---|
| `physicsvar("gravity", n)` | `$world` | Sets `World::gravity`, which the player falls by; other variables ignored ([level gravity](../features/gravity.md)) | `ee84af6` |
| `useentity(thing)` | `$player` | Puts the player in a stationary vehicle (`arsenal::player_command`; [turrets](../features/turrets.md)) | `7f46d71` |
| `lock`, `unlock` | the vehicle the player is in | Keeps the player in, or lets Use get out | `7f46d71` |
| `pushable [0\|1]` | a character | Whether the player can push it aside (`acting::command`; [pushing characters aside](../features/pushing-characters.md)) | `7eb72a5` |

`physicsvar` and `useentity` are also in `LATER`, so on an entity that doesn't handle them they
are counted as deferred rather than unknown.

Changed in 0.9.4's commits ([scripted turns](../features/scripted-turns.md)):

| Command | Change | Since |
|---|---|---|
| `rotateXup`/`down`, `rotateYup`/`down`, `rotateZup`/`down` | Add to the entity's own pitch, yaw and roll (`Ent::pending` holds the turn as degrees; `turned_by` adds them when the move starts), so pitch and roll turn it about its own axes, not the world's. Deck 7b's shuttle ramp, facing south, now lowers its far end | `3e10cb3` |
| `getAngles` | Answers each angle from 0 to 360 (`script_angles`); `m4l1a`'s brace loop turns until its roll is below 350 | `38f7dc8` |
| Any turning move on a brush model | The brush collides turned (`Ent::placed` turns entities with a brush model as well as bound ones) | `38f7dc8` |
| `createcinematic` after a load | The object restored from a save reads its `.cin` again (`World::read_cinematic`), so `beginCinematic` plays ([saves](../features/saves.md)) | `9060cfa` |

### Deaths and spawners

`killthread`, `setgroupid` and `groupdeaththread`, whether from the map or a script, are entity
keys (`Ent::key` reads them case-insensitively). `World::hurt` (in `acting.rs`) calls
`World::died` when a character's health first reaches zero; `died` starts its `killthread` and,
when no member of its group is left alive, the group's `groupdeaththread`. Spawners keep the
commands for what they spawn under `spawnkey:` keys (`acting::SPAWN_KEY`); `acting::spawn_from`
makes the character and replays them, and `spawnnow` returns it. Since `425d449` a model with no
skeleton that is an item spawns as a pickup, and `spawneffectname` is kept as the spawner's
`spawneffect` key and played as a `displayeffect` on what it spawns. Since `09d4e3d` a spawner's
`modelname` is read from inside `models/`, and a model with no skeleton made in play, by a spawner
or a script's `spawn`, is drawn: `acting::show_prop` sets `Ent::prop` and queues it in
`World::new_props` for the renderer ([rendering](rendering.md#models-made-in-play)). The headless
checks clear the queue each step, as they do `new_bodies`. Feature page:
[death threads and spawning](../features/death-threads.md).

### Headless checks

The checks in `mod.rs` run a level with no window, stepping the VM, `World::tick` and
`acting::tick` at 20 steps a second.

| Check | Function | Notes |
|---|---|---|
| `--arena-script-check` | `check` | Arrives at the default start |
| `--arena-save-check` | `save_check` | Save, restore into a fresh level, compare all a save holds; names what differs and fails (R-GEN-004, [saves](saves.md)) |
| `--arena-fight-check <map>` | `fight_check` | Targets any live, mortal enemy, from each of four sides in turn (every 20 steps); stops at a level change |
| `--arena-visit-check <map[$spot]>` | `visit_check` → `visit_level` | One level per call of `visit_level`; with `ARENAVM_VISIT_LEVELS=n` follows n level changes carrying `game_vars` |
| `--arena-floor-map "map x0 y0 x1 y1 cell ztop"` | `floor_map` | Runs the script 5 s, then prints the floor's height over the area, a character a cell (since `425d449`; [drive routes](../features/drive-routes.md)) |
| `--arena-sight-check "map x y z radius [hx hy hz] [cell]"` | `sight_check` | Runs the script 5 s, then lists the places to stand or crouch with a clear shot at the point, nearest first (since `df6b579`; [collision and movement](collision-movement.md#where-a-player-can-shoot-from)) |
| `--arena-route-check "map x0 y0 z0 x1 y1 z1"` | `route_check` | Runs the script 5 s, builds the collision with doors and solid script entities, then prints `Nav::route` between the points as drive `go` lines (since `463cf5b`; [drive routes](../features/drive-routes.md)) |

`visit_level` walks to `World::trigger_spots` nearest first (trigger volumes, plus doors and
consoles a script hooked a use thread to and, since `425d449`, open puzzles; not characters, not
`triggerondeath` triggers), then to `World::exit_spots` (`trigger_changelevel` volumes). Since
`425d449` the exits are tried only once nothing new has been found to visit for about 30 s and
the fight hook hasn't hit anything in the last 5 s, so scenes and fights that open more come
first; once the triggers run out, the fight hook looks for targets within 6000 units instead of
2000. A script's
`stuffcmd` of `map`/`gamemap` ends the level as a level change, `disconnect` as reaching the
exit; any script console command counts as progress. It gives up after 900 s, or after 45 s with
nothing new (240 s while a script camera, cinematic or `cinematic` flag holds the scene). With
`ARENAVM_VISIT_FIGHT` it kills the nearest live enemy within 2000 units, or shoots the nearest
target (something with an `ondamage` thread or `triggerondeath`) once, every second. A
conversation choice is answered at once with `ARENAVM_CHOICE`'s option, or option 1, and printed
as `chooses n of <name>: <thread>`.

`ARENAVM_TRACE_FACE=<targetname>` prints that character's face, origin and mesh height every
step from `acting::tick` (with any check, or in the game loop).

## Added between 2fc2c6c and 7f62fbd

| Change | Where it is described |
|---|---|
| Trigger spawnflags, hurt volumes and who sets a trigger off | [triggers](../features/triggers.md) |
| Paths, script cameras and moves | [paths and cameras](../features/paths-and-cameras.md) |
| Projectiles fired by scripts, lobbed to their target | [projectiles](../features/projectiles.md) |
| Earthquakes and blasts | [blasts and earthquakes](../features/blasts-quakes.md) |
| Effects, weather and light groups | [effects](../features/effects.md), [weather](../features/weather.md), [lights](../features/lights.md) |

## Key Symbols

| Symbol | File | Role |
|---|---|---|
| `compile`, `Program`, `Function`, `Op`, `Value`, `BinOp` | `lang.rs` | Compiler and bytecode |
| `Parser::recovering_statement`, `Program::skipped` | `lang.rs` | A statement that can't be read left out, the rest of its function kept (since `2fc2c6c`) |
| `Ent::required_means`; `addrequireddamagemod` in `commands/damage.rs` | `world.rs`, `commands/damage.rs` | Only the listed means of death harm the entity (since `2fc2c6c`) |
| `fakeplayer`, `removefakeplayer` in `commands/player.rs`; `model` in `commands/characters.rs`; `make_player_stand_in`, `change_body` | `world.rs`, `acting.rs`, `commands/` | The player's stand-in and a character's new body (since `2fc2c6c`) |
| `RIDE_GAP` (8) | `world.rs` | How far over a moving platform a rider may stand (**assumed**, since `aa96a4e`) |
| `Value::finite` | `lang.rs` | Infinite waits become very large, so saves can write them |
| `Vm`, `Vm::new`, `start`, `step`, `describe`, `snapshot`, `restore` | `vm.rs` | Threads; text description; save state |
| `Host`, `Reply`, `Wake`, `Thread`, `VmState`, `BUDGET` | `vm.rs` | The VM's interface to the world |
| `truthy`, `float`, `text`, `vector` | `vm.rs` | Value conversions |
| `World`, `Ent`, `Event`, `View`, `Fade`, `PathNode`, `CameraRig` | `world.rs` | The world as scripts see it |
| `World::tick`, `fire`, `run_thread`, `take_threads`, `view`, `fade`, `letterbox` | `world.rs` | Per-frame running and camera state |
| `World::firing` | `world.rs` | Entities the current fire chain passes through (loop guard) |
| `World::arrive`, `start_threads` | `world.rs` | Arrival at a named or default player start; queued threads |
| `World::died`, `Ent::key`, `Ent::triggers_on_death`, `Ent::follow` | `world.rs` | Death and group death threads; case-insensitive keys; destroyed triggers; things following paths |
| `Ent::pending`, `turned_by`, `script_angles` (`commands/movement.rs`), `World::moved_by_script` | `world.rs` | A move asked for and not started (offset, and turn as pitch-yaw-roll degrees, `3e10cb3`); adding a turn to an entity's own angles; angles as scripts read them, 0 to 360 (`38f7dc8`); whether a script is moving an entity (`38f7dc8`) |
| `World::create_cinematic`, `World::read_cinematic` | `acting.rs` | A cinematic object and its `.cin`, read again for one restored from a save (`9060cfa`) |
| `World::hurt`, `World::aim_point` | `acting.rs` | Damage and death; the aim hook's target |
| `spawn_from`, `run_spawners`, `SPAWN_KEY` | `acting.rs` | Spawners |
| `show_prop`, `Ent::prop`, `World::new_props` | `acting.rs`, `world.rs` | A model with no skeleton made in play, to be drawn; those the renderer hasn't built yet (since `09d4e3d`) |
| `World::skip_thread`, `skip_scene` | `world.rs` | The thread a skip runs (`skipthread`); skipping the scene (since `e212c35`) |
| `World::colliders`, `solid_places`, `carried`, `transforms`, `render_id`, `fades` | `world.rs` | What collision and drawing need (`render_id` none for hidden, faded-out or other view mode); what is fading, by renderer id |
| `Ent::alpha`, `Ent::alpha_fade`, `TRANSPORT_TIME` | `world.rs` | Opacity and its fade; the transport effects' 1.5 s |
| `Ent::beam`, `beam_shader`, `World::beams` | `world.rs` | Transporter beams: shader and start; the kind-to-shader match; beams under way |
| `World::sky_origin`, `World::sky_view`, `World::farplane` | `world.rs` | The script's sky camera; distance fog and its colour |
| `World::view_modes`, `World::view_mode`, `Ent::view_mode` | `world.rs` | Tricorder view modes the scripts made available; the one in use; an entity shown only in one |
| `World::night_vision`, `view_mode_defs`, `ViewModeDef`, `parse_view_modes`, `NIGHT_VISION` | `world.rs` | Night vision on or off; each mode's `viewmodes.txt` entry (since `7d1539a`) |
| `World::shown_view_mode`, `full_bright`, `toggle_night_vision` | `world.rs` | The mode showing; whether it is full bright; the `nightvision` command (since `7d1539a`) |
| `Ent::required`, `Ent::require`, `Ent::is_call_volume`, `World::call_volume_for` | `world.rs` | A call volume's passengers (`requiredentity`); the volume the player stands in that wants a character (since `be65fb2`) |
| `World::carry_riders`, `Ent::destination` | `world.rs` | Characters carried by what they stand on; where a move under way ends, which `moveto` measures from (since `3947729`) |
| `World::fx` | `world.rs` | Effects, emitters and the last shot (`fx::Fx`) |
| `World::map_name`, `secrets`, `secret_areas` | `world.rs` | The level's name; collectibles taken this game; `trigger_secret` areas found (since `1bedc2a`) |
| `World::loops` | `world.rs` | Sounds entities loop until stopped (since `360c147`) |
| `World::played_through_camera`, `player_body`, `Ent::watch`, `Ent::activator` | `world.rs` | A camera cued without holding the player; the player's drawn body; what a camera watches; who last set a trigger off (since `bde9ede`; a character, for a trigger with spawnflag 8, since `8f87d91`) |
| `Ent::durability` | `world.rs` | What a shootable thing has left: its `health`, or the least there is for a `destructible`/`triggerondamage` trigger with none (since `8a7088c`) |
| `World::gameplay` | `world.rs` | The gameplay databases, loaded by `start_level` (since `2c54ed7`) |
| `Branch`, `parse_branches`, `find_branch` (`commands/sound.rs`), `World::branch`, `World::choose` | `world.rs` | Conversation choices from `dialog/*.blg` |
| `World::origin_of` | `world.rs` | Where a named entity stands (for `ARENAVM_LOOK`) |
| `World::chain_nodes` | `world.rs` | A node chain by `target`; used by things' and characters' paths |
| `World::on_ladder`, `tick_puzzle`, `trigger_spots`, `exit_spots`, `report` | `world.rs` | Ladders, puzzles, checks, the overlay |
| `World::puzzle_open`, `puzzle_progress`, `puzzle_shows_timer` | `world.rs` | A puzzle that can be used; its progress; whether its bar shows (not for `emptyhud`) |
| `World::scanned`, `scan_lines`, `Ent::size` | `world.rs` | What the tricorder scan is on; its descriptions' string keys; a `setsize` box (since `425d449`) |
| `World::player_grounded` | `world.rs` | `isplayeronground` (since `425d449`) |
| `World::skill`, `player_damage_scale`, `set_skill` | `world.rs` | The skill level scripts read; the harm scale it gives (since `33c204b`) |
| `World::solid_at` | `world.rs` | Solid entities at given points: what holds a driven player up |
| `World::vars`, `level_vars`, `game_vars` | `world.rs` | Variable scopes |
| `World::no_intermission` | `world.rs` | `noIntermission` was called: the next level change drops the kept levels (since `814ec67`) |
| `World::start_thread_public`; `map` in `commands/level.rs` | `world.rs`, `commands/level.rs` | Queue a thread from the game loop; a level change's map set by a script (since `c0ccc52`) |
| `getfloatvar`, `getstringvar`, `getvectorvar` in `commands/values.rs`; `Ent::keys` | `world.rs`, `commands/values.rs` | An entity's variable, or the map's key of that name when unset (since `75ee751`) |
| `Parser::load` | `lang.rs` | A name as a value; `name_x`/`_y`/`_z` as a vector's component (since `75ee751`) |
| `Ent::bound`, `Ent::bound_turn`, `Ent::turned`, `Ent::placed`, `Ent::solid_shape`, `map_angles` | `world.rs` | What an entity is bound to and the parent's rotation when last followed; its collider turned to its rotation, cached; a `script_origin`'s map angles (since `9b80be6`; own moves while bound since `83d2152`) |
| `Ent::on_touch`, `Ent::size` | `world.rs` | A touch thread on a thing with no volume, touched by the player against its `setsize` box or 16 units round it (since `ca64ba5`) |
| `World::ai_held` | `world.rs` | `level_ai(0)`: every character's AI held (since `2d3e1ae`) |
| `World::gravity`; `physicsvar` in `commands/level.rs` | `world.rs`, `commands/level.rs` | The player's gravity a level set (since `ee84af6`) |
| `World::new` (`notsolid`, `hide` keys); `World::fire` (door leaves) | `world.rs` | Brushes started as their map keys say (since `4fb4bb2`); a door's leaves opened together (since `7eb72a5`) |
| `World::vehicle`, `leave_vehicle`; `lock`/`unlock` in `commands/triggers.rs` | `world.rs`, `commands/triggers.rs` | The vehicle the player is in (since `7f46d71`) |
| `Wake::Condition("player")` | `world.rs` | `waitforplayer` until the level's first frame has run (since `4b6d8cc`) |
| `LATER`, `PLACED_BASE` | `world.rs` | Deferred commands; batch ids of placed models |
| `Binding` | `world.rs` | `Host` implementation, borrowing the world and the assets for one step |
| `parse_camera_path`, `sound_length`, `sound_path` | `world.rs` | `.cam` paths; sound length from headers; localised dialogue paths |
| `start_level`, `step`, `compile_script` | `mod.rs` | Entry points |
| `check`, `save_check`, `fight_check`, `visit_check`, `visit_level`, `path_check`, `floor_map`, `sight_check`, `route_check` | `mod.rs` | Headless checks; `floor_map` since `425d449`, `sight_check` since `df6b579`, `route_check` since `463cf5b` |
| `Parser::do_statement` | `lang.rs` | `do … while` |
| `Push`, `World::push_at`, `Ent::breaks_when_fired`, `World::break_apart`, `World::bursts` | `world.rs` | Push triggers and breakable brushes (since `5e4bff7`) |
| `Motion::bound_from` | `world.rs` | A bound entity's own move made on its parent (since `ad05f01`) |
| `hurt`, `kill` arms of `commands/damage.rs`; `suicide` | `commands/damage.rs`; `acting.rs` | Harm from a script (since `e99c0bd`, `ad05f01`) |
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
    pub fn run_thread(&mut self, name: &str);                  // an option's thread clears the choice
    pub fn choose(&mut self, n: usize) -> Option<String>;      // choice n from 1; the thread started
    pub fn view(&self) -> Option<View>;                        // a watching camera turned to its target
    pub fn played_through_camera(&self) -> bool;
    pub fn fades(&self) -> Vec<(usize, f32)>;
    pub fn beams(&self) -> Vec<(usize, Vec3, Quat, String, f32)>;   // id, origin, rotation, shader, strength
    pub fn sky_view(&self) -> Option<(Vec3, Option<usize>)>;        // origin, marker's renderer id
    pub fn origin_of(&self, name: &str) -> Option<Vec3>;
    pub fn trigger_spots(&self) -> Vec<(usize, Vec3, String)>;
    pub fn exit_spots(&self) -> Vec<(usize, Vec3, String)>;
    pub fn tick_puzzle(&mut self, dt: f32, feet: Vec3, using: bool, held: bool, scanned: Option<usize>);
    pub fn puzzle_progress(&self) -> Option<f32>;          // 0 to 1
    pub fn puzzle_shows_timer(&self) -> bool;
    pub fn scan_lines(&self, id: usize) -> Vec<String>;   // Description1..3 string keys
    pub fn set_skill(&mut self, skill: f32);              // 0 easy .. 3 very hard
    pub fn solid_at(&self, points: &[Vec3]) -> Vec<String>;
    pub fn skip_scene(&mut self) -> bool;                 // false: nothing to skip (e212c35, #84)
    pub fn can_skip(&self) -> bool;
    pub fn shown_view_mode(&self) -> &str;                // night vision, else the tricorder's (7d1539a)
    pub fn full_bright(&self) -> bool;                    // the mode showing has useFullBright
    pub fn toggle_night_vision(&mut self);                // on: the tricorder's mode is cleared
    pub fn call_volume_for(&self, who: usize) -> Option<usize>;   // be65fb2
    pub fn read_cinematic(&mut self, assets: &mut Assets, key: &str) -> Cin;   // acting.rs; for a restored object (9060cfa)
    pub fn player_switch_weapon(&mut self, by: i32, slot: Option<usize>);      // not in a disableinventory vehicle (1380a29)
}
fn turned_by(rotation: Quat, by: Vec3) -> Quat;   // pitch, yaw, roll degrees added to the entity's own angles (3e10cb3)
fn script_angles(rotation: Quat) -> Vec3;         // getAngles: pitch, yaw, roll from 0 to 360 (38f7dc8)
pub fn parse_view_modes(text: &str) -> BTreeMap<String, ViewModeDef>;   // global/viewmodes.txt
pub struct ViewModeDef { pub full_bright: bool, pub shown_outside: bool }
pub const NIGHT_VISION: &str = "nightvision";
pub struct World {
    // …
    pub fx: super::fx::Fx,           // effects and emitters alive, last shot
    pub view_modes: Vec<String>,     // tricorder view modes made available, lower case
    pub view_mode: String,           // the one in use; empty: none
    pub night_vision: bool,          // the player's own mode (7d1539a)
    pub view_mode_defs: Rc<BTreeMap<String, ViewModeDef>>,   // from global/viewmodes.txt
    pub map_name: String,            // the level's map name, lower case
    pub secrets: BTreeSet<String>,   // collectibles taken this game, "map x y z"
    pub secret_areas: u32,           // trigger_secret areas found on this level
    pub loops: BTreeMap<usize, String>,              // entity → looping sound path
    pub player_body: Option<(usize, String)>,        // the drawn body and its model
    pub gameplay: Rc<crate::arena::gameplay::Gameplay>,
    pub scanned: Option<usize>,      // what the tricorder scan is on this frame
    pub player_grounded: bool,       // isplayeronground; kept by the game loop
    pub skill: f32,                  // 0..3, the setting `skill`
    pub player_damage_scale: Option<f32>,   // SkillLevel-PlayerDamage at that level
    pub skip_thread: String,         // what skipping the scene runs; empty: none (e212c35)
    pub hurrying: bool,              // the scene is being run fast (#84)
    pub new_props: Vec<usize>,       // models made in play the renderer hasn't built (09d4e3d)
}
pub struct Ent {
    // …
    pub view_mode: Option<String>,   // drawn only in this view mode (`viewmode`)
    pub size: Option<(Vec3, Vec3)>,  // a box round the origin from `setsize`
    pub prop: bool,                  // made in play with no skeleton; drawn as a placed model (09d4e3d)
    pub durability: Option<f32>,     // health left; f32::MIN_POSITIVE for a destructible trigger with none (8a7088c)
}
pub struct Branch { pub name: String, pub question: String, pub options: Vec<(String, String)> }
pub fn parse_branches(text: &str) -> BTreeMap<String, Branch>;   // by lower-case name
impl Ent {
    pub fn key(&self, name: &str) -> Option<&str>;
    pub fn triggers_on_death(&self) -> bool;
    pub fn required(&self) -> Vec<String>;   // requiredentity names, lower case (be65fb2)
    pub fn is_call_volume(&self) -> bool;
    pub(super) fn solid_shape(&self) -> Option<Collider>;   // its collider where it stands, turned if bound (9b80be6)
    fn placed(&self, shape: &Collider, at: Vec3) -> Collider;
}
pub struct Ent { /* … */ pub(super) bound: Option<(usize, Vec3)>, pub(super) bound_turn: Quat,
                 pub(super) turned: RefCell<Option<(Quat, Collider)>> }
pub struct World { /* … */ pub ai_held: bool }   // level_ai(0) (2d3e1ae)
fn map_angles(e: &BTreeMap<String, String>) -> Quat;   // `angles` or `angle`, for script_origin
// acting.rs
pub fn spawn_from(world: &mut World, assets: &mut Assets, spawner: usize) -> Option<usize>;
pub fn show_prop(world: &mut World, id: usize);   // since 09d4e3d
pub const SPAWN_KEY: &str = "spawnkey:";
impl World {
    pub fn aim_point(&self, solid: Option<&Solid>, eye: Vec3, reach: f32) -> Option<Vec3>;
}
// mod.rs
pub fn start_level(assets: &mut Assets, map: &Bsp, name: &str) -> (World, Option<Vm>);
pub fn step(vm: &mut Vm, world: &mut World, assets: &mut Assets, dt: f32);
// world.rs (c0ccc52)
impl World {
    pub fn start_thread_public(&mut self, name: &str, current: Option<usize>);
}
pub fn fight_check(assets: &mut Assets, name: &str, weapon: &str) -> Result<()>;
pub fn visit_check(assets: &mut Assets, name: &str) -> Result<()>;   // name may end in $spot
pub fn floor_map(assets: &mut Assets, spec: &str) -> Result<()>;   // "map x0 y0 x1 y1 cell ztop"
pub fn sight_check(assets: &mut Assets, spec: &str) -> Result<()>; // "map x y z radius [hx hy hz] [cell]" (df6b579)
pub fn route_check(assets: &mut Assets, spec: &str) -> Result<()>; // "map x0 y0 z0 x1 y1 z1" (463cf5b)
```

## Debugging

| Symptom | Check |
|---|---|
| What doesn't the engine do yet? | `--arena-script-check`: scripts compiled (all 245; since `2fc2c6c` no function fails, and the statements left out are counted and listed, four in `m7l1b-attrexian_colony.scr`), levels run, threads still waiting, runaway loops, commands aimed at absent entities, and the unimplemented commands most used first. |
| A level stops part way | `--arena-visit-check <map>` walks into each trigger and prints objectives, the level's end, or the threads still waiting (`Vm::describe`). Add `ARENAVM_VISIT_FIGHT=1` where enemies or targets must be shot, `ARENAVM_VISIT_LEVELS=n` to follow level changes. |
| A level starts at the wrong place, or its set-up never runs | The level change's spot: `--map 'name$spot'`; `World::arrive` runs the start's `thread`. |
| A fight that counts deaths never ends | Is the death thread a key (`killthread`, `setgroupid`, `groupdeaththread`)? F8 dump shows keys; `--arena-fight-check <map>` reports `level ends:` when the fight's thread changes level. |
| A character waits in a cubby, or a grate never breaks | Since `5e4bff7` push triggers throw characters and `func_explodeobject` breaks when fired; is the character's way out player clip (it now passes) or monster clip (it now stops)? See [character clips and bodies](../features/character-clips.md). |
| A bound thing is left behind, or a rider dropped | Since `ad05f01` a bound entity's own move or turn is made on its parent; a move begun before the `bind` still isn't. |
| A scene waits on a death that never comes | `suicide` (since `ad05f01`) and `hurt`/`kill` (since `e99c0bd`) are commands now; `ARENAVM_TRACE_PRINT` shows what the script prints while it waits. |
| Stack overflow while firing | Should not happen since `53d498d`: `World::firing` stops looping chains. |
| What is the script waiting for, in play? | Caps Lock overlay: the first eight threads; F8 dump: all of them. |
| A whole group of props should move | A command to a name reaches every entity with it (since 0.8.3), except `get…`, `is…` and once-only commands. |
| A conversation stalls | Since `ad04fa1` `branchdialog` runs. `Branch dialog <name> isn't in the data` means no `.blg` defines it. In the visit check, look for `chooses n of …`; try another option with `ARENAVM_CHOICE=n`. |
| Esc doesn't skip a scene | Has the script given a `skipthread` (and not cleared it with `Null`)? Is a scene holding the player (`cinematic` or frozen)? In Elite Force, is a script's camera on? Esc is ignored in a `--frames` run; use the drive's `skip`. |
| A spawner's thread retries for ever | `spawnnow` returned `NULL`: no `modelname`, or a model that is neither skeletal nor an item. Paths are read from inside `models/` since `09d4e3d`. |
| A scene camera frames badly | `ARENAVM_TRACE_VIEW=1` prints its position, angles and fov each frame; compare with the `.cam` file. A camera with `watch` set ignores its angles. |
| A teammate reaches a console and nothing happens | Is the trigger's `spawnflags` bit 8 set? Since `8f87d91` only then do characters set a touch trigger off; the F8 dump shows its keys. Bit 1 keeps the player out. |
| A shot target (a conduit, a coupling) takes hits and nothing runs | Does it have a `health`, or `destructible`/`triggerondamage`? Since `8a7088c` a trigger with either mark and no health goes at the first hit; one with neither isn't shootable. |
| A script's comparison of a target name never matches | `getTargetName` answers `$name` since `bde9ede`; `getRawTargetname` the bare name. |
| A ramp or brace a script turns rolls the wrong way, or a script's angle loop stops at once | Since `3e10cb3` `rotateX`/`rotateZ` moves turn about the entity's own axes; since `38f7dc8` `getAngles` answers 0 to 360. `ARENAVM_TRACE_PRINT=1` shows what the script prints of its angles ([scripted turns](../features/scripted-turns.md)) |
| A scene after a load fades to black and never plays | A cinematic object made by `createcinematic` reads its `.cin` again on load since `9060cfa`; before, `beginCinematic` did nothing after a load |
| A brush that should start hidden or passable doesn't | Its `hide` or `notsolid` map key (since `4fb4bb2`); the F8 dump shows its keys. |
| `useentity on <path>` in the script check's unknown commands | The thing's model definition has no `classname StationaryVehicle`, so it isn't taken as a vehicle. |
| An Enterprise turbolift goes nowhere | Since `c0ccc52` the `map` command sets the deck's `trigger_changelevel` destination; the F8 dump shows the entity's `map` key. |
| A lift waits for ever | Its call volume needs everyone its `requiredentity` names (since `be65fb2`): the dump's trigger line ends `, needs <names>`. Each must stand in the volume; a character that can't reach the lift's helper nodes holds it. |
| A lift stops past or short of its floor | Since `3947729` a repeated `moveto` is measured from where the move under way ends. |
| A lift's doors both slide the same way, or its panel sends it nowhere | The script reads the map's `uservar` keys with `getfloatvar`/`getstringvar`; since `75ee751` an unset variable falls back to the key. The F8 dump lists an entity's keys. |
| A panel on a lift works only at one stop | Since `75ee751` trigger volumes move with their entity; before, the volume stayed where the map put it. |
| The player is warped to the map's origin | A `vec_x` read compiled as unknown before `75ee751`; `--arena-script-check` lists unknown names. |
| A cab turns but its walls block the doorway, or it doesn't turn | Is it bound to a `script_origin` (which starts at its map angles since `9b80be6`)? Bound inline models turn and collide turned since `9b80be6`; a drive's `go` that gives up prints the solid entities just ahead (`World::solid_at`, which tests the turned shape). |
| Doors bound to a lift don't open | Since `83d2152` a bound entity's own script move isn't undone by the bind. |
| A start thread runs before `main` has set things up | `waitforplayer` waits for the first frame since `4b6d8cc`; a thread that doesn't call it still runs at once. |
| Touching a scripted model does nothing | Since `ca64ba5` things with an `ontouch` thread and no volume are touched against their `setsize` box or 16 units round them; a hidden or removed one isn't. |
| Enemies fire from the first frame of a lesson | `level_ai(0)` is acted on since `2d3e1ae`; `ARENAVM_TRACE_SOUND=1` shows when fire starts. |
| A route between two places is unknown | `--arena-route-check` prints the path-node route as `go` lines (since `463cf5b`). |
| Night vision does nothing, or the world is unlit | `World::night_vision` and `full_bright`; the dump's `view mode:` line. A missing `global/viewmodes.txt` leaves `view_mode_defs` empty: night vision then tints but isn't full bright. |
| Something shows only through the tricorder | It has a `viewmode`: it is drawn only while `World::view_mode` matches. `ARENAVM_TRACE_WEAPON=1` prints the mode in use and those available. |
| A puzzle never solves | Has it been told its item (`puzzleobject_itemtouse`)? Its threads are keys under their `puzzleobject_*` names in the F8 dump, whether from the map or the script. In the real loop, hold Use within 128 units or hold the tricorder's fire on it for its `puzzleobject_timetouse`. |
| A lesson waits for the player to land | `isplayeronground` answers `World::player_grounded` since `425d449`; flying makes it false. |
| A script's skill test goes the wrong way | `getcvarfloat skill` answers `World::skill`, from `skill` in `settings.cfg` (Normal in the checks). |
| The visit check leaves a level too early or too late | Since `425d449` it tries exits only after about 30 s with nothing new and nothing left for the fight hook; use `ARENAVM_VISIT_FIGHT=1` where targets must be shot. |
| A loop freezes nothing but never ends | Over `BUDGET` operations a thread is cut short and counted in `Vm::runaway` and `Vm::spinners`. A `do … while` loop that spins was a compiler gap before `3801d26`. |
