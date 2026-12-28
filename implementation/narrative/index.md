# ArenaVM — implementation

ArenaVM is an engine, written in Rust and licensed MIT, for games of the Quake 3 family. It is a
fork of **Looking Glass**, the engine that plays *American McGee's Alice* (2000). ArenaVM extends
it so it can run other games from the player's own discs. *Star Trek: Elite Force II* (EF2, 2003)
is the first new game, with mission play the active work; part of the first Elite Force loads
and draws. Alice must keep working through the code Looking Glass already has, which ArenaVM
is built on.

This site documents the implementation as built: how it is put together, where each part lives,
how it is tested and how far each phase has got. It is the `docs` branch of the engine
repository. The code is on the `arenavm` branch.

## What this implementation targets

| Item | Value |
|---|---|
| Documents | The definition, design and specification tiers on this branch describe what is built; this site cites their `R-` requirements, `A-` elements and `M-` entities. Where code and documents differ, the code is the truth. |
| Kind | `prototype` (VibeItOut); issues are on GitHub |
| Requirement status | [Requirements status](requirements-status.md), generated from the implementation ledger |
| Code branch | `arenavm` in `ArenaVM/engine` |
| Engine version | `version` in `Cargo.toml` |
| Code checked against | `arenavm` at `46cb5bf` (2026-12-28). Pages that name an older commit say when something came in. |
| Platforms | macOS on Apple silicon first. The Windows build is inherited and has not been compiled since the fork. |
| Games | Alice (`FAKK` v42 maps), Elite Force II (`EF2!` v20), Quake 3 family (`IBSP` v46, viewable only; all 104 maps of the first Elite Force load and draw since `8a9744c`) |

## Ground rules that shape the code

| Rule | Effect in the code |
|---|---|
| The player supplies the game | Everything is read at run time from the player's `.pk3` archives ([asset VFS](architecture/assets.md)). |
| No game content in the repository | Checks that need game data find it at run time and skip without it. Docs describe content in our own words. |
| Engine, not game | No per-level EF2 logic. Levels run on the game's own scripts ([level scripts](architecture/level-scripts.md)); a [game profile](architecture/game-profiles.md) holds only engine differences. |
| Ritual's source stays closed | The `code/` folder in EF2's `pak0.pk3` is never read or copied; the extractor skips it. |
| No original executables | `EF2.exe` and the game's DLLs are never run or loaded. Since `eaeb098` the game logic DLL is read statically (disassembled, no code copied) to check how characters and scripts behave; rules taken from it are listed in [deviations](deviations/index.md#values-taken-from-the-game-dll). |
| Alice must not regress | `--validate-all` runs in the [gate](testing.md#the-gate). |

## Where to start

| You want to | Read |
|---|---|
| Build and run it | [Getting started](getting-started.md) |
| See how it is put together | [Architecture](architecture/index.md), then the [code map](code-map.md) |
| Find out what works | [Implementation status](implementation-status.md) and [features as built](features/index.md) |
| Fix something | [Workflows](workflows/index.md) and [testing](testing.md) |
| Know where it departs from the plan | [Deviations](deviations/index.md) |

## Related documents

These live outside this site. Paths are given, not links, because they are on other branches or
outside the repository.

| Document | Where |
|---|---|
| Status, checks and known gaps | `ARENAVM.md` on the `arenavm` branch |
| Per-game documents (campaign, levels, characters, weapons, menus) | `docs/games/` on the `arenavm` branch: `docs/games/ef2/README.md` for EF2, `docs/games/alice/README.md` for Alice |
| The plan | `ArenaVM/docs/IMPLEMENTATION_PLAN.md` (outside the repository) |
| Extractor and modding designs | `ArenaVM/docs/EXTRACTOR.md`, `ArenaVM/docs/MODDING.md` |
| Earlier feasibility study (superseded) | `ArenaVM/docs/FEASIBILITY.md` |

!!! note "Reading one section"
    Every page is built from plain headings so a client can fetch one section, for example
    `vio docs page architecture/level-scripts.md --section "Key Symbols"`.
