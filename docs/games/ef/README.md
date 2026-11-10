# Star Trek: Voyager – Elite Force

Raven Software, 2000, with an Expansion Pack in 2001. Built on id Tech 3 (Quake III Arena) with
Raven's additions.

## Status

Planned for Phase 9 (1.0.0) in the implementation plan (`ArenaVM/docs/IMPLEMENTATION_PLAN.md`,
outside this repository). Nothing here is playable yet.

- No game data is available yet: `ArenaVM/games/EliteForce/` holds only the feasibility study,
  not the game's files.
- ArenaVM has no game profile for it yet. The `ef` folder name is reserved for that profile.
- The stock `IBSP` v46 map format is implemented in `src/bsp.rs` from the published format, but
  has not been run on real data.
- MD3 models are not implemented yet.

## How it differs from Elite Force II

Elite Force II, the game ArenaVM supports first, uses Ritual's Übertools branch. Elite Force is
much closer to stock Quake III Arena. These points come from the feasibility study and need
confirming against the game's files:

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
once the data is available.
