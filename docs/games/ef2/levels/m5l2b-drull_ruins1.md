# Idryll ruins 2b: the biofactory (`m5l2b-drull_ruins1`)

| | |
|---|---|
| Part of | Mission 5, Idryll ruins, map 4 of the route (`m5l1a`, `m5l1b`, `m5l2a`, **`m5l2b`**, `m5l2a` again, `m5l2c`) |
| Reached from | [`m5l2a-drull_ruins1`](m5l2a-drull_ruins1.md), first visit, east exit (arrives at `m5l2a-to-m5l2b`) |
| Leads to | [`m5l2a-drull_ruins1`](m5l2a-drull_ruins1.md), by script (`levelTransition`), spawn spot `m5l2b-to-m5l2a` |
| Script | `maps/m5l2b-drull_ruins1.scr` and the shared `global_*` scripts |
| ArenaVM status | Script runs. Not played through. The visit check was held by the opening scene for its whole 45 s. |

## What happens

An alien biofactory full of moving machinery: lift arms, canister and pod conveyors
(`biofactoryLiftArm*`, `biofactoryConveyor2_move`, `biofactoryPodConveyor1_move`), which
`playerNotInRoomThreadOn/Off` pause in rooms the player is not in. `DestroyTurrets` and
`SealGasVents` are shown and completed at start; `FindScientists` stays open.

1. **Tripwires.** Entering the first hall (`tripwiresKillAliens`) plays the `m5l2-bioscan`
   cinematic, in which lurkers walk into a tripwire field and die. Its end shows
   `DeactivateTripWires` and marks the button. Tripwire groups switch their damage on and off as
   the player enters and leaves volumes (`startGroup2..4`, `stopGroup2..4`); floor panels can be shot
   open (`tripwireFloorPanel*_explode`).
2. **Team trapped.** Using the tripwire button (`tripwiresTrapTeam`) completes
   `DeactivateTripWires` but traps the team behind a second set of wires; two lurkers spawn,
   `ReuniteWithTeam` is shown, and the teammates leave the map (Kourban and Telsia are removed,
   Chell hidden). From here the player is alone.
3. **Turrets and side rooms.** Five turrets activate as the player passes (`biofactoryTurret1..5Activate`).
   A side-room console (`useConsoleSideRoom1`) moves pods along a conveyor.
4. **Gas trap.** In the launch room a force field closes and gas fills the area
   (`biofactoryGasTrap1`). The tricorder puzzle `biofactoryGasTrap1_button1` (a `tri_mod`
   minigame, 5 s hold) raises four gas towers out of the floor
   (`biofactoryGasTrap1_raiseTowers`). The towers' vents are then welded shut as in `m5l2a`; when
   all four report finished (`sequenceGasChamber1GasMonitor`) the gas, hurt volume and field are
   removed and the towers sink back.
5. **Final room.** `endTripwireGroup` (use once) shuts down all the tripwires. The console
   `useConsoleFinalRoom` sets `game.statusM5L2CUnlocked` to 1, unlocks the launch-room exit door
   `launchroomExitDoor1`, stops turrets 5 and 6, and releases a last group of aliens.
6. **Exit.** Past that door, `levelTransition` (a `trigger_once` at (1024, 5616, 164)) changes level
   back to `m5l2a-drull_ruins1` at spawn spot `m5l2b-to-m5l2a`.

The console in step 5 is the gate for the rest of the mission: it is what makes `m5l2a` run its
second-visit set-up and open the way to `m5l2c`. See
[`m5l2a-drull_ruins1`](m5l2a-drull_ruins1.md#branches).

## Characters

| Character | TIKI | Role |
|---|---|---|
| Kourban, Telsia, Chell | `char/hazardteam_*.tik` | Away team until the tripwire trap |
| `fakemunro` | `char/hazardteam_munro.tik` | Scene stand-in |

## Enemies

Lurkers, mostly spawned by script (`globalBioFactorySpawn`), and five or six turrets.

## Exits, gates and secrets

| What | Where | Notes |
|---|---|---|
| Exit | `levelTransition` at (1024, 5616, 164) | Behind `launchroomExitDoor1`, locked until `useConsoleFinalRoom`; a `trigger_exit` is at (1232, 5776, 128) |
| Gate | `useConsoleFinalRoom` (use once) at (3456, 8536, 66) | Sets `game.statusM5L2CUnlocked` |
| Secrets | `trigger_secret` at (9472, -64, 64), (3784, 8440, 880), (9952, 800, 32), (11616, 1352, 324), (6144, 5156, 336), (11752, 192, 1600), (11036, 352, 224) | Golden starships `gs_akira` (two), `gs_idrull-capship` and `gs_constitution` stand by four of them |
| Secret | `trigger_secret` at (7200, 5280, -228), thread `secretLurkerRunts` | Spawns a group of small lurkers |
| Secret | Skeet shoot (`secretSkeet`) | Starts when the side-room console has been used nine times; launches lurkers to shoot |
| Secret | `secretWeakWall1`, `secretWeakHatch1` | Break when shot |

## ArenaVM status

- `--arena-visit-check m5l2b-drull_ruins1` (staged, not a play-through) walked into
  `tripwiresKillAliens` at 0.1 s, showed and completed the two carried objectives, and was then
  frozen by the `m5l2-bioscan` cinematic until the check stopped at 45 s with 20 triggers left and
  126 threads waiting (mostly weld and bridge-blink helpers). `DeactivateTripWires` was not shown,
  so the cinematic's end thread had not run by then.
- `useConsoleFinalRoom` sets a `game.*` variable that ArenaVM does not carry to the next level, and
  ArenaVM ignores the spawn spot; see [`m5l2a-drull_ruins1`](m5l2a-drull_ruins1.md#arenavm-status).

## Sources

Read from the player's own data: the level script, the map's entity lump (read from the BSP), and
the objective and dialogue text under `loc/eng/`. No dialogue or script bodies are copied here.
