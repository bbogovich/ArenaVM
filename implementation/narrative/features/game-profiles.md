# Per-game profiles

## What

The engine knows which game the player's data is and applies that game's body size, speeds,
crouch and falling damage. A profile holds only what differs between games as an engine sees
them, never levels, story or characters.

Since `bb6d158` each game's code is in its own folder: `src/games/alice/` and `src/games/ef2/`,
with `src/games/mod.rs` choosing. Elite Force II's own rules (its profile, step heights, default
controls, the Borg's adaptive armour and the file names its data doesn't give) are in
`src/games/ef2/` (`4ea464e`); `src/arena/` names no level or character. The first Elite Force has `src/games/ef1/` (issue #6). Since issue #5
`src/arena/` names no game package and no `GameId::` variant either: what differs is declared in
the profile's `Rules` ([below](#what-a-game-declares)). The profile also gained
`half_width`, `round_body`, `crouched_eye`, `grabs_ledges`, `one_sided` and more
([player body](player-body.md)).

## How

`games::detect` reads the first `maps/*.bsp` in the data and picks a profile from its magic:
`FAKK` → Alice, `EF2!` → Elite Force II, `IBSP` → Elite Force when the data also holds compiled level
scripts (`real_scripts/*.ibi`, `ef1::is_data`), else the Quake 3 family. `games::activate` stores it once
for the run; `games::active()` reads it anywhere and returns Alice's profile if none was set (in unit tests, with Elite Force II's names, which the
shared tests' data is written with).
Shared modules read the profile instead of constants: `movement.rs` (speeds, crouch jump),
`collision.rs` (body height), the arena game loop (eye height, crouch, falling damage). See the
table of values on [game profiles](../architecture/game-profiles.md#the-profiles).

Items: R-GEN-001, R-GEN-002, R-EF-001; A-GEN-001, A-EF2-001, A-EF-001.

## What a game declares

`Profile::rules` is a `&'static Rules`: plain data and function pointers, no trait and no
registry. `Rules::NONE` declares nothing and the shared loop runs without the rule. Elite Force
II declares `games::ef2::RULES`; Alice declares the two map facts, her drawing, collision, sounds and set-up;
Elite Force declares its own keys, where its maps begin, its level scripts and, for drawing, what stands in them (`games::ef1::RULES`); the Quake 3 family declares
nothing but Elite Force II's default keys, which it already used.

| Field | What it gives | With nothing declared |
|---|---|---|
| `plays_elsewhere` | The game plays on its own path, so the arena path only extracts from it (Alice) | Plays on the arena path |
| `fog_in_map` | Fog comes from the map, not the level script (Alice) | The script's `farplane` |
| `keys` | Commands and the keys they start with | No keys |
| `commands` | The control list of a game that plays on its own path: label, key and pad button (Alice) | Preference files keep their bindings as they are |
| `door_shut_sound` | A shut door's sound | None |
| `stand_in_model` | The player's stand-in before a script names a model | No stand-in without a script's model |
| `check_weapon` | The weapon `--arena-fight-check` uses | The check says the game names none |
| `effect_kind` | The kind `displayeffect` shows when a script names none (`federation`) | Empty |
| `rain_splashes` | The two splash effects of rain | No splashes |
| `fonts`, `click_sound` | The menus' fonts and click | The first fonts found, silence |
| `add_to_menu` | ArenaVM's own widgets on this game's screens (`games/ef2/menus.rs`) | Nothing added |
| `files` | Data files and folders read by convention: the language folder, font pictures, behaviour packages, lens flare, view modes, objectives, cinematics, and the gameplay database's object names | Each is not read; no file answers to a name without its language folder |
| `screens` | Menus and HUD screens the engine shows itself: health, weapon, zoom, boss and pause displays, level exit, pause menu, failure, choice, loading and save screens | Not shown |
| `classes` | Map entity and item classes beyond the family's common ones: use and secret triggers, call volumes, ladders, breakables, puzzles, armour | No entity or item of those kinds acts as one |
| `clips` | Animation, tag and morph names: weapon clips, alcove, pain, landing, mouth and blink shapes, transporter effects, and the night-vision mode | No clip is chosen by name; no night vision |
| `dissolving` | The kinds of harm that dissolve a body | Nobody dissolves |
| `bleeding` | Which harm draws blood, how often and how big | No blood |
| `guard` | Shield armour taking hits from the front (`adapt::through_guard`) | Harm goes through |
| `adaptive` | Adaptive armour: who wears it, learning, carrying, forgetting, its shield's shader | Nobody adapts |
| `drawing` | How the world is drawn differently ([rendering](../architecture/rendering.md#what-a-game-declares-for-drawing)) | `Drawing::NONE` |
| `collision` | What its solids do differently ([collision](../architecture/collision-movement.md#what-a-game-declares-for-collision)) | `collision::Rules::NONE` |
| `sounds` | What the mixer is told ([audio](../architecture/audio.md)) | `Sounds::NONE`: the script's soundtrack, no body sounds |
| `arms` | Its own weapons, items and display ([Elite Force's weapons](elite-force-weapons.md)) | The shared arsenal's, from model definitions |
| `level_scripts` | The game's own script machine: start, tick, save, restore and check ([compiled level scripts](compiled-level-scripts.md)). What goes off in the map is handed to it | The shared scripts and targets |
| `setup_command` | The set-up commands a setup window drives, tried at start-up on the active game | No set-up commands |
| `data_ready` | Whether the configured data folder is complete | Its `.pk3` files are enough |

The learnt state and the shield effect stay shared data, `Adaption` and `Shield` in
`src/arena/script/adaption.rs`, with the field names saves already use, so earlier saves load.
The random numbers are drawn at the same points as before (the plasma shotgun's chance of blood,
the choice of shield patch).

### Where the line was drawn

Moved to `src/games/ef2/`: rules, and names and values that only Elite Force II's content gives a
meaning to (the table above; the names are in `names.rs`, since #35). Left in `src/arena/`: what the
script language, the shared model, menu and choice file formats define (command names such as
`cleararmoradaptions`, `branchdialog`, `becomemodbarinskill`, `puzzleobject_*`, `setturretmode`, the
`inalcove` flag, morph keywords), the entity classes and clip names other games' data has too
(`idle`, `walk`, `trigger_once`), the field names of the gameplay database's records
(`CombatGunIdle` and the like, which give the clip), and the harm the loop deals itself (`crush`,
`suicide`, `explosion`). `src/arena/extract.rs` never exports a `code/` folder, whatever the game.

Not settled: numbers and behaviour read from Elite Force II's game DLL (a switch's reach, a hurt
trigger's interval, the actors' behaviour) still run in the shared loop. Which of them another game
shares shows when a second game plays its levels: Elite Force's scripts run since issue #9, but its characters
don't exist yet. The Quake 3 family borrows Elite Force II's
default keys.

## Where the line was drawn

Moved to `src/games/ef2/`: rules, and names and values that only Elite Force II's content gives a
meaning to (the list above). Left in `src/arena/`: what the script language or the shared model
format defines (command names such as `cleararmoradaptions`, `ShieldArmor`, `becomemodbarinskill`,
`puzzleobject_*`, `nightvision`, `setturretmode`; entity classes; tag names), and the harm the
loop deals itself (`crush`, `suicide`, `explosion`).

Ambiguous, left in shared code for a later decision, when a second game shows which side each
belongs on:

- data files loaded by convention: `global/behaviorpackages.txt`, `global/viewmodes.txt`,
  `global/objectiveslist.txt`, `global/lensflare1.txt`, `global/emitters.scr`, `ui/*.urc`,
  `maps/*.scr`;
- HUD names `healthhud`, `pausehud`, `weaphud`, `zoomhud`, `bosshud`;
- the Borg alcove's clips `alcove_idle`, `alcove_activate`, `alcove_deactivate` and the
  `inalcove` flag, and clip names taken from database fields (`CombatGunIdle` and the like);
- gameplay database object names `ReflectionModel-<kind>` and `SkillLevel-PlayerDamage`;
- the Quake 3 family borrowing Elite Force II's default keys.

## Where

| File | Symbols |
|---|---|
| `src/games/mod.rs` | `GameId`, `Profile`, `Q3`, `QUAKE3_LANDING`, `detect`, `activate`, `active` |
| `src/games/alice/mod.rs` | `PROFILE`, its `Rules`, `COLLISION` |
| `src/games/alice/sound.rs`, `src/games/alice/data_setup.rs` | `SOUNDS`; `command`, `data_ready` |
| `src/games/alice/drawing.rs`, `src/games/alice/map_props.rs` | `DRAWING`; `load` |
| `src/render/drawing.rs` | `Drawing`, `Drawing::NONE` |
| `src/collision.rs` | `Rules`, `Rules::NONE` |
| `src/games/mod.rs` | `Rules`, `Rules::NONE`, `Bleeding`, `Guard`, `Adaptive` |
| `src/games/ef2/mod.rs` | `PROFILE`, `RULES`, `BLEEDING` |
| `src/games/ef2/menus.rs` | `add`, `FONT`, `SMALL_FONT`, `CLICK_SOUND` |
| `src/games/ef2/names.rs` | `FILES`, `SCREENS`, `CLASSES`, `CLIPS` |
| `src/games/mod.rs` | `Files`, `Screens`, `Classes`, `Clips`, each with `NONE` |
| `src/games/ef1/mod.rs`, `src/games/ef1/controls.rs` | `PROFILE`, `RULES`, `is_data`; `DEFAULTS` |
| `src/arena/script/adaption.rs` | `Adaption`, `Shield` |
| `src/arena/mod.rs` | `command` calls `detect`, then `activate` unless the game plays elsewhere |
| `src/movement.rs` | `Player::tick` reads `jump_speed`, `crouch_jump`; `ground_speed` reads `run_speed`, `walk_speed`, `crouch_speed` |
| `src/collision.rs` | `World::from_bsp` starts `body_height` at `profile.body`; `crouched` |
| `src/arena/viewer/player.rs` | Crouch, eye, `hard_landing`; `flight` flies at 1.5 times `run_speed`, 5 times with Shift |

## Why

- **One binary, data decides.** The player points at their discs; nothing else has to say which
  game it is. The map magic is unambiguous and cheap to read.
- **Alice untouched.** `active()` defaults to Alice and Alice's values equal Looking Glass's old
  constants, so the inherited code behaves exactly as before without knowing profiles exist.
- **Elite Force told by its scripts.** Its maps have the stock format's magic, so the magic alone can't
  tell it from Quake 3. Compiled level scripts are part of its single-player game and no other game's data
  here has the folder.
- **Engine, not game.** The plan's ground rule: a profile holds engine differences only.
- **Values with their source.** EF2's speeds and jump are from the game's `game.cfg`; its body
  heights (since `b143f54` 96 standing and 49 crouched, from the game; before, 92 and 54 were
  assumed) and falling damage are **assumed** and marked so in the
  code and in `ARENAVM.md`. Its eye is 85 since `2fc2c6c`: the default of the game DLL's
  `sv_defaultviewheight` (`gamex86.dll` `0x10539a14`, read statically; 88 was assumed before).
  Elite Force's (since issue #41) are read from its own programs, each listed with its address in
  `docs/games/ef/README.md`; only its falling damage is **assumed**.

## How to test

| Test | Expect |
|---|---|
| Unit tests `the_player_has_the_games_own_figures` (`games/ef1/mod.rs`), `a_crouch_has_its_own_speed` (`movement.rs`), `flying_is_no_more_than_twice_the_run_unless_hurried` (`arena/viewer/player.rs`) | Pass |
| `arenavm --data <discs> --arena-check` | Runs on the arena path (EF2 detected); `85 maps, 0 failed` |
| `arenavm --data <BaseEF> --arena-walk-check` | Elite Force under its own profile; last line `104 of 104 maps: player stands and walks` |
| Unit tests `elite_force_is_told_from_other_stock_format_data`, `elite_force_declares_only_its_own` (`src/games/mod.rs`) | Pass |
| `arenavm --data <alice base> --validate-all` | Runs on the Alice path; last line `PASS:` |
| `arenavm --data <discs> --arena-path-check "<map> x y z 1 0 jump 64"` | Jump height and distance from EF2's values |
| Unit tests in `src/movement.rs` and `src/games/alice/checks/shared_tests.rs` | `brisk_walking_speed_and_running_are_stable` and `walking_and_running_jumps_use_normal_height_without_self_damage` (Alice values) |
