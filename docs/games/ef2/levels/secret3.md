# Secret map 3: the cloning facility (`secret3`)

| | |
|---|---|
| Part of | Bonus holodeck programs, unlocked from the main menu's Secrets page |
| Reached from | Main menu, Secrets, "Secret Map 5" (not 3): enabled once `g_secretCount` is 60 or more. See [`secret1`](secret1.md#how-it-is-reached) |
| Leads to | Back to the main menu: the script fires a level change with no map, then `disconnect` |
| Script | `maps/secret3.scr` |
| ArenaVM status | Ends: with `ARENAVM_VISIT_FIGHT=1 --arena-visit-check secret3` (staged) the bashers and lurkers die, the objective completes and the level disconnects to the menu at 32 s (November 2026). Not hand-tested. |

## What happens

A Romulan-style installation with flickering lights, using the `m10l1-romulan_installation`
music, staged as a holodeck program. The player starts at (1792, -1024, 16) with the phaser (STX),
compression rifle, field assault rifle and tetryon gatling gun, 200 of each ammunition type and
100 armour, with the gatling gun in hand. Objective: `secretObjectiveS3`.

1. A lurker floats in a tube (`tube_lurker1`) and reacts when the player passes (`tubeLurker1`).
2. `floordragRomulan` at (1792, -508, 56): a dead Romulan (`floordrag_romulan`) is dragged away in
   jerks, then a wall bursts (`lurker1_wall`) and `lurker1` spawns and attacks.
3. Further `trigger_once` volumes spawn more lurkers (`lurker2_spawn`, and `lurker3Thread` for
   `lurker3`).
4. Two large doors open in five stepped stages (`bigDoor1Open`, `bigDoor2Open`) and close again
   behind the player (`bigDoor1Close`, `bigDoor2Close`), each closing spawning bashers
   (`char/alien-type1c-basher.tik`) that attack.
5. From `basher2` on, each basher's death spawns the next (`basher3Thread`, `basher4Thread`,
   `basher5Thread`). When `basher5` dies, `levelComplete` completes the objective, the holodeck
   grid returns, and the script fires a level change with an empty map and then sends
   `disconnect`.

Two Romulan health consoles and two Romulan energy consoles (`Dispenser` TIKIs) stand in the level.

## Enemies

| Enemy | TIKI | Notes |
|---|---|---|
| Lurker | `char/alien-type1a-lurker.tik` | From `func_spawn` entities; three more (`tube_lurker1`, `3`, `4`) are script models in tubes |
| Basher | `char/alien-type1c-basher.tik` | `basher1` and `basher2` from the door triggers, then `basher3`..`5` one after another |

## Terminals

| Console | TIKI | Gives |
|---|---|---|
| Health, 2 | `enviro/romulan_health_console.tik` | Health, 200 at 40 a second, instant |
| Energy, 2 | `enviro/romulan_energy_console.tik` | Plasma ammunition (`dispenser_type ammo`, `dispenser_subtype Plasma`), 200 at 40 a second, instant |

## Exits, gates and secrets

| What | Where | Notes |
|---|---|---|
| End | `levelComplete`, when `basher5` dies | Level change with no map, then `disconnect` |
| Secrets | None | |

## ArenaVM status

- `ARENAVM_VISIT_FIGHT=1 --arena-visit-check secret3` (November 2026, after the `killthread` command): the enemies are killed, `secretObjectiveS3` completes at 20 s and the script disconnects to the menu at 32 s. The bullets below are from before.
- **Appears unable to end.** The chain from `basher2` to `levelComplete` is set with the entity
  command `killthread`, which ArenaVM accepts and does nothing with
  (`src/arena/script/world.rs`). Found by reading ArenaVM's source, not by a run.
- **Energy consoles heal instead of giving plasma.** ArenaVM's dispenser code knows armour and
  treats every other type as health (`tick_dispensers` in `src/arena/script/arsenal.rs`), so
  `dispenser_type ammo` is handled as health. Found by reading the source.
- `--arena-visit-check secret3` (a staged check, not a play-through) shows `secretObjectiveS3`,
  walks into the tube, drag, lurker and door triggers, and stops at 55 seconds with one thread
  waiting: `floordragRomulan`, waiting for the dragged body to finish a move. So `lurker1` never
  appears in the check. The script moves a `script_model` with `moveNorth`; why the move doesn't
  finish was not looked into.
- `--arena-fight-check secret3` fired 137 shots, 9 hits, and killed 1 enemy.
- Not hand-tested on 0.8.4. For the menu, see [`secret1`](secret1.md#arenavm-status).

## Sources

Read from the player's own data at run time: the map's entities, the level script, the consoles'
TIKI files, the secrets menu under `loc/Eng/ui/`, and the objective text under `loc/eng/`. No
dialogue or script bodies are copied here.
