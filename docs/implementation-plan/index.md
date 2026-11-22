# Implementation plan

The phased plan from `ArenaVM/docs/IMPLEMENTATION_PLAN.md` (status active, 2026-11-08), one page
per phase. Each phase ends with an app named `ArenaVM-<game>-<version>.app` in `ArenaVM/dist`.
Results per phase are on [implementation status](../implementation-status.md).

| Phase | Version | Delivers | Status |
|---|---|---|---|
| [0 Fork](phase-0-fork.md) | 0.1.0 | Looking Glass renamed and building as ArenaVM; game profiles and detection; the bundle tool | Done |
| [1 Disc and world](phase-1-disc-and-world.md) | 0.2.0 | Disc layout mounted; `EF2!` maps, DDS, shaders, lightmaps; free-fly viewer | Done |
| [2 Models](phase-2-models.md) | 0.3.0 | TIKI, SKL/SKAN v4, TAN, `.skm`; placed props and characters posed | Done |
| [3 Extractor](phase-3-extractor.md) | 0.4.0 | Extractor stages X1 and X2: maps, textures, models and animation to glTF | Done (X1, X2) |
| [4 Walk](phase-4-walk.md) | 0.5.0 | First-person player, collision, doors and movers, sound, music | Done, with gaps |
| [5 Scripts](phase-5-scripts.md) | 0.6.0 | `.scr` compiler and VM; threads; entity commands; triggers; level changes | Done for the world |
| [6 Actors](phase-6-actors.md) | 0.7.0 | `.st` state machines, `.ai`, movement and combat, TIKI events, dialogue with lip-sync | First pass |
| [7 Game](phase-7-game.md) | 0.8.0 | Weapons and damage, HUD and `.urc` menus, inventory, objectives, saves, campaign flow | First pass; at 0.9.5 (`a74249e`): missions 2 and 3 and Enterprise visits 1 and 2 played through in the real loop; `m4l1a` driven to its exit, the rest of mission 4 not; at `2fc2c6c` mission 1 plays through again as one game (the `m1l1a` and `m1l1b` stops recorded at 0.9.4 and 0.9.5 were runs with `ARENAVM_AIM` set, not a regression) |
| [8 Modding](phase-8-modding.md) | 0.9.0 (planned; used by Phase 7, [DEV-14](../deviations/index.md#dev-14-version-090-used-before-phase-8)) | Mod folders and overlays; packager refusing original content; scene capture (X3) | Not started |
| [9 More games](phase-9-more-games.md) | 1.0.0 | Stock `IBSP` v46 and MD3; multiplayer decisions; Windows verification | Not started |

## Ground rules

| Rule | In practice |
|---|---|
| The player supplies the game | Input is the raw contents of the player's own discs, copied to a local drive. |
| No game content in the repository | Game data lives in `ArenaVM/games`, outside the repository. Tests that need it find it at run time and skip without it. |
| Bundles are local | Apps with data inside go to `ArenaVM/dist`, carry a notice, and are never published. |
| Engine, not game | Levels, story and characters come only from the player's data, by running the game's own scripts. No per-level EF2 logic. A profile holds only engine differences. |
| Ritual's source stays closed | `pak0.pk3` contains Ritual's game source under `code/`. It is never copied or translated; formats are worked out from the data; the extractor skips `code/`. |
| No original executables | `EF2.exe` and the game's DLLs are never run or loaded. |
| Alice must not regress | Every phase re-runs the Alice checks. |

## Checks for every phase

- `cargo test --release`
- Alice: `--validate-all`, plus one rendered capture compared by eye
- EF2: `--arena-check`
- Captures of representative maps, inspected before an app is declared done

These grew into the [gate](../testing.md#the-gate) (`scripts/check.sh`).

## Why this order

The extractor comes early because it needs only the loaders of Phases 1–2, and it's useful long
before the game is playable. Phases 5–7 are by far the largest: EF2's game logic shipped compiled
inside `EF2.exe`, so script commands and character behaviour are implemented from what the
scripts ask for and from watching the original run. Hand testing sets their priorities.
