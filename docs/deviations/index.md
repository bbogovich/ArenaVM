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
| DEV-12 | Physics values measured from the original | EF2 body heights, eye, falling damage and ladder speed assumed (marked in code) | Open |
| DEV-13 | macroquad from crates.io, unchanged (as inherited from Looking Glass) | macroquad 0.4.14 vendored in `vendor/macroquad` with one change, patched in through `[patch.crates-io]` | Built 2026-11-10 (`8c969d5`) |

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
so the body heights (92 and 54), eye (88), falling damage (Quake 3's) and ladder speed (150) are
assumed and marked as such in `src/games/mod.rs`, `src/arena/viewer.rs` and `ARENAVM.md`. Walk
speed, run speed and jump come from the game's `game.cfg`.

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

## Assumed values (not deviations, but not measured)

Values the game keeps in its code, which is never read or run, so ArenaVM chooses them. Each is
marked "assumed" where it is defined.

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

## Open questions

| Question | What ArenaVM does | Where it is recorded |
|---|---|---|
| The burst rifle's bullet does 13 by its weapon definition and 15 by `global/gameplay.gdb`. Which does the original use? | Uses the weapon definition's 13; the database's weapon objects aren't read (`2c54ed7`) | `ARENAVM.md`; [gameplay database](../features/gameplay-database.md) |
| Does the original count secrets per game or for ever? | Counts for ever (assumed, above) | `ARENAVM.md`, `docs/games/ef2/ITEMS.md` |
| In `ef2_minigame2`, does the player move relative to the camera (`forceMoveType secret`)? | Relative to the player's own facing (`bde9ede`) | `docs/games/ef2/levels/OTHER_MAPS.md`; [fixed-camera levels](../features/fixed-camera-levels.md) |
| In `m1l1c`, how does a player get round `forcefield_green9` and `_10` to the main lift? Power coupling 3 and distribution node 2, which drop green9, are in sight only from south of it | The drive stops at the top of the end-of-hallway lift (`2c72701`). The route round to them, and to coupling 4 and node 3 for green10, isn't found; no engine fault is known to block it | `docs/games/ef2/levels/m1l1c-borg_sphere.md`, `KNOWN_ISSUES.md`; [drive routes](../features/drive-routes.md) |
| Should a lift's call volume wait for the entity its `requiredentity` names? | It doesn't: `m1l1c`'s start lift goes down without Chell, though its call volume names her (`2c72701`) | `docs/games/ef2/levels/m1l1c-borg_sphere.md`, `KNOWN_ISSUES.md` |

### Resolved questions

| Question | Answer | Resolved in |
|---|---|---|
| In `m1l1a`, how does a player reach power coupling 1, which drops `forcefield_green3`? Read from the map's brushes it sits in a shaft that solid brushes close on every side | By crawling in. No standing place outside the shaft has a shot at it (`--arena-sight-check`); shooting the plasma conduit by Chell's cell leaves a crouch-high hole into a tunnel, which leads through a tube room and along a crawlway into the bottom of the shaft, and the coupling is shot from there. ArenaVM had blocked the hole with spark emitters as solid boxes, though their definitions spawn them `ghost`; a `ghost` or `notsolid` definition now makes a model unsolid. The `m1l1a` drive reaches the exit. From `ce059f9` to `df6b579` this was open, and the drive stopped there | `df6b579`; `docs/games/ef2/levels/m1l1a-borg_sphere.md`, `KNOWN_ISSUES.md` |

## Inferred behaviours (not deviations, but not confirmed)

| Behaviour | Where |
|---|---|
| `spawnflags` 64 on doors means "opens on approach" | `DOOR_AUTO_OPEN`, `src/arena/movers.rs` |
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
| A tricorder view mode tints the view with the longest `hud/<start of the mode's name>` shader; modes with none (`torpedostrike`, `forcevisible`) aren't tinted. The game code holds the real choice | The tint in `run`, `src/arena/viewer.rs` (`ca3e78e`) |
| The tricorder's alternate fire steps through its `hasmodes` that the scripts made available, in the tricorder's order, then back to none; the mode ends when the tricorder is put away | `change_view_mode`, `tick_view`, `src/arena/script/arsenal.rs` (`ca3e78e`) |
