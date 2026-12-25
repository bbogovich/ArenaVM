# Borg sphere 3: the boss (`m1l3-borg_boss`)

| | |
|---|---|
| Part of | Mission 1, Borg sphere, map 7 of 7 (last) |
| Reached from | Whichever of [`m1l2b-borg_sphere`](m1l2b-borg_sphere.md) and [`m1l2c-borg_sphere`](m1l2c-borg_sphere.md) the player finishes second, by script (`LevelEnd`) |
| Leads to | [`m2l0-sfa`](m2l0-sfa.md), by script after the boss dies |
| Script | `maps/m1l3-borg_boss.scr`, with `maps/m1/m1_forcefields.scr`, `maps/m1/m1_deathCinematic.scr` and the shared `global_*` scripts. The boss's AI is the state machine `ai/BrgBos/MS_BrgBos.st` with its packages |
| ArenaVM status | Played through in the real loop to `m2l0` with the aiming hook (`scripts/drives/ef2/m1l3-borg_boss.drive`), through all four of the boss's stages since December 2026. |

## What happens

Munro is alone. The opening scene (`cinematicIntro`, skippable) has him beam in and call
Voyager: the rest of the team got home, but interference sent his own pattern back into the
sphere, to its central plexus. A blue forcefield (`bluefield`) comes up behind him, the main
doors unlatch and open, and a lift (`lift_boss`) raises the boss, an advanced Borg drone, into
the arena. When the scene ends the player gets control, the objective `DestroyBoss` (list
`m1l3-borg_boss`) is shown, the boss's AI is switched on, and Tuvok and Munro argue over the
comm about whether Voyager should leave without him.

### The fight

The boss (`borgboss`, `char/borg_boss.tik`) has 1000 health and adaptive armour. Its TIKI gives
it 95% resistance to the compression rifle and to `vaporize` damage. Its state machine moves it
through four stages as its health drops (stage 2 at 800, stage 3 at 500, stage 4 at 300; the stage 1
package's own figures of 400 and 200 are only used to tell stage 2 apart). Each
stage change runs the script's `stage_change_cinema_start`, a short scene that removes a set of
the boss's armour surfaces and then puts it in the next stage (`goToStage`). The stage 3
package runs `borgspawn`, which beams in four drones from one of four random sets of the eight
`borgspawn1`..`8` spawners.

Three adaptive nodes stand around the arena (`node1` at (-784, -257, 32), `node2` at
(912, -255, 32), `node3` at (64, 1393, 32)). Each has a forcefield (`forcefield1`..`3`) placed
at the same spot, apparently shielding it, and a tricorder panel nearby
(`node1Puzzle`..`node3Puzzle`, 3 seconds to use). The numbers don't match: `node1Puzzle` and
`forcefield1` are at `node2`, and the other way round.

1. Using a panel drops its forcefield for 5 seconds, then the field powers up again and the
   panel resets.
2. Shooting a node while its field is down puts the boss in its disabled state (`disable`), and
   the node's lift carries it up 448 units. About 50 seconds later the node is shown intact and
   lowered again.
3. When all three nodes have been hit the boss is crippled (`cripple`) and the nodes stay up.

The script suggests a node can only be hit once: its damage handler is not re-armed when it
comes back down. Whether that is intended isn't clear.

When the boss dies, its kill thread `cinematicBossDeath` completes `DestroyBoss`, swaps in a
dead-boss model, and plays a closing scene in which Voyager finally beams Munro out. The skip
thread then spawns a `trigger_changelevel` to `m2l0-sfa` and fires it.

If the player dies, `deathPlayer` stops the comm dialogue and plays the mission's assimilation
scene (`m1_playerDeathCinematic`).

## Characters

| Character | TIKI | Role |
|---|---|---|
| Advanced Borg drone (`borgboss`) | `char/borg_boss.tik` | The boss; starts below the arena at (63, 71, -352) on `lift_boss` |
| `borgBoss_Dead` | `models/char/borg_boss.tik` | Hidden; posed for the death scene |
| Munro (`cinematic_munro`) | `char/hazardteam_munro-voyager.tik` | Stand-in for the player in the scenes |
| Tuvok | `char/starfleet_tuvok.tik` | Voice over the comm |
| `munro_assimilate` and three drones | `char/hazardteam_munro-assimilate.tik`, `char/borg_drone-male4.tik`, `-male3`, `-female` | Death scene, in a separate room at about (4040, -1890, -4136) |

The script sets the player's model to `models/char/munro_voyager.tik`.

## Enemies

The boss, plus up to four drones per `borgspawn` call. All eight spawners name TIKIs that are
not in the game's pak files: `char\borg_drone-male-claw.tik`, `-female-claw`,
`-male-clamphand` and `-female-clamphand`. What the original game does with them is not known.

## Exits, gates and secrets

| What | Where | Notes |
|---|---|---|
| Start | `info_player_start` at (64, -512, 8) | Same spot as `faceoff_player_node`, where the stand-in Munro walks to |
| Exit | Script, `cinematicBossDeath_Skipthread` | To `m2l0-sfa` |
| Hazards | Three `trigger_hurt` volumes, one under each node | `spawnflags` 8 |
| Terminals | Two health at (981, 613, 47) and (981, 539, 47); two energy at (-852, 613, 49) and (-852, 539, 49) | |
| Secrets | None | No `trigger_secret` or collectible in the entity lump |

The script also has `health_station1` and `ammo_station1` handlers, but no entities by those
names exist; the terminals above are separate terminal entities.

## ArenaVM status

- December 2026, real game loop: the boss fights. Until then it stood still for the whole fight
  and died in about 13 s, for four reasons, all general and all fixed: characters began at stage
  0 instead of 1, so its machine never chose a package; `goToStage` from a level script was
  ignored; `globalstate` blocks, which hold its jumps to stages 3 and 4, were dropped; and
  `havething`/`HAS_THING` weren't known. It now shoots, sweeps, blasts (80 damage) and punches,
  the scene between stages plays, in stage 3 it jumps between `teleport1` to `teleport4`, and it
  jumps beside the player to begin stage 4. The route fires in bursts and keeps moving: five of
  six seeds won (25 December 2026), losing 25 to 65 health. It stays on the middle walkway, x -90 to 200, as
  the pools either side of it hurt (`trigger_hurt`, 2 damage five times a second). Standing still to shoot, the player died in
  most tries. No drones come in stage 3, for want of their models (above). Which side of the player
  it appears on is assumed. The disabled and crippled states haven't been played.
- December 2026: in the scenes between stages the camera filmed the empty arena, and the boss was
  put at the map's origin, because the script's vector changes were lost (see
  [KNOWN_ISSUES.md](../KNOWN_ISSUES.md)). He is now moved to within 288 units of the arena's centre,
  drawn 1.4 times as large, and the camera closes in on his face, as the script says; checked in
  captured frames. Six of six seeds still win, losing 0 to 45 health.
- November 2026 (before the above), real game loop (`ARENAVM_AIM=1`, `scripts/drives/ef2/m1l3-borg_boss.drive`): after
  the opening scene, about 120 shots of the i-mod kill the boss in 15 s; the nodes and panels
  are never needed, the closing scene plays and the level changes to `m2l0-sfa`. The boss's
  adaptive armour (modelled since December 2026) never learns the i-mod, and its i-mod
  resistance is commented out, so nothing slows the i-mod down. The route still finishes.
- November 2026: the opening scene stalled because a turn to an angle past 180 (`turntoangle
  280`) never counted as finished; fixed. The staged check now runs the scene, shows and
  completes `DestroyBoss`, and ends to `m2l0-sfa` at 127 s. The bullets below are from before.
- `--arena-visit-check m1l3-borg_boss` (staged, not a play-through): stopped at 45 s with no
  triggers left and 4 threads waiting: the three node damage waits and `cinematicintro`, which is
  waiting on entity 9, the stand-in Munro. The script trace shows him walk to the faceoff point
  (64, -515) and stand idle. The next wait in the scene is `waitfor` after
  `turntoangle( 280 )` (script line 1739), so ArenaVM appears not to report a finished
  `turntoangle` to `waitfor`. Because the scene never ends, the objective is not shown and the
  boss's AI is never switched on.
- The tricorder panels are solved by holding the use key.

## Sources

Read from the player's own data: the map's entities (read from the BSP's entity lump), the level
script, the boss's TIKI (`models/char/borg_boss.tik`, `models/aidata/Borg/borgboss_aidata.tik`)
and state machines (`ai/BrgBos/`), `global/objectiveslist.txt`, and the dialogue under
`loc/Eng/dialog/`. No dialogue or script bodies are copied here.
