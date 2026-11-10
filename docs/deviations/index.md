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

!!! warning "Vault contradiction"
    A vault memory note from 2026-11-08
    (`macmods-all-repositories-mit-arenavm-is-a-clean-implementation-no-ioquak.md`) still says the
    ArenaVM implementation is GPL-2.0-or-later and harvests ioquake3. The plan and the code
    (`LICENSE-MIT`, `Cargo.toml`) say MIT. That note should be superseded by the developer.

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

## Assumed values (not deviations, but not measured)

Values the game keeps in its code, which is never read or run, so ArenaVM chooses them. Each is
marked "assumed" where it is defined.

| Value | Assumed | Where | Since |
|---|---|---|---|
| Transporter fade (`displayeffect TransportIn`/`TransportOut`) | 1.5 s; the training scripts wait about this long around the effect | `TRANSPORT_TIME`, `src/arena/script/world.rs` | `1473278` (before: 0.3 s in, nothing out) |
| Letterbox bar height | 0.14 of the screen height, each bar | `letterbox` in `Binding::command`, `src/arena/script/world.rs` | 0.6.0; stated in `ARENAVM.md` since `4650e3f` |
| Face easing and blinks | Weights ease at 14 a second (`MORPH_RATE`); a blink of 0.18 s every 2 to 7 s | `src/arena/actors/mod.rs` | 0.7.0 |
| Opacity at which an entity is gone | Below 0.05: not drawn and not solid | `World::render_id`, `World::colliders` | before 0.8.6 |

## Inferred behaviours (not deviations, but not confirmed)

| Behaviour | Where |
|---|---|
| `spawnflags` 64 on doors means "opens on approach" | `DOOR_AUTO_OPEN`, `src/arena/movers.rs` |
| `dispenser_instant` means one press runs to full | `Dispenser`, `src/arena/script/arsenal.rs` |
| Puzzles solve by holding Use for `puzzle_time` | `World::tick_puzzle` |
| When group members carry different `groupdeaththread`s, the last one told runs | `World::died`, `src/arena/script/world.rs` |
| A start with no `targetname` is the default arrival when a spawn spot is missing or unknown | `World::arrive`, `src/arena/script/world.rs` |
| A `trigger_*` with `triggerondeath` fires only when destroyed, never on touch | `Ent::triggers_on_death`, `src/arena/script/world.rs` |
| A scene camera's fov is horizontal across a 4:3 screen; a wider window keeps the 4:3 height (Hor+) | The fov conversion in `run`, `src/arena/viewer.rs` (`4650e3f`) |
| The choice screen doesn't pause the level; the conversation goes on around it | `Ui::push_choice` marks it script-opened, `src/arena/ui.rs` |
| Running any option's thread makes the choice; the first `dialog/*.blg` that defines a name is the one meant | `World::run_thread`, `find_branch`, `src/arena/script/world.rs` |
| `blindlyfollowpath`'s second argument (a flag) can be ignored; the character walks the path's node origins at its clip's pace | `acting::command`, `src/arena/script/acting.rs` (`578ec73`) |
| A character's carried weapon fades with it | `World::fades`, `src/arena/script/world.rs` |
