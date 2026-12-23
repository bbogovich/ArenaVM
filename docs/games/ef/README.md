# Star Trek: Voyager – Elite Force

Raven Software, 2000, with an Expansion Pack in 2001. Built on id Tech 3 (Quake III Arena) with
Raven's additions.

## Status

Its maps load and can be flown through. Nothing is playable yet: that is planned for Phase 9
(1.0.0) in the implementation plan (`ArenaVM/docs/IMPLEMENTATION_PLAN.md`, outside this repository).

| Part | State | How it was checked |
|---|---|---|
| Maps (`IBSP` v46) | All 104 load and draw, `tour/` decks included | `--arena-check` (in the gate) and `--arena-sweep`, 2026-12-23; about 30 of the pictures looked at |
| Materials | Every one a surface uses has its script or image | Data. About 800 names that no image resolves for are unused, or tool and sky surfaces |
| Skies | `skyparms` boxes and cloud layers draw | Captured frames |
| Models | MD3 and MDR not implemented, so no characters, weapons or placed props | |
| Scripts, game rules, menus, sound | Not started | |

It runs under the general "Quake 3 family" profile. The `ef` folder name is reserved for its own.

## Data

From the GOG installer (1.2), unpacked without running it:

    innoextract --exclude-temp --language en-US -d gog setup_star_trek_voyagertm_elite_force_*.exe

ArenaVM's data folder is then `gog/BaseEF`; the gate looks in `../games/EliteForce/gog/BaseEF`, or
wherever `ARENAVM_EF1` says. It holds `pak0` to `pak3` and `playermaps`, later ones overriding
earlier ones. `pak3` has the Expansion Pack's maps (the tour of Voyager's decks, more holodeck
programs, more Holomatch arenas).

What the packs hold, for later work: about 1,900 compiled ICARUS scripts (`.ibi`), 700 MD3 and 200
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
| Models | MD3 (head, upper and lower parts joined at tags) | TIKI with skeletal SKL/SKAN v4 |
| Level scripting | ICARUS, compiled to `.ibi` | `.scr` scripts and `.st` state machines |
| Single-player game code | Closed native DLL | Inside `EF2.exe` |
| Multiplayer (Holomatch) | QVM bytecode modules | Native code |

The study is `ArenaVM/games/EliteForce/FEASIBILITY.md`, outside this repository.

## Planned documents

The same set as [Elite Force II](../ef2/README.md): campaign, story, one note per level,
characters, enemies, weapons, items, controls, menus, saves and known gaps. They will be written
as each part starts to work.
