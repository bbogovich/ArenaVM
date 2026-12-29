# Star Trek: Voyager – Elite Force

Raven Software, 2000, with an Expansion Pack in 2001. Built on id Tech 3 (Quake III Arena) with
Raven's additions.

## Status

It has its own profile and app, which opens on a list of its maps. The maps load and can be walked or
flown through. Nothing is playable yet: that is planned for Phase 9
(1.0.0) in the implementation plan (`ArenaVM/docs/IMPLEMENTATION_PLAN.md`, outside this repository).

| Part | State | How it was checked |
|---|---|---|
| Maps (`IBSP` v46) | All 104 load and draw, `tour/` decks included | `--arena-check` (in the gate) and `--arena-sweep`, 2026-12-23; about 30 of the pictures looked at |
| Footing | The player stands where the map begins and walks on all 104 | `--arena-walk-check` (in the gate, which fails below 104), 2026-12-28 |
| Materials | Every one a surface uses has its script or image | Data. About 800 names that no image resolves for are unused, or tool and sky surfaces |
| Skies | `skyparms` boxes and cloud layers draw | Captured frames |
| Models | Every MD3 (716) and MDR (201) is read; objects and items the single player maps name are drawn with their skins, in the map's light. Characters and weapons in play are not placed yet, and placed models are not solid | `--arena-check` over the data (2026-12-28); captures of scav5, `tour/deck08`, voy1, voy17 and stasis1 |
| Level scripts | All 1,918 read and run; what they ask of characters is counted and passed over ([below](#level-scripts)) | `--arena-level-script-check` (in the gate), unit tests, and the tutorial's opening played unseen, 2026-12-28 |
| Game rules, menus | Not started | |

## Where a map begins

A map opened from the list puts the player where play begins, as far as the data says it
(`src/games/ef1/start.rs`). The level scripts then run from there, and may move the player themselves.

1. **Where the opening moves the player.** The compiled scripts that the map runs as it opens (the
   world's, the start's and what the start's target fires) are read ahead, not run. A move of `munro` to a
   tag after a cut scene has begun is where play begins: the last one in the order written, waits
   and conditions aside. A move with no cut scene before it is one in the middle of play, such as the
   tutorial's out of the holodeck, and is left alone.
2. **The map's own start.** A campaign map's `info_player_start`, the unnamed one first where there
   are several. A map for several players has none: a Holomatch start, those marked initial first,
   then a team's. The original picks among these by where others are; that order is **assumed**.
3. A start someone stands in is tried last, and one with no room for the body passes to the next.

The player faces the way the start or the tag says. At a start they are put down from 9 units above
it, as Quake 3 does (**assumed**); at a tag, at the tag.

The maps that begin somewhere other than their own start are `borg1` (its start is in the room that
holds the opening's title), `scavboss`, `voy1` and `voy5`.

Where it can't be told:

- `voy20` is the closing film and nothing else; its start faces a wall.
- `_brig` and `voy17` start facing a wall close by, at their own start. Whether the original shows
  anything else there is not known.
- `scav1` and `voy3` start well above any floor, with nothing between, and the player falls to it,
  as the data has it.

Brush models with an origin brush (lifts, doors, trains, rotating things and many static brushes)
are stored about their entity's `origin` and are placed there when the map is read, for drawing and
for collision. A `func_usable` is solid and drawn while it is there: spawn flag 1 starts one away,
each use turns it over, and flag 8 keeps one as it is (read from the maps; flag 8's meaning is
assumed). Using one by hand is not run yet.

## Its profile

Its code is in `src/games/ef1/`; its saves, settings and app are named `ef`. It is told from other
games with `IBSP` maps by the compiled level scripts in its data, `real_scripts/*.ibi`. It declares its
keys, where its maps begin, what stands in them, its level scripts and that a `func_usable` is there or not, and nothing else: none of Elite Force II's names, rules, or collision and drawing differences run
in it.

The player's figures are the single-player game's own. They were read from its program,
`efgamex86.dll` in `BaseEF`'s folder, without running it (GOG 1.2 build; addresses as the DLL
loads, base `0x20000000`). The walking speed also needs the client program, `stvoy.exe`, which decides
how hard a walking player pushes. Lengths are map units, speeds units a second.

| Figure | Value | Where it comes from |
|---|---|---|
| Running speed | 250 | `g_speed`'s default, `"250"`, registered at `0x20068d96` |
| Walking speed | 126 | `stvoy.exe` `0x405440`: a walking player pushes 64 of the 127 a runner does, so 250 x 64 / 127; the DLL scales the speed by it (`0x20011b90`) |
| Crouched speed | 125 | Half the speed, walking or running (`0x20012234`; the 0.5 at `0x200be1a4`) |
| Jump speed | 225 | Set outright by the jump (`0x2001244c`); a crouch adds nothing |
| Gravity | 800 | `g_gravity`'s default, `"800"` |
| Body | 24 wide, 56 high | Box from -12 to 12 across and -24 to 32 high (`0x200cdeb8`, `0x200126a7`) |
| Crouched body | 40 high | Top lowered from 32 to 16 (`0x20013360`) |
| Eye | 52 above the feet | View height 28, four under the top (`0x20013549`) |
| Crouched eye | 36 above the feet | View height 12 (`0x20013526`) |
| Step height | 18 | `0x200be298`, used by the step and slide move |
| Falling damage | as Quake 3 | **Assumed.** The game has its own rule around `0x20013570`, not worked out |

ArenaVM keeps its own ground and air acceleration for every game. The game's are 12 and 4, with a stop
speed of 100 (`0x200be1a0` to `0x200be1b0`); they are not used. Characters other than the player have
their own sizes and speeds in the game, which nothing here reads yet. Nothing has been compared with the
original game running.

Flying (V) goes at one and a half times the running speed, 375, and at five times with Shift.

Bindings, saves and the like that earlier builds wrote for this game are in the general folder, `q3`.
They are left there and not carried over.

## Keys

From the game's own `default.cfg` (`pak2`'s, which overrides `pak0`'s), for what ArenaVM can act on. That the
single-player game starts with this file is assumed.

| Key | Action |
|---|---|
| W, S or Up, Down | Move forward, back |
| A, D or comma, full stop | Strafe |
| Left, Right | Turn |
| Shift | Walk instead of run (hold) |
| X or / | Jump |
| C | Crouch (hold) |
| Space | Use |
| Page Down, Delete, End | Look up, look down, centre the view |
| F5, F9, F8 | Quick save, quick load, debug dump (ArenaVM's choice) |
| Controller | A jump, B crouch, X use, left stick click walk (ArenaVM's choice) |

The file's other commands (weapons, zoom, mission information, chat and votes) have no key here, since nothing
acts on them yet; nor has its third key for moving forward, the right mouse button.

## Level scripts

The game's level scripts were written in ICARUS and shipped compiled, as `real_scripts/**/*.ibi`. The format below was
worked out from the files.

A file is `IBI\0`, 4 bytes of version, then blocks to its end. A block is a command number, a member count and a
byte of flags; a member is a kind, a size and that many bytes.

| Number | Command | Number | Command |
|---|---|---|---|
| 19 | `affect` an entity, until its `end` | 34 | `remove` |
| 20 | `sound` | 35 | `camera` |
| 21 | `move` | 38, 39 | `if`, `else` |
| 22 | `rotate` | 41, 42 | `task`, `do` |
| 23 | `wait`, for a time or a task | 43 | `declare` a variable |
| 25 | `end` of a block | 44 | `free` a variable |
| 26 | `set` | 46, 47 | `signal`, `waitsignal` |
| 27 | `loop` | 48 | `play` |
| 29 | `print` | 31, 33 | `flush`, `kill` |
| 30, 32 | `use`, `run` | | |

What an entity in the map does when set off, as far as it is known (`src/games/ef1/level.rs`; read from the game's program
without running it, and from its maps):

- `spawnscript` runs as the level begins, or for a character with a name when it is first used; `usescript` whenever it is used. `script_targetname`
  and `npc_targetname` are the names scripts call entities by, before `targetname`.
- `target_scriptrunner` runs its `usescript` as many times as `count` says (once unless told, -1 for ever), no sooner than `wait`
  seconds after the last, `delay` seconds late; on whoever set it off with spawn flag 1.
- `trigger_multiple` and `trigger_once`: flag 4 needs the use key; flag 128 is off until a `target_activate` (**assumed**).
- `func_usable` comes and goes when used, unless flag 8 keeps it; flag 1 starts it gone.
- `target_level_change` goes to `mapname`, at the start named `target`.
- Spawn flags 256, 512 and 1024 leave an entity out on easy, medium and hard. Medium is **assumed** throughout.

Characters come later. Until then a walk to a place, and a pose held for a time, count as one second (**assumed**) and everything else
asked of a character as over at once, so a script never hangs on one; the first of each kind is printed. Characters' lines are heard, and scripts
wait for them as long as they last. `ARENAVM_TRACE_SCRIPTS=1` prints each command as it runs.

Not done yet, each printed once when a script asks for it: doors moved by a script, a camera
led along a path or kept at a distance from what it follows, objectives and mission text, text looked up
by a key, timescale, films, music tracks, sound sets, and a delay counter's second target.

## Its app

    python3 tools/build_bundle.py --game ef --data ../games/EliteForce/gog/BaseEF

`--data` names `BaseEF` itself or a folder that holds it. The app is for your own computer only.

## Data

From the GOG installer (1.2), unpacked without running it:

    innoextract --exclude-temp --language en-US -d gog setup_star_trek_voyagertm_elite_force_*.exe

ArenaVM's data folder is then `gog/BaseEF`; the gate looks in `../games/EliteForce/gog/BaseEF`, or
wherever `ARENAVM_EF1` says. It holds `pak0` to `pak3` and `playermaps`, later ones overriding
earlier ones. `pak3` has the Expansion Pack's maps (the tour of Voyager's decks, more holodeck
programs, more Holomatch arenas).

What the packs hold, for later work: 1,918 compiled ICARUS scripts (`.ibi`), 700 MD3 and 200
MDR models, 70 `.nav` files, 42 Bink films, 8,100 MP3s, and Holomatch's three QVM modules. The
single-player game code is `efgamex86.dll`.

What its maps needed beyond the published format:

- A bevel among a brush's later sides can turn it inside out (`voy4`, `hm_borgattack`). The first
  six sides give its bounds, as in Quake 3.
- A leaf with no surfaces can keep the compiler's cleared, inverted bounds (`tour/deck01`).

## How it differs from Elite Force II

Elite Force II, the game ArenaVM supports first, uses Ritual's Übertools branch. Elite Force is
much closer to stock Quake III Arena. The map format is confirmed; the other points come from the
feasibility study:

| Area | Elite Force | Elite Force II |
|---|---|---|
| Maps | `IBSP` v46 | `EF2!` v20 |
| Models | MD3 for things and heads, MDR for bodies (head, upper and lower parts joined at tags) | TIKI with skeletal SKL/SKAN v4 |
| Level scripting | ICARUS, compiled to `.ibi` | `.scr` scripts and `.st` state machines |
| Single-player game code | Closed native DLL | Inside `EF2.exe` |
| Multiplayer (Holomatch) | QVM bytecode modules | Native code |

The study is `ArenaVM/games/EliteForce/FEASIBILITY.md`, outside this repository.

## Planned documents

The same set as [Elite Force II](../ef2/README.md): campaign, story, one note per level,
characters, enemies, weapons, items, controls, menus, saves and known gaps. They will be written
as each part starts to work.
