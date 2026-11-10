# Revision history

The site's own change log. Code history is on the `arenavm` branch (`git log arenavm`).

| Date | Code checked against | Change |
|---|---|---|
| 2026-11-10 | `arenavm` at `ce446af` (0.8.6 plus `game.` variables) | First version of the site: home, getting started, build setup and packaging, testing, implementation plan (index and Phases 0–9), architecture (overview and 16 subsystem pages), code map, features as built (12), implementation status, deviations, workflows. |
| 2026-11-10 | `arenavm` at `7e1b76e` (0.8.6 plus five commits) | New feature pages: game variables, spawn spots, death threads and spawning. Updated: testing (gate's visit step, `ARENAVM_VISIT_LEVELS`, `ARENAVM_VISIT_FIGHT`, `ARENAVM_AIM`, `--map name$spot`, test counts), level scripts (`do … while`, loop guard, arrival, deaths and spawners, headless checks), game loop (arrival, `$spot` kept), saves (arrival thread dropped on load), actors (death and spawning), implementation status, Phases 5 and 7, deviations (inferred behaviours), code map, home. |

## Engine releases covered

| Version | Commit | Summary |
|---|---|---|
| 0.1.0 – 0.5.1 | `9fb4742` | Fork; EF2 world, models, extractor, walking (one commit; `Cargo.toml` reads 0.5.1) |
| 0.5.2 | `9394bca` | Each character's own head mesh |
| 0.6.0 | `d2c152f` | Level scripts: compiler, VM, world |
| 0.7.0 | `c6631e3` | Characters: live skeletons, cinematics, state machines |
| 0.8.0 | `5e44047` | Weapons, HUD, menus, objectives, saves |
| 0.8.1 | `8bb1a24` | Xbox controller |
| 0.8.2 | `efe532f` | First tutorial run fixes |
| 0.8.3 | `0f5f94b` | Name groups, solid props, body triggers |
| 0.8.4 | `fae65f6` | Ladders hold, falls hurt, terminals heal, keys rebind |
| 0.8.5 | `11618b4` | Menus as the game's own, lifts, overlay and dump, per-game docs |
| 0.8.6 | `07d8591` | Lifts carry by their real shape |
| — | `ea019f5` | SpecItOut manifest and gate |
| — | `ce446af` | `game.` variables last the whole game |
| — | `1ffd7d8` | Level changes arrive at their spawn spot and run its thread; visit check follows levels |
| — | `9e535cd` | Death threads, group death threads and `spawnnow` from scripts; fight and visit checks fight |
| — | `53d498d` | Target chains that loop back on themselves stop |
| — | `3801d26` | `do … while` compiles |
| — | `7e1b76e` | Opening plays from training through `m1l1a`; credits to their end; `triggerondeath`, `killtarget`, `followpath`; `ARENAVM_AIM`; gate extended |

Version numbers per commit are read from `Cargo.toml` at each commit; the earlier commits
on the branch (to `3169f5c`) are LookingGlass-Mac's macOS port, and before that Looking Glass.
