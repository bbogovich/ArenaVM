# Training 4: target shooting (`ent-training4`)

| | |
|---|---|
| Part of | Holodeck training, level 4 of 4 |
| Reached from | [`ent-training3`](ent-training3.md), through its thread `area3_End` |
| Leads to | [`m0-intro`](m0-intro.md), through the script thread `area4End` |
| Script | `maps/ent-training4.scr`, with `maps/training/global_training.scr` |
| ArenaVM status | Plays through in the real game loop with `ARENAVM_AIM=1 ARENAVM_FIRE=1`: both target waves are shot and the level changes to `m0-intro` (November 2026). Not hand-tested. |

## What happens

A shooting range under a black star dome. The player stands at (-1192, 3152, 0) with Tuvok on a
platform to the left, spawned by the script at (-1704, 3152, 10). The inventory is emptied and
the view modes reset to none.

1. The holodeck grid fades, Tuvok fades in, and the player gets the phaser with 200 plasma.
   `phaserT4` is shown.
2. **Phaser stage.** Targets (`efx/training_target.tik`, spawned as `target1`..`target10`) rise
   320 units in 2 seconds from nine spots in a row in front of the player (`targetLocation1`..`9`).
   First they come at random spots, then the script sweeps along the row and back. A hit plays a
   small explosion and counts. After 7 hits `phaserT4` completes.
3. **Rifle stage.** The phaser is swapped for the compression rifle and `rifleT4` is shown.
   Targets come from the row again, then fly arcs along five spline paths (`splineArch1`..`5`)
   that take 4 seconds. After 13 hits in total `rifleT4` completes.
4. **End.** `area4End` makes the player invulnerable and changes level to `m0-intro`.

Ammunition doesn't run out: `watchPlasmaAmmo` tops plasma back up to 200 whenever it falls to 120
or below, and a use trigger (`triggerGiveMoreAmmo` at (-1192, 3036, 66)) sets it to 200.

## Characters

| Character | TIKI | Role |
|---|---|---|
| Tuvok | `char/starfleet_tuvok-training.tik` | Spawned by the script; instructor, speaks between stages |

No enemies; the targets are script models.

## Exits, gates and secrets

| What | Where | Notes |
|---|---|---|
| Exit | Script thread `area4End` | Spawns a `trigger_changelevel` to `m0-intro` after 13 hits |
| Fall catcher | `trigger_teleport` `playerHoloWarp` at (-1192, 4192, -1008) | Returns the player to the start |
| Unused | `hoopLocation1`..`9` | Placed in the map; the script doesn't use them |
| Secrets | None | No `trigger_secret` or golden starship in this map |

## ArenaVM status

- November 2026: the spinning was a `do { } while ( );` loop, which ArenaVM's compiler didn't
  know, so `do` compiled as a word and the `while` as a loop with an empty body. `do`-`while` now
  compiles. The second wave's targets ride splines with `followpath`, now run for things that
  aren't characters. In the real game loop (`ARENAVM_AIM=1 ARENAVM_FIRE=1 --map ent-training4`,
  aiming at the nearest target in sight and holding the trigger) both the phaser and the rifle
  waves were shot, and the run went on through `m0-intro` into `m1l1a-borg_sphere`. The staged
  check also reaches the exit with `ARENAVM_VISIT_FIGHT=1`. The notes below are from before.
- `--arena-visit-check ent-training4` (a staged check, not a play-through) stops at 79 seconds
  with one trigger left (`triggerGiveMoreAmmo`) and six threads waiting: `spawnWave1` and the
  target threads, which wait for targets to be shot. `phaserT4` is shown at 34 seconds. The check
  doesn't shoot, so this stall is expected.
- `--arena-script-check` reports `queTargetAtRandomLocation` cut short for spinning 213 times on
  this level. The cause was not looked into; the thread contains a loop that picks a random spot
  different from the last one.
- Not hand-tested on 0.8.4, so whether the targets can be hit in ArenaVM is not established.

## Sources

Read from the player's own data at run time: the map's entities, the level script, and the
objective and dialogue text under `loc/eng/`. No dialogue or script bodies are copied here.
