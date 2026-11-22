# Deviations

Where the build departs from the plan documents, and why. There is no ArenaVM specification yet,
so the "shared design" here is the plan set in `ArenaVM/docs/`: `FEASIBILITY.md` (2026-10-18),
`EXTRACTOR.md` and `MODDING.md` (October 2026), and `IMPLEMENTATION_PLAN.md` (2026-11-08), which
supersedes the feasibility study wherever they disagree.

## Summary

| ID | Planned | Built | Decided |
|---|---|---|---|
| DEV-1 | A new C++20 core, GPL-2.0-or-later, harvesting ioquake3, OpenJK and Lilium Voyager code | A fork of Looking Glass in Rust, MIT | 2026-11-08 (`IMPLEMENTATION_PLAN.md`) |
| DEV-2 | Godot as the first frontend, with generated Godot shaders | The Looking Glass renderer (macroquad, OpenGL) | 2026-11-08 |
| DEV-3 | Alice out of scope (Übertools branch) | Alice supported through the inherited code; Übertools (EF2) is the first new game | 2026-11-08 |
| DEV-4 | Elite Force (stock id Tech 3, `IBSP`) first | Elite Force II (`EF2!`) first; `IBSP` deferred to Phase 9 | 2026-11-08 |
| DEV-5 | macOS and Linux | macOS on Apple silicon first; Windows kept from source; Linux not targeted | 2026-11-08 |
| DEV-6 | Game logic in a Lua game pack per game | Each game's own scripts run by a VM in the engine; profiles hold only engine differences | 2026-11-08 |
| DEV-7 | Extractor as a separate C++ program, `avm-convert` | `arenavm --extract`, inside the engine | Built 2026-11-08 (`EXTRACTOR.md` header) |
| DEV-8 | Skeletal models exported as morph targets per frame | Real glTF skins with named animation clips | Built 2026-11-08 |
| DEV-9 | Godot `.tscn` next to each export; `--materials shader`; `--target` | Not built; one PBR material mode; `--lighting original\|relight` only | Open |
| DEV-10 | Blender add-on rebuilding shader node groups and NLA strips | Add-on applies lightmaps only | Open |
| DEV-11 | Extractor CLI `extract --game ef …` with `maps\|models\|sounds\|video\|all` | `--extract map\|model\|files <name\|all>`; the game is detected | Built |
| DEV-12 | Physics values measured from the original | EF2 body heights, falling damage and ladder speed assumed (marked in code); the eye taken from the game DLL since `2fc2c6c` | Open |
| DEV-13 | macroquad from crates.io, unchanged (as inherited from Looking Glass) | macroquad 0.4.14 vendored in `vendor/macroquad` with one change, patched in through `[patch.crates-io]` | Built 2026-11-10 (`8c969d5`) |
| DEV-14 | Version 0.9.0 is Phase 8's (Modding) app | 0.9.0 marks a Phase 7 milestone: mission 1 played through in the real loop | 2026-11-10 (`74c2911`) |

## DEV-1 — Rust fork of Looking Glass instead of a new C++ core

**Planned** (`FEASIBILITY.md`): a C++20 core with a C API and several frontends, GPL, harvesting
ioquake3's BSP loading, traces, `pmove` and QVM interpreter, OpenJK's ICARUS and Lilium Voyager's
Elite Force changes.

**Built**: ArenaVM is Looking Glass (Rust, MIT) extended. Its format readers, renderer, collision,
movement and audio already handled Ritual's Übertools branch, the same family as EF2.

**Why**: EF2 is on the Übertools branch, so Looking Glass was a much closer starting point than it
would have been for the first Elite Force. Staying MIT follows the "MIT by default" licensing
policy; no GPL code is needed. ioquake3, OpenJK and Lilium Voyager must not be copied in without
first deciding to move to GPL.

!!! note "Vault record corrected"
    An earlier vault memory note (2026-11-08) said the ArenaVM implementation was GPL-2.0-or-later
    and used ioquake3. It was superseded on 2026-11-10 by a note recording that ArenaVM is MIT,
    forked from Looking Glass, and copies no GPL code, which matches `LICENSE-MIT` and `Cargo.toml`.

## DEV-2 — No Godot frontend

**Planned**: Godot fly-through viewer as milestone M1, the go/no-go for Godot, with Q3 shaders
translated into generated Godot shaders. **Built**: the inherited macroquad/OpenGL renderer,
extended for EF2 materials. **Why**: the fork already draws Übertools maps; Godot remains a target
for the extractor's output, not a runtime.

## DEV-3 and DEV-4 — Alice kept; EF2 first

**Planned** (2026-11-07): stock id Tech 3 only, Elite Force first, Alice dropped because Looking
Glass covers it. **Built**: the fork carries Alice, and EF2 comes first because it shares
Alice's branch. The stock `IBSP` path exists as a table entry, untested on real data
(Phase 9).

## DEV-5 — Platforms

**Planned**: macOS and Linux, with Linux from M1. **Built**: macOS on Apple silicon (apps require
macOS 26.0); the Windows code is inherited and unverified; no Linux work.

## DEV-6 — The game's own scripts, not a Lua game pack

**Planned**: entities and game logic in Lua per game; an ICARUS adapter for Elite Force's
scripted sequences. **Built**: a compiler and VM for EF2's own `.scr` language, and a runner for
its `.st` state machines. **Why**: the ground rule "engine, not game": levels, story and
characters come only from the player's data, so the engine implements what the scripts' words
mean instead of re-writing each game's logic.

## DEV-7 to DEV-11 — The extractor

`EXTRACTOR.md`'s own header records the change: the tool is `arenavm --extract`, part of the
engine, not a separate C++ `avm-convert`, and skeletal models export as real skins with clips,
not morph targets. The `.tscn` files, shader-faithful materials, `--target` conveniences, RoQ
export and X3 capture are not built.

## DEV-12 — Assumed physics values

The plan's risk table expected movement to be measured from the original. EF2.exe is never run,
so the body heights (92 and 54), falling damage (Quake 3's) and ladder speed (150) are assumed
and marked as such in `src/games/mod.rs`, `src/arena/viewer.rs` and `ARENAVM.md`. Walk speed, run
speed and jump come from the game's `game.cfg`.

**The eye is no longer assumed** (`2fc2c6c`). Since `eaeb098` the game logic DLL
(`gamex86.dll`) is read statically, never run, to check how characters and scripts behave
([below](#values-taken-from-the-game-dll)). Its cvar `sv_defaultviewheight` defaults to 85 (the
string at `0x10539a14`), which the player code applies as the view height at spawn and in the move
code (`0x102866bd`, `0x1028ca27`; **derived**), and nothing in the data overrides it. The EF2
profile's `eye` is now 85. Before, it was an assumed 88, which `3947729` had found consistent with
the characters (Chell's feet within 2 units of the player's floor, her mesh 91 units tall,
Tuvok's 97); that was consistency, not a measurement. The eye height also places the player's Use
selection and the sight line characters test against.

## DEV-13 — A modified vendored copy of macroquad

The plan documents don't cover this; it is recorded as a deviation because a modified copy of an
existing dependency is a lasting choice the code alone doesn't explain.

**Before**: macroquad was an ordinary crates.io dependency, pinned `=0.4.14`, used unchanged.

**Built** (`8c969d5`, merged in `ac76418`): the published macroquad 0.4.14 is copied into
`vendor/macroquad` (examples and tests left out) and replaces the crates.io package through
`[patch.crates-io] macroquad = { path = "vendor/macroquad" }` in `Cargo.toml`. `Cargo.lock` no
longer records a registry source or checksum for it. One change, in `src/quad_gl.rs`
(`QuadGl::draw`) and `src/lib.rs` (`end_frame`): each flush writes all its draw calls' vertices
and rebased `u32` indices into one shared buffer pair, a pair per flush in a frame, and draws
each call at its offset, instead of a buffer pair per draw call rewritten between draws. Nothing
else in macroquad changed. The change is recorded in the header of `vendor/macroquad/Cargo.toml`
and in `THIRD_PARTY_NOTICES.txt` under `macroquad-0.4.14`. The licence stays MIT OR Apache-2.0;
both licence files are in the copy.

**Why**: on macOS the GL-on-Metal driver submits its command buffer at every
`glBufferSubData`, so each draw call cost about 0.1 ms of kernel time and frame time followed the
draw-call count. Measured with `ARENAVM_TRACE_FRAME=1` (median of frames 60–160, Retina
2400×1360), before → after:

| View | Before | After |
|---|---|---|
| training3 at Tuvok (`220 -2402 -40`, yaw 77, pitch -34) | 65.3 ms (15 fps) | 13.6 ms (74 fps) |
| training3 facing the rear wall | 26.3 ms (38 fps) | 8.6 ms (116 fps) |
| secret1 start | 49.7 ms | 26.6 ms |
| secret1 at path nodes 0, 16, 33, 49 | 209, 168, 155, 46 ms | 44, 38, 40, 25 ms |

Alice's skool1 capture was byte-identical before and after, and the gate passed.

**Consequences**:

- macroquad no longer updates from crates.io. Moving to another version means copying the new
  release into `vendor/macroquad` and applying the change again; the `Cargo.toml` header says what
  it is.
- The copy is ArenaVM's to maintain. Any further change to it should be recorded in the same two
  places (the header and `THIRD_PARTY_NOTICES.txt`).
- The pin `macroquad = "=0.4.14"` in `[dependencies]` stays; the patch must keep that version.

Feature page: [performance and draw batching](../features/performance.md).

## DEV-14 — Version 0.9.0 used before Phase 8

**Planned** (`IMPLEMENTATION_PLAN.md`): each phase ends with a versioned app; 0.8.x for Phase 7
(Game), 0.9.0 for Phase 8 (Modding), 1.0.0 for Phase 9.

**Built** (`74c2911`): `Cargo.toml` goes from 0.8.9 to 0.9.0 with Phase 7 still in progress and
Phase 8 not started. The commit names the reason: mission 1 plays through in the real loop. The
local app is `dist/ArenaVM-ef2-0.9.0.app`.

**Consequences**: version numbers no longer map one-to-one to phases. Phase 8's app will need
another number (not decided); the [plan pages](../implementation-plan/index.md) and
[packaging](../build/packaging.md#version-numbers) note the change. The reason is recorded only
in the commit subject, so this entry is **derived** from it.

## Assumed values (not deviations, but not measured)

Values the game keeps in its code, which is never run, so ArenaVM chooses them. Each is marked
"assumed" where it is defined. Since `eaeb098` the game DLL is read statically; values found
there move to [values taken from the game DLL](#values-taken-from-the-game-dll).

| Value | Assumed | Where | Since |
|---|---|---|---|
| Transporter fade (`displayeffect TransportIn`/`TransportOut`) | 1.5 s; the training scripts wait about this long around the effect | `TRANSPORT_TIME`, `src/arena/script/world.rs` | `1473278` (before: 0.3 s in, nothing out) |
| Letterbox bar height | 0.14 of the screen height, each bar | `letterbox` in `Binding::command`, `src/arena/script/world.rs` | 0.6.0; stated in `ARENAVM.md` since `4650e3f` |
| Face easing and blinks | Weights ease at 14 a second (`MORPH_RATE`); a blink of 0.18 s every 2 to 7 s | `src/arena/actors/mod.rs` | 0.7.0 |
| Opacity at which an entity is gone | Below 0.05: not drawn and not solid | `World::render_id`, `World::colliders` | before 0.8.6 |
| Transporter beam strength | `sin(π·t)` over the 1.5 s effect: strongest half way | `World::beams`, `src/arena/script/world.rs` | `e24fcb9` |
| Effect sprite size | The shader's first image's size times the effect's `scale`, in world units | `Scene::draw_effects`, `src/render.rs` | `b03b4dd` |
| `scalerate` | Grows (or shrinks) the sprite by that fraction of its first size each second | `Particle::draw`, `src/arena/script/fx.rs` | `b03b4dd` |
| `dofade t` | Fades the sprite out from t seconds into its life to the end of it (`fade`: from the start) | `Particle::draw`, `src/arena/script/fx.rs` | `b03b4dd` |
| Impact mark life | 10 s, fading over the last 2; a random roll; twice `impactmarkradius` across | `fx::mark`, `src/arena/script/fx.rs` | `b03b4dd` |
| A character's beam shot | Shown for 0.1 s | `fx::weapon_fire`, `src/arena/script/fx.rs` | `b03b4dd` |
| How many effects at once | 3,000 sprites (`MAX_PARTICLES`); past that the oldest go | `src/arena/script/fx.rs` | `b03b4dd` |
| Whose secrets `g_secretCount` counts | Every golden starship taken in any game, each once, kept in `settings.cfg` (`arenavm_secretstaken`); never lowered. The original's rule, per game or for ever, is in its executable | `Settings::add_secrets`, `src/arena/ui.rs` | `1bedc2a` |
| A script loop's loudness | One level for every loop (0.6 of full, the inherited `Audio::loops` level for its upper ids); `loopsound`'s volume and range arguments aren't used | `Audio::loops`, `src/audio.rs`; the loop cues in `run`, `src/arena/viewer.rs` | `360c147` |
| Where a watching camera aims | Half the profile's body height above the player's or a character's origin; a thing's origin | `World::view`, `src/arena/script/world.rs` | `bde9ede` |
| When the player's body runs | Above 20 units a second of the player's speed: `run`, else `idle` | The `moving` test in `run`, `src/arena/viewer.rs` | `bde9ede` |
| How far the tricorder scans | 640 units, and no further than the first wall | `SCAN_RANGE`, `scan_target`, `src/arena/script/arsenal.rs` | `425d449` |
| The scan's box round a thing with no shape | 32 units round a placed model's origin; 16 round a puzzle with no model or `setsize` | `scan_target`, `src/arena/script/arsenal.rs` | `425d449` |
| A shot reaching a shootable volume set into a wall | Hit when the shot meets the wall within 48 units of it (`ent-training3`'s cracks sit 33 units behind their rock); 2 units for anything else | `trace`, `src/arena/script/arsenal.rs` | `425d449` |
| Falls at other skill levels | Not scaled by `SkillLevel-PlayerDamage`, as armour doesn't soften them; the database names player damage only | `World::hurt_at`, `src/arena/script/acting.rs` | `33c204b` |
| The key that skips a scene | Esc, or a controller's Start, when no menu is open; the data names no key | The Esc branch in `run`, `src/arena/viewer.rs` | `e212c35` |
| How `SnipeEnemy` reads its arguments | The first is the aim time in seconds (2 if absent), then one shot; it fails when the enemy leaves sight | `Context` in `src/arena/script/brain.rs` | `9a95dae` |
| Every default key | The discs carry no default bindings (`global/defaultcontrols.cfg`, which Restore Defaults runs, isn't on them), so every key is ArenaVM's, in the usual PC shooter layout: WASD, Q/E lean, Mouse 3 or Z aim, F use (E was its alternate before), H holster, N night vision, P pause, Y/U chat, 7/8 taunts, F10/F11 votes, J drop rune; keys the game loop keeps are avoided. A saved `bindings.cfg` keeps its keys over a new default | `DEFAULTS`, `read_over_defaults`, `src/arena/bindings.rs`; [default controls](../features/default-controls.md) | `e85bff1` (before: ArenaVM's own keys for the commands then bound) |
| The controller layout | Console shooters' (Halo, Call of Duty): RT/LT fire, A jump, B crouch, X use, Y reload, LB/RB weapons, left stick click walk, right stick click aim, d-pad up night vision, down holster, left/right first and second weapon, Back objectives; Start fixed to the game menu | `DEFAULTS`, `src/arena/bindings.rs` | `6703a32` |
| How a menu model's `rendermodelrotateoffset` is read | Added to `rendermodeloffset` after the model turns about its own origin, not a turning point: only this way does the controls screen's player preview (offset z -85, rotate offset z 35) sit centred | `View::rotate_offset`, `Shown::draw`, `src/arena/ui_model.rs` | `67f11ee` (before: the turning point) |
| When a character is in the player's way | Within 96 units of the player and within 60 degrees either side of where the player faces (`IN_THE_WAY`); `MoveFromConeOfFire` steps it 96 units | `Context::in_the_way`, `movefromconeoffire`, `src/arena/script/brain.rs` | `bf08712` |
| How far and how fast the player leans | The eye 24 units aside (as far as walls allow) and the view rolled 12 degrees, reached over 0.2 s; the data names `+leanleft` and `+leanright` and gives no figures | `LEAN_DISTANCE`, `LEAN_ANGLE`, `LEAN_TIME`, `src/arena/viewer.rs`; [lean, holster and pause](../features/lean-holster-pause.md) | `cda5733` |
| How a zoom's stages are stepped | Each `setzoomstage` event moves to the next of its fields of view, then back to none; a stage kept within `setstartzoom`/`setendzoom` | `Arsenal::step_zoom`, `zoom_fov`, `src/arena/script/arsenal.rs`; [aim and zoom](../features/aim-zoom.md) | `cda5733` |
| How long a zoom takes without `setzoomtime` | 0.2 s from the normal view to a 10-degree one | The zoom's rate in `run`, `src/arena/viewer.rs` | `cda5733` |
| How close the player must come to touch a scripted model | Against its `setsize` box, or within 16 units round its origin when it has none (the player's body 15 units round the feet, as for triggers) | The `ontouch` loop in `World::tick`, `src/arena/script/world.rs` | `ca64ba5` |
| How a line's expressions combine | A whole expression (any shape that isn't a lid or a brow) replaces the line's previous whole one; a lid- or brow-only expression goes on top. The data names expressions and `MORPH_Base`/`exp_Base`, not how they combine | `Actor::lip_shapes`, `clear_lip_shapes`, `Actor::face`, `src/arena/actors/mod.rs`; [lip-sync](../features/lip-sync.md) | `c07ec7f` (before: every expression stayed until its shapes were unset) |
| The unit of a hold's spread | 0.0002 radians of aim error for each unit of `spreadx`/`spready`, each way, capped at 0.2: the scale ArenaVM reads the player's `bulletspread` at. The data gives the numbers with no unit | `SPREAD_SCALE`, `brain::fire`, `src/arena/script/brain.rs`; [enemy combat](../features/enemy-combat.md) | `5940b9d` (before: no spread; every shot hit on a fixed 50% roll) |
| What a character's bullet must meet to hit | A box 32 units wide and 92 tall standing on the target's origin: the player's standing height, and the width shots at characters use | `TARGET_BOX`, `brain::fire`, `src/arena/script/brain.rs` | `5940b9d` (before: the 50% roll, with a clear line) |
| When a level left by a level change comes back as it was left | Kept when the scripts change level away from it (not during a scene); restored on return, with the player at the arrival spot, its thread run and the inventory carried now, unless a `game.` variable its setup (first script step) read and didn't itself write has changed since. A variable the setup read raised and then cleared (`game.globalTurboliftRide`) is a flag and isn't compared. Any other change of map drops every kept level. The scripts expect levels kept (the decks handle a return only in their arrival thread and call `dontSaveOrientation` before leaving); the rule for a stale one is ArenaVM's, marked assumed in `ARENAVM.md` | `return_to`, `kept` in `run`, `src/arena/viewer.rs`; `World::note_var`, `end_setup`, `setup_holds`, `src/arena/script/world.rs`; [levels kept across level changes](../features/kept-levels.md) | `c0ccc52` (before: every level loaded fresh) |
| The longest frame time | 0.1 s, and none below 0 (a wall-clock step back is taken as no time) | `real_dt` in `run`, `src/arena/viewer.rs`; [crash reports](../features/crash-reports.md) | `22fdee4` (the 0 floor; 0.1 is older) |
| How often a character fires with no fire clip | One shot at once, no more than one a second, then the post-fire clip | `Context::volley`, `shoot_now`, `src/arena/script/brain.rs` | `5940b9d` (the one-a-second figure is older) |
| Which door leaves stay apart | A `func_door` with `spawnflags` bit 4 opens alone; others open with every `func_door` of their name. Bit 4 is read after Quake's "don't link" | `World::fire`, `src/arena/script/world.rs`; [doors](../features/doors.md) | `7eb72a5` (before: only the leaf fired opened) |
| How a pushed character moves | It gives way when within 34 units of the player's feet along each axis (since `e19ae80`; before, 34 by distance, which left a character half aside still in the player's box) (half widths 15 and 14, and a little more) and 64 up or down, in the direction the player walks (cosine 0.3 or more); since `83c54d7` it moves at the profile's running speed times the push, to its own side of the player's line, else the diagonal ahead, else straight on, else the other side (before: at walking speed, straight on first) | `push_aside`, `src/arena/script/acting.rs`; [pushing characters aside](../features/pushing-characters.md) | `7eb72a5`, `83c54d7` |
| What a level's gravity changes | The player's fall only; characters, shots and falling things keep the usual fall, and physics variables other than `gravity` are ignored (an ArenaVM limit, not a measured value) | `physicsvar` in `Binding::command`, `src/arena/script/world.rs`; `Player::gravity`, `src/movement.rs`; [level gravity](../features/gravity.md) | `ee84af6` |
| How fast a character left in the air falls | 600 units a second, straight down to the floor below, for a character with its AI on, alive, shown, not bound, walking or moved by a script, and with a floor within 4096 units below; the original's flying creatures' landing is in its code | `FALL_SPEED`, `think`, `src/arena/script/acting.rs`; [characters left in the air](../features/falling-characters.md) | `38f7dc8` (before: a flying lurker stayed where its flight ended, in the air) |
| How fast a push trigger pushes without a `speed`, and whom | 1000 units a second; its spawnflags (4, 16, 20 in the maps) aren't read, so it pushes the player and characters alike | `World::push_at`, `src/arena/script/world.rs`; [push triggers and breakable brushes](../features/push-triggers.md) | `5e4bff7` (before: push triggers did nothing) |
| How near a character's own walk comes to the player | 40 units (the two half widths, 15 and 12, and some room); a walk to the player's spot arrives there | `PERSONAL_SPACE`, `crowds`, `src/arena/script/acting.rs`; [AI movement](../features/ai-movement.md) | `83c54d7` (before: walks ignored the player and could end inside the player's body) |
| What a patroller does at the end of its node chain (or a missing next node, as `t1919`'s `t1920`) | Stands there; nothing in the data says what the original does | `Context::extend_patrol`, `src/arena/script/brain.rs`; [AI movement](../features/ai-movement.md) | `9c18211` |
| How far over a moving platform a rider may stand | Up to 8 units over its top (`RIDE_GAP`), for the player and characters: scripts place characters 2 units over a floor (`m1l1a`'s lift scene) | `World::carried`, `src/arena/script/world.rs`; [characters on lifts](../features/characters-on-lifts.md) | `aa96a4e` (before: exactly 2 units, which rounding missed) |
| Where characters look at a target | Its middle 40 units over its feet, else its top at 76, from 56 over their own; the field of view measured from the body's facing, where the DLL uses the eye's tag | `TARGET_MIDDLE`, `TARGET_TOP`, `HEIGHT`, `Context::line_clear`, `in_view`, `src/arena/script/brain.rs`; [sight](../features/sight.md) | `2fc2c6c` (before: 56 over each origin) |
| A volley with no enemy | `torsoAimAndFireWeapon` fails at once when the character has no enemy at all; one out of sight is still aimed at | `Context::run_behaviors`, `src/arena/script/brain.rs`; [enemy combat](../features/enemy-combat.md) | `7a16948` |
| The stand-in's model before a script sets one | The player's model, else `models/char/munro.tik` | `PLAYER_STAND_IN_MODEL`, `make_player_stand_in`, `src/arena/script/acting.rs`; [the player's stand-in](../features/player-stand-in.md) | `2fc2c6c` |
| Where `addrequireddamagemod`'s check sits | Before the entity's `ondamage` thread, so other means of harm run nothing at all; the DLL's documentation names the event, not where its check is | `World::hurt_at`, `src/arena/script/acting.rs` | `2fc2c6c` (before: the command was ignored) |
| How a script statement the compiler can't read is handled | Left out, from its start to its `;`, and the rest of the function compiled; a block left open still fails the function. `m7l1b`'s sewer-sighting threads each have a stray `)`, and the level plays in the original, so its compiler gets past such a slip somehow | `Parser::recovering_statement`, `src/arena/script/lang.rs` | `2fc2c6c` (before: the whole function failed and did nothing) |
| Whether spoken lines are captioned over a screen a level script opened | Not captioned while it is up (the game's menus have no subtitle option, and such screens show their own words); a line that outlasts the screen shows again | `run`, `src/arena/viewer.rs`; [moving menu widgets and captions](../features/menu-widget-motion.md) | `5fd1a84` (before: `m0-intro`'s narration subtitles were drawn over the scrolling prologue) |

## Values taken from the game DLL

Since `eaeb098` the game logic DLL (`gamex86.dll`, recovered from the installer without running
it) is read statically: disassembled and decompiled, never run, no code copied
(`docs/games/ef2/DLL_GAP_ANALYSIS.md` and `DLL_TASKS.md` on the code branch). These values were
assumed or missing before and now come from it. *Read* means followed in the disassembly; *derived*
means inferred from the code's shape, names or documentation strings.

| Value | From the DLL | DLL evidence | Since (before) |
|---|---|---|---|
| The player's eye height | 85, `sv_defaultviewheight`'s default | String `0x10539a14`; applied `0x102866bd`, `0x1028ca27` (derived) | `2fc2c6c` (88, assumed) |
| How long `Work` lasts at a node | With `waitforanim`, until its clip has played once; with a `wait`, that long; otherwise for ever, until the state machine moves on. The node's exit thread runs when the work is done | Evaluate `0x1005affc`, at-node choice `0x1005b0c4`–`0x1005b160` (read); exit thread `0x102442fc`; the entry thread's place in `0x1005a83c` assumed | `aa96a4e` (4 s with no `wait`, assumed) |
| How far and how wide characters see | 1536 units, or `visiondistance`, capped by the far plane; 75 degrees either side; a line to the target's middle, else its top; rechecked every 0.2 to 0.3 s | Constructor `0x10119edc`, view test `0x101195ac`, `CanSeeEntity` `0x1011976c` (read) | `2fc2c6c` (1500 units, every direction, every time) |
| The cone of fire | Within 5 degrees of an aimer's yaw and nearer than 128 (or `setcheckconeoffiredistance`); the player's cone also nearer than 128 | Strategos `0x102d9410`, default `0x102d7f20`, `0x10557550` | `eaeb098` (always false) |
| `torsoAimAndFireWeapon`'s arguments and order | Four switches: fire without a clear shot, aim only, repeat, fail without a clear shot; pre-fire before aiming; aiming ends only with a clear shot | `SetArgs` `0x10054d14`, Evaluate `0x10054ee4`, aim check `0x10054408` (read; the shot test derived) | `7a16948` (arguments not read; aim before pre-fire) |
| Named actor flags | The game's flag names, set by `setactorflag` and five one-flag commands, read by `ACTOR_FLAG` and four conditions | Flag table `0x103b17e0` | `eaeb098` (commands and conditions ignored) |
| `OTHER_DIED` | Set on the others of the dead character's kind when it has `notifyothersatdeath`; cleared when the state changes | `0x100e7968` from the death handler `0x100d6f2e`; clearing `0x100e9004` | `eaeb098` (always false) |
| `fakeplayer`, `removefakeplayer` | A stand-in for the player for scenes | Events `0x104c3ae0`, `0x104c3b40` and their documentation (derived) | `2fc2c6c` (deferred) |
| `addrequireddamagemod` | Only the listed means of death harm the entity | Event `0x103e6420` and its documentation (derived) | `2fc2c6c` (ignored) |

Values the DLL settles but ArenaVM doesn't yet follow are queued in `DLL_TASKS.md` (for example
`IN_THE_WAY`'s rule, T-07, where ArenaVM still assumes 96 units and 60 degrees, and adaptive
armour, T-06). The 40 units a character's walk keeps from the player were not found in the DLL's
follow code and stay assumed.

## Open questions

| Question | What ArenaVM does | Where it is recorded |
|---|---|---|
| The burst rifle's bullet does 13 by its weapon definition and 15 by `global/gameplay.gdb`. Which does the original use? | Uses the weapon definition's 13; the database's weapon objects aren't read (`2c54ed7`). Since `5940b9d` the separate `Hold` objects are, for characters' fire only | `ARENAVM.md`; [gameplay database](../features/gameplay-database.md) |
| Does the original count secrets per game or for ever? | Counts for ever (assumed, above) | `ARENAVM.md`, `docs/games/ef2/ITEMS.md` |
| In `ef2_minigame2`, does the player move relative to the camera (`forceMoveType secret`)? | Relative to the player's own facing (`bde9ede`) | `docs/games/ef2/levels/OTHER_MAPS.md`; [fixed-camera levels](../features/fixed-camera-levels.md) |
| Does the original keep a level the player leaves and comes back to, and when does it set one up afresh? | Keeps it, and sets it up afresh when a `game.` variable its setup read has changed (assumed, above; `c0ccc52`) | `ARENAVM.md` (known gaps); [levels kept across level changes](../features/kept-levels.md) |
| Why does `m3l1b-forever`'s observation lounge arm its far door only about 30 s after its scare (`sequenceLoungeAlienSpoof`) starts? | Nothing; the drive waits for it (`006d78a`). Observed, not explained | `docs/games/ef2/levels/m3l1b-forever.md`, `KNOWN_ISSUES.md` |
| Why, in one of four runs that played `m1l1a` on into `m1l1c`, did the end-of-hallway lift not rise within the drive's 35 s wait (its call volume waits for Chell and Telsia)? | Nothing; the drive went on from below. Not reproduced in three runs since, traced with `ARENAVM_TRACE_ACTORS`; where the two stood that time wasn't traced (`b3e5bbc`) | `KNOWN_ISSUES.md`; [drive routes](../features/drive-routes.md) |
| How does a player reach `m4l1b`'s pod launch trigger, on the upper level of its control room? | Nothing yet: played from the opening lift to the control room, the lift there wasn't climbed onto and the 35 s timer ran out (`4abea66`) | `docs/games/ef2/levels/m4l1b-attrexian_station.md` |
| Do `m4l1a`'s decompression push triggers (x -1344 to -912, up to 3000 units a second toward the breach) push the player in the original? | Push them, as every push trigger does (assumed, above); the drive keeps east of them (`35fee47`) | `docs/games/ef2/levels/m4l1a-attrexian_station.md`; [push triggers and breakable brushes](../features/push-triggers.md) |
| Why is `m4l1a`'s `GetBackAttrexian` objective never listed? | Nothing; the level plays to its lift without it (`35fee47`). Not looked into | `docs/games/ef2/levels/m4l1a-attrexian_station.md` |
| What caused the "min > max" panic seen once in `m2l2` at 99.8 s? | Likely a negative frame time from a wall-clock correction; the frame time is clamped and turning takes no negative or NaN step, and a crash report is written for the next one (`22fdee4`). Not reproduced | `KNOWN_ISSUES.md`; [crash reports](../features/crash-reports.md) |
| How does adaptive armour (`armor "AdaptiveArmor"`, on `m1l3`'s boss) behave? | Not modelled: the boss falls to the i-mod in about 15 s and the arena's nodes and panels are never needed (`a8a73cd`). Its rules aren't in the data (no `gameplay.gdb` entry), and the boss's i-mod resistance is commented out of its definition; checked again in `f9a3fd6`. Since `eaeb098` they are known from the game DLL: damage per means of death from the player builds towards 300 (`g_armoradaptionlimit`), then that means does nothing; the phaser and rifle means adapt; the adaptation lasts between levels (`0x1012457c`, `0x10124eb8`; DLL task T-06). Not built yet; which means never adapt is still open | `docs/games/ef2/levels/m1l3-borg_boss.md`, `KNOWN_ISSUES.md`; [drive routes](../features/drive-routes.md) |

### Resolved questions

| Question | Answer | Resolved in |
|---|---|---|
| Why did the `m1l1a` and `m1l1b` drives, which reached their exits when made (`df6b579`, `8a7088c`), stop part way at `9da9435` and `a74249e` (`m1l1a` at the lift, `m1l1b` at `forcefield_modulate_3`)? Recorded as a regression in `35fee47` | It was the runs, not the engine: they had `ARENAVM_AIM=1` set, which turns the view to the nearest enemy and fires only with one in its sights, so the shots these routes aimed with `face` never landed; 0.9.2 stops at the same places with it. Without it both reach their exits on 0.9.5. `m1l1a` also stood 30 s where a waypoint grazed a wall's corner, which made a bisect blame an unrelated commit; the route now passes at x 940. Mission 1 plays through | `36bdad3`; `KNOWN_ISSUES.md`, `docs/games/ef2/levels/m1l1a-borg_sphere.md`; [drive routes](../features/drive-routes.md) |
| What do the arguments of `torsoAimAndFireWeapon` mean (the state machines give it numbers)? | Four on/off switches, read from the game DLL: fire without a clear shot, aim only, repeat, fail without a clear shot; and pre-fire comes before aiming, which ends only with a clear shot. Open from `5940b9d` | `7a16948`; [enemy combat](../features/enemy-combat.md) |
| Why do four functions in `m7l1b-attrexian_colony.scr` fail to compile? | Each sewer-sighting thread has a stray `)` in one statement. The compiler now leaves out a statement it can't read and keeps the function (how the original copes is assumed, above) | `2fc2c6c`; `KNOWN_ISSUES.md` |
| In `m1l1a`, how does a player reach power coupling 1, which drops `forcefield_green3`? Read from the map's brushes it sits in a shaft that solid brushes close on every side | By crawling in. No standing place outside the shaft has a shot at it (`--arena-sight-check`); shooting the plasma conduit by Chell's cell leaves a crouch-high hole into a tunnel, which leads through a tube room and along a crawlway into the bottom of the shaft, and the coupling is shot from there. ArenaVM had blocked the hole with spark emitters as solid boxes, though their definitions spawn them `ghost`; a `ghost` or `notsolid` definition now makes a model unsolid. The `m1l1a` drive reaches the exit. From `ce059f9` to `df6b579` this was open, and the drive stopped there | `df6b579`; `docs/games/ef2/levels/m1l1a-borg_sphere.md`, `KNOWN_ISSUES.md` |
| In `m1l1c`, how does a player get round `forcefield_green9` and `_10` to the main lift? Power coupling 3 and distribution node 2, which drop green9, are in sight only from south of it | Green9 is the way on, not a gate behind the player: the top of the end-of-hallway lift leads west and south into the room where coupling 3 and node 2 sit, both south of green9. With green9 down the corridor runs north to an upper deck; node 3 and coupling 4 are shot from there, green10 drops, and the way east leads to the main lift. No engine fault blocked the route. Open from `2c72701` | `b55f4df`; `docs/games/ef2/levels/m1l1c-borg_sphere.md` |
| In `m3l1a-forever`, how does a player reach the cargo bay's door panel (`CargoBayDoor1Button`), in a pocket walled in by crates? | Over the diagonal crate stack, climbed from the west at (740, 1150) and walked along its top (about z 130); from the south a crate wall about 250 high stands. The rest of the level then needed engine changes: the level's `physicsvar` gravity for the jump over the turbolift shaft (`ee84af6`), and airlock doors that wait for the script and an airlock clip that starts not solid (`4fb4bb2`). The drive reaches the exit. Open from `0af9468` | `23839b1`; `docs/games/ef2/levels/m3l1a-forever.md` |
| In `m3l2-forever`, how does a player get from the bridge to the transporter room (-1296, 691) before the rescue phase? | By a low tunnel (about 70 units high, crouch) on the north side of the broken hall at x -1384, into crew quarters, and down a second tunnel at x -1768 into the hall between the force fields, beside their button (-1695, 1937), which drops them; the hall goes on west and round the west corridor to the transporter room. The earlier attempts didn't crouch; no engine fault. The fallen wall and the hidden room's door are the rescue phase's way back, not the way out. The transporter scene then needed a cinematic object's `.cin` read again after a load (`9060cfa`). Teammates don't follow through the tunnels. Open from `8f0a71b` | `ece5ff1`; `docs/games/ef2/levels/m3l2-forever.md`; [drive routes](../features/drive-routes.md) |
| Why do two of `m4l1a-attrexian_station`'s shuttle-bay lurkers, spawned in cubbies behind grates at (-3200, 11456) and (-3968, 8576), stay in their wait state and never come out? | Three things in the cubbies didn't work: their floors are push triggers that throw the lurker at its grate, the grate is a `func_explodeobject` broken by a thin trigger the lurker crosses, and a player clip across the opening stopped characters as well as the player. With push triggers, breakable brushes and characters passing player clips (and setting off triggers with their whole body) the cubby lurker comes out into the bay. Open from `38f7dc8` | `5e4bff7`; [push triggers and breakable brushes](../features/push-triggers.md), [character clips and bodies](../features/character-clips.md) |
| Should a lift's call volume wait for the entity its `requiredentity` names? | Yes: it goes off only when the player and everyone named stand in it, and while the player stands in it the named characters walk to its helper nodes (`GotoLiftPosition`). A script's `requiredentity` adds a name (inferred, below). Open from `2c72701` | `be65fb2`; [characters on lifts](../features/characters-on-lifts.md) |

### Changed tool behaviour

Changes to how ArenaVM's own tools read their input, recorded because older notes and routes
assume the earlier behaviour.

| Behaviour | Before | Now | Since |
|---|---|---|---|
| Where an `ARENAVM_DRIVE=@file` path is read from | After start-up had moved the working folder (an app's binary to its per-game folder, `platform::init_working_dir`), so a relative path silently ran no drive; the workflows said to give the path absolutely | `run` (`src/main.rs`) makes the path absolute from the folder the command was given in before the working folder moves; a file that can't be read prints `drive: can't read <path>: <error>` | `af83148` |
| A `;` inside a drive file's comment | Steps were split at `;` before `#` cut comments, so a `;` in a comment ended it and the rest was read as a step; the workflows said to write comments without `;` | `#` cuts each line first, then `;` splits what is left (`Drive::from_env`) | `af83148` |
| What a loaded save starts | The saved threads only; threads waiting to start were dropped, so an `auto` save made on arriving lost the arrival thread | The saved threads and those the save was waiting to start (`Save::start_threads`); a save also holds the kept levels and flags. Older saves load with none | `c0ccc52` |
| Door and brush state in saves made before `4fb4bb2` | Toggle doors closed after their `wait` and brushes marked `notsolid` started solid, and saves recorded that state (`m3l1a`'s airlock clip solid) | Levels started afresh follow the map keys; an older save keeps the state it recorded, so a run from one (the `m3l1a` drive, `23839b1`) needs the clip and door state set as the keys now give them | `4fb4bb2` |
| The drive's `fire` under `ARENAVM_AIM` | Held the trigger for the step's time whatever was in view, so the level's plasma ran out in the first fights | Pulls the trigger only while `World::aim_point` finds something in sight (`run`, `src/arena/viewer.rs`), as a player saving ammunition would; without `ARENAVM_AIM` unchanged | `af83148` |
| Which drives run with `ARENAVM_AIM` | The `m1l1a` and `m1l1b` headers didn't say, and runs with the hook set stopped part way | Their headers say to run them without it: the hook turns the view to the nearest enemy, so the shots and tricorder uses they `aim` never reach their targets | `36bdad3` |
| `--arena-script-check` and a level's load on a statement the compiler can't read | The function failed, listed among the failures | The statement is left out and printed (`Script <name>: in <function>: left out a statement …`); the check prints a count of statements left out, with the first twelve | `2fc2c6c` |
| A drive whose player dies | Waited on its step behind the mission-failure screen, so the output stopped as if the run had hung | Prints `drive <time> <map> the player died during [<n>] <step>` and ends, so the run ends | `2bf6b77` |
| `ARENAVM_TRACE_SOUND`'s `loop` lines | A `loop` line the first time a script loop of that sound started in the run | A `loop` line each time any loop (a script's or a clip's) starts, and `loop end` when it ends | `6eead51` |
| `ARENAVM_TRACE_FEET` | `feet <time> x y z vz <ground\|air>` only | The same, ending ` frozen` or ` immobile` while the player is held; with a drive, `drive: held up at …` when a `go` starts trying to get unstuck | `5e4bff7` |

## Inferred behaviours (not deviations, but not confirmed)

| Behaviour | Where |
|---|---|
| `spawnflags` 64 on doors means "opens on approach" | `DOOR_AUTO_OPEN`, `src/arena/movers.rs` |
| `spawnflags` 32 on doors means "stays open until a script closes it": every door a level script both opens and closes carries it (`m3l1a`'s airlock and cargo bay doors, `m3l1b`'s turbolift, `m6l0`'s transporter room) | `DOOR_TOGGLE`, `door_wait`, `src/arena/movers.rs` (`4fb4bb2`) |
| A brush entity's `notsolid` and `hide` map keys start it as the script commands of those names would (48 hidden and 6 not-solid brushes across the maps) | `World::new`, `src/arena/script/world.rs` (`4fb4bb2`) |
| Firing one `func_door` opens every `func_door` sharing its name (the leaves of one door): `m3l2`'s turbolift script fires one name for two leaves | `World::fire`, `src/arena/script/world.rs` (`7eb72a5`) |
| A `pushable` character that isn't an enemy gives way when the player walks into it: `m3l2` leaves a teammate with its AI off in the only doorway and makes it pushable for that moment. Not verified in a real run | `push_aside`, `src/arena/script/acting.rs` (`7eb72a5`) |
| A character's kind, for `OTHER_DIED`, is its definition's `name`, not its `actortype`: the Attrexians that set `notifyothersatdeath` are all `actortype "Friend"` but share one `name` (read from the data, not the DLL) | `World::tell_others_of_death`, `src/arena/script/world.rs`; `Actor::type_name` (`eaeb098`) |
| `setactorflag cannotuse 1` means the player's Use passes the character by | The Use selection in `World::tick`, `src/arena/script/world.rs` (`eaeb098`) |
| `model` given to a character changes its body where it stands, keeping its name and whether its AI is on (the scripts give the stand-in its model this way) | `acting::change_body`, `src/arena/script/acting.rs` (`2fc2c6c`) |
| `useentity` on a thing whose model definition has `classname StationaryVehicle` puts the player in it: the eye at its origin, no walking, the view held within `restrictrotation` (from its map `angle`) and `restrictpitch`, its `setweapon` weapon held; `lock` keeps the player in, and Use gets out once unlocked | `Vehicle::from_tiki`, `clamp_view`, `src/arena/script/vehicle.rs`; `useentity` in `player_command`, `src/arena/script/arsenal.rs` (`7f46d71`) |
| A vehicle's model turns with the player's view while in it, yaw and pitch, the whole model (a turret with a separate base would turn its base too); `disableinventory` in its definition stops the player's next, previous and slot weapon keys, not script or drive selections. Unit-tested only, not seen in a run | `Vehicle::turned`, `src/arena/script/vehicle.rs`; `run`, `src/arena/viewer.rs`; `World::player_switch_weapon`, `src/arena/script/world.rs` (`1380a29`) |
| `rotateXup`/`down`, `rotateYup`/`down` and `rotateZup`/`down` add to the entity's own pitch, yaw and roll, as its `angles` key would, so pitch and roll turn it about its own axes: `ent-deck7b`'s shuttle faces south and `rotateXdown(18)` on its ramp must lower the ramp's far end | `turned_by`, the `rotate…` arm of `Binding::method`, `src/arena/script/world.rs` (`3e10cb3`; before: about the world's x and y axes, which rolled the ramp sideways) |
| `getAngles` answers pitch, yaw and roll from 0 to 360: `m4l1a`'s fallen-brace loop turns until its roll is below 350, which a negative answer ends at once | `script_angles`, `src/arena/script/world.rs` (`38f7dc8`; before: -180 to 180) |
| A brush model a script turned (`rotateZdown` on `m4l1a`'s fallen braces) blocks as it is turned; a brush starts unturned, so its whole turn is the script's. Spinning props keep their shape unturned (too slow to turn every frame) | `Ent::placed`, `src/arena/script/world.rs` (`38f7dc8`; before: only bound entities collided turned) |
| `dispenser_instant` means one press runs to full | `Dispenser`, `src/arena/script/arsenal.rs` |
| Puzzles solve by holding their item to them for `puzzleobject_timetouse` (Use within 128 units, or the tricorder's scan), the minigames included; a puzzle can't be used until told its item | `World::tick_puzzle`, `World::puzzle_open`, `src/arena/script/world.rs` (`425d449`) |
| The tricorder's scan takes a puzzle in its sights before a described thing in front of it, and shows an archetype's `Description1` to `3` | `scan_target`, `src/arena/script/arsenal.rs`; `World::scan_lines` (`425d449`) |
| A puzzle whose timer screen is `emptyhud` shows no progress bar | `World::puzzle_shows_timer` (`425d449`) |
| A spawner's `spawneffectname` plays on what it spawns as a script's `displayeffect` would | `acting::spawn_from` (`425d449`) |
| A spawner's `modelname`, and a model a script spawns, are paths from inside `models/` (the scripts write them so) | `acting::spawn_from`, `Placement::spawned`, `src/decorations.rs` (`09d4e3d`) |
| A surface named again in the same `setup` block gives further skins, not a new default: the first shader is the default; a later block still overrides | `models::parse`, `src/arena/models.rs` (`09d4e3d`) |
| Shots, beams, the scan and characters' sight and shots pass clip brushes with no solid contents, as the Quake 3 family's shot mask does; EF2's own masks are in its code | `collision::World::shot_sweep`, `src/collision.rs` (`3b6cc31`) |
| A skip thread runs only while a scene holds the player (a cinematic or a frozen player), once | `World::skip_scene`, `src/arena/script/world.rs` (`e212c35`) |
| Settings scripts ask for other than `skill` answer 0 or empty text | `getcvarfloat`, `getcvarint`, `getcvar` in `Binding::command` (`33c204b`) |
| When group members carry different `groupdeaththread`s, the last one told runs | `World::died`, `src/arena/script/world.rs` |
| A start with no `targetname` is the default arrival when a spawn spot is missing or unknown | `World::arrive`, `src/arena/script/world.rs` |
| A `trigger_*` with `triggerondeath` fires only when destroyed, never on touch | `Ent::triggers_on_death`, `src/arena/script/world.rs` |
| A scene camera's fov is horizontal across a 4:3 screen; a wider window keeps the 4:3 height (Hor+) | The fov conversion in `run`, `src/arena/viewer.rs` (`4650e3f`) |
| The choice screen doesn't pause the level; the conversation goes on around it | `Ui::push_choice` marks it script-opened, `src/arena/ui.rs` |
| Running any option's thread makes the choice; the first `dialog/*.blg` that defines a name is the one meant | `World::run_thread`, `find_branch`, `src/arena/script/world.rs` |
| `blindlyfollowpath`'s second argument (a flag) can be ignored; the character walks the path's node origins at its clip's pace | `acting::command`, `src/arena/script/acting.rs` (`578ec73`) |
| A character's carried weapon fades with it | `World::fades`, `src/arena/script/world.rs` |
| A transporter effect's kind names its beam shader: `Federation` (and `…NoAnim`, `…Attach`) → `transport`, any other kind → `transport-<kind>`, falling back to `transport` when no such shader exists. The game code holds the real table | `beam_shader`, `src/arena/script/world.rs`; `Scene::prepare_beam`, `src/render.rs` (`e24fcb9`) |
| A level's loading screen is `loading-<the map name cut ever shorter>`, else `loading`. The game code holds the real choice; known misses: the training levels get `loading-ent`, `m6-exterior` gets `loading-m6` rather than `loading-M6ext` | `Ui::loading_screen`, `src/arena/ui.rs` (`0404192`) |
| A `script_skyorigin` is the sky camera until a script chooses one with `rendereffects +skyorigin` | `World::sky_view`, `src/arena/script/world.rs` (`481551e`) |
| A clip's `entry` event goes off once as the clip is entered; `first` and `start` each time a looping clip comes round; `exit` when the clip is left, however | `When`, `rig::sections`, `Track::advance`, `Actor::pending` (`17f8def`, `41bf7d0`) |
| A sound alias with no entry of its own means a random one of the aliases that add a number to its name | `fx::alias`, `src/arena/script/fx.rs` (`17f8def`) |
| A clip event's `loopsound` is played once (a script's `loopsound` loops since `360c147`; a clip's still doesn't) | `fx::sound_event`, `src/arena/script/fx.rs` (`17f8def`) |
| A projectile's explosion plays what its explosion definition's `idle` clip (or first clip) does at its start | `fx::burst`, `src/arena/script/fx.rs` (`17f8def`, `b03b4dd`) |
| A temporary model that is a model definition (`.tik`) is drawn as a sprite in its first surface's shader | `model_shader`, `src/arena/script/fx.rs` (`b03b4dd`) |
| A character's shot is shown by the effects at the start of its weapon's `fire` clip | `fx::weapon_fire`, `src/arena/script/fx.rs` (`b03b4dd`) |
| Out of ammunition, a held (`loopfire`) mode with a no-ammunition clip fires it in `MODE3`; other weapons reload | `pull_trigger`, `tick_view`, `src/arena/script/arsenal.rs` (`41bf7d0`) |
| A character's archetype in `global/gameplay.gdb` gives its health and vision distance over its definition's figures (the aidata definitions' `processgameplaydata` suggests so) | `give_body`, `src/arena/script/acting.rs` (`2c54ed7`) |
| The level-exit and objectives screens' `secretsfound` and `secretstotal` mean `trigger_secret` areas, not golden starships | `Stats`, `src/arena/ui.rs`; `World::secret_areas` (`1bedc2a`) |
| A golden starship is one secret, identified by its level and place | `tick_pickups`, `src/arena/script/arsenal.rs` (`1bedc2a`) |
| A camera cued with no `.cin`, `cinematic` flag, frozen player or letterbox leaves the player in control: drawn in their model, fighting, with the HUD | `World::played_through_camera`, `src/arena/script/world.rs`; `run`, `src/arena/viewer.rs` (`bde9ede`) |
| `getTargetName` answers `$name` and `getRawTargetname` the bare name, as the scripts compare them | `Binding::command`, `src/arena/script/world.rs` (`bde9ede`) |
| A trigger's last activating entity is the player whenever the trigger fires from touch or Use, except a character that sets off a touch trigger with spawnflag 8 while the player isn't inside (`8f87d91`) | `Ent::activator`, `World::tick` (`bde9ede`) |
| A touch trigger's (`trigger_once`, `trigger_multiple`) spawnflag 1 keeps the player from setting it off, and 8 lets characters set it off: the maps put 1 on every coupling's and conduit's damage trigger, 8 on consoles teammates walk to and small doors creatures open. Bits 4, 16 and 32 aren't read | `World::tick`, `src/arena/script/world.rs` (`8f87d91`) |
| A trigger with no health that the map marks `destructible` or `triggerondamage`, or that a script tells `triggerondamage 1`, goes at the first hit | `acting::place_cast`; `triggerondamage` in `Binding::command`, `src/arena/script/world.rs` (`8a7088c`) |
| A model whose definition's server init says `ghost` or `notsolid` (effect emitters) is not solid, whatever the map says | `acting::ghost_model`, `place_cast`, `src/arena/script/acting.rs` (`df6b579`) |
| A view mode covers the view with the longest `hud/<start of the mode's name>` shader (`hud/nightvision` for night vision); modes with none (`torpedostrike`, `forcevisible`) aren't tinted. The game code holds the real choice. Since `7d1539a` drawn as a quad over the whole view, with or without hands | The tint in `run`, `src/arena/viewer.rs` (`ca3e78e`, `7d1539a`) |
| Night vision needs no script to make it available, and works with or without the tricorder: training 3 asks for the key before any script gives the mode, and nothing in the data gates it | `World::toggle_night_vision`, `src/arena/script/world.rs` (`7d1539a`) |
| `useFullBright` draws the world unlit at full brightness, as the F2 toggle does; `sendWhenNotInMode` shows what is marked for the mode outside it too | `World::full_bright`, `World::render_id`, `src/arena/script/world.rs` (`7d1539a`) |
| Night vision and a tricorder mode don't show together: turning one on drops the other (ArenaVM's choice) | `toggle_night_vision`; `change_view_mode`, `src/arena/script/arsenal.rs` (`7d1539a`) |
| A script's `requiredentity` adds a name to the call volume's list rather than replacing it (`m5l2a`'s script comment says all its actors must be in the volume; `m1l1c`, `m1l2b`, `m1l2c`, `m3l1a` call it more than once) | `Ent::require`, `src/arena/script/world.rs` (`be65fb2`) |
| A call volume that names no one calls every character to the lift (`PLAYER_IN_CALL_VOLUME`); a character takes the free lift helper node with the lowest `priority` | `World::call_volume_for`; `Nav::lift_node`, `src/arena/actors/nav.rs` (`be65fb2`) |
| A `moveto` given while a move is under way is measured from where that move ends | `moveto` in `Binding::method`, `src/arena/script/world.rs` (`3947729`) |
| An entity variable a script hasn't set (`getfloatvar`, `getstringvar`, `getvectorvar`) reads the map's key of the same name: the turbolift scripts read the map's `uservar1` to `4` this way | `getfloatvar` in `Binding::method`, `src/arena/script/world.rs` (`75ee751`) |
| A trigger's volume goes with its entity when a script moves it or it is bound to something that moves (a lift cab's panel) | `World::tick`, `src/arena/script/world.rs` (`75ee751`) |
| `name_x`, `name_y`, `name_z` read a component of the vector variable `name`, when no variable has the whole name | `Parser::load`, `src/arena/script/lang.rs` (`75ee751`) |
| A `script_origin` starts turned by its map `angles` (or `angle`), being a pivot scripts turn things about; a bound entity turns as its parent turns, and a bound inline model collides turned | `World::new`, `map_angles`, `Ent::placed`, `src/arena/script/world.rs`; `Collider::placed`, `src/collision.rs` (`9b80be6`) |
| A bound entity on a script move of its own (doors on a lift cab) goes where the move takes it and stays bound there | `World::tick`, `src/arena/script/world.rs` (`83d2152`) |
| `waitforplayer` waits until the level's first frame has run, as the player appears after it, so `main`'s set-up comes first | `waitforplayer` in `Binding::command`, `src/arena/script/world.rs` (`4b6d8cc`) |
| A thing with a touch thread (`ontouch`) and no trigger volume is touched as a trigger is, by the player only | `World::tick`, `src/arena/script/world.rs` (`ca64ba5`) |
| The entity command `map` sets the `map` key a `trigger_changelevel` goes to (the turbolift scripts point their deck's level change at the next deck with it) | `map` in `Binding::command`, `src/arena/script/world.rs` (`c0ccc52`) |
| `level_ai(0)` holds every character's state machine until `level_ai(1)` | `World::ai_held`; `brain::think`, `src/arena/script/brain.rs` (`2d3e1ae`) |
| A character with a node id (`setnodeid`) uses only helper nodes with that `nodeid` or none: the maps give each placed character its own set (`ent-training_weap1`'s six, 101 to 106) | `Nav::helper`, `src/arena/actors/nav.rs`; `Context::node_id`, `src/arena/script/brain.rs` (`574e002`) |
| Characters told of an enemy by `groupattack` keep it while it lives, in sight or not (the group knows where it is); only those with no enemy of their own take it | `Context::group_attack`, `look_round`, `src/arena/script/brain.rs` (`574e002`) |
| A character weapon's firing rate is the length of its definition's clip that carries the `shoot` event | `read_weapon`, `src/arena/script/acting.rs`; `brain::fire` (`5940b9d`) |
| A HUD screen marked `fullscreen` (the zoom scope) is drawn over the world, not instead of it; a HUD image in a filter blend darkens by its brightness | `Ui::draw_menu` and the HUD image loader, `src/arena/ui.rs` (`cda5733`) |
| A zoom's field of view is horizontal across a 4:3 screen, as a scene camera's is | The zoom in `run`, `src/arena/viewer.rs` (`cda5733`) |
| The tricorder's alternate fire steps through its `hasmodes` that the scripts made available, in the tricorder's order, then back to none; the mode ends when the tricorder is put away | `change_view_mode`, `tick_view`, `src/arena/script/arsenal.rs` (`ca3e78e`) |
| A push trigger with a `target` and no `speed` throws in an arc that tops out at the target, as Quake 3's jump pads do; with a `speed` (or a target no higher) straight at it; without a target, along its `angles` (`5e4bff7`) | `World::push_at`, `src/arena/script/world.rs` |
| Player clips stop the player only and monster clips stop characters only, as in the Quake 3 family; an inline model built only of player clip lets characters through as the world's player clips do (`5e4bff7`, `9c18211`; `m4l1a`'s cubby openings, `m1l1a`'s `forcefield_blue1`) | `World::for_characters`, `Collider::player_clip_only`, `src/collision.rs` |
| A patroller walks on along its node chain without stopping at each node (`9c18211`; stopping and starting made `m1l1a`'s drones hitch) | `Context::extend_patrol`, `src/arena/script/brain.rs` |
| While Use works a puzzle, the item it names (`puzzleobject_itemtouse`, by weapon name or `typeName`) comes out and scans, with its clips and sounds (`6eead51`; not traced in the data) | `work_puzzle`, `Arsenal::item_slot`, `src/arena/script/arsenal.rs` |
| A clip event numbered past the clip's last frame goes off as the clip ends (`6eead51`; the tricorder's ten-frame `raise` opens with a sound on frame 13, its fire clip has a fourth beep on frame 36) | `Track`, `src/arena/actors/mod.rs` |
