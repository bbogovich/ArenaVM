# Phase 7 — Game

Version 0.8.0 to 0.8.6 (current). **First pass done; hand-test fixes continuing.**

## Delivers

Player weapons and damage, HUD and `.urc` menus, inventory, objectives, saves, campaign flow.

## Hand test

Play a mission start to finish, then the campaign.

## As built

| Version | Item | Where |
|---|---|---|
| 0.8.0 | Main menu, weapons with viewmodels, clips, pools, hits, projectiles, pickups, armour, death and retry, HUD and menus, objectives, saves, inventory carried | `src/arena/script/arsenal.rs`, `src/arena/ui.rs`, `src/arena/script/savestate.rs`, `src/arena/script/objectives.rs` |
| 0.8.1 | Xbox controller for play and menus | `src/input.rs`, `src/arena/viewer.rs` |
| 0.8.2 | Inline models in place; transparent surfaces drawn; dialog text; crouch, ladders, script fades | `src/bsp.rs`, `src/render_fx.rs`, `src/arena/viewer.rs` |
| 0.8.3 | Commands to a name reach every entity with it; solid props; triggers test the whole body; speech said twice plays once | `src/arena/script/world.rs`, `src/arena/script/acting.rs` |
| 0.8.4 | Ladders hold; falling damage; terminals; use triggers from arm's length; Windows-1252 text; rebindable keys; menu sounds | [features](../features/index.md) |
| 0.8.5 | Menus as the game's own; lifts carry; pain and landing sounds; Use answers what the player faces; body 92 and eye 88 (assumed); music stops on leaving; overlay and dump; per-game docs | [features](../features/index.md) |
| 0.8.6 | Lifts carry by their real shape | [lifts](../features/lifts.md) |
| after 0.8.6 (`ce446af`) | `game.` variables last the whole game: carried and saved | [saves](../features/saves.md) |

Result: **no mission has been played through yet.** Everything is implemented but checked piece by
piece. See [implementation status](../implementation-status.md) and
`docs/games/ef2/KNOWN_ISSUES.md` on the `arenavm` branch.
