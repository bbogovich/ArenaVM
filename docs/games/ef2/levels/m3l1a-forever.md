# USS Dallas 1a: gravity and the airlock (`m3l1a-forever`)

| | |
|---|---|
| Part of | Mission 3, USS Dallas, map 1 of 3 (`m3l1a`, `m3l1b`, `m3l2`) |
| Reached from | [`ent-deck1_bridge`](ent-deck1_bridge.md), end of Enterprise visit 1 (`maps/igm1/ent-deck1_bridge-mission1.scr` spawns the change of level) |
| Leads to | [`m3l1b-forever`](m3l1b-forever.md), by script (`ChangeLevel`) |
| Script | `maps/m3l1a-forever.scr`, with `maps/igm_common/ent_cin_igm247.scr` and the shared `global_*` scripts |
| ArenaVM status | Reached in the real loop from Enterprise visit 1 (November 2026); the opening scenes skip, the drive stops at the cargo bay's door panel, behind crates. |

## What happens

The level opens with the shared Enterprise approach scene (`Intro2` from `ent_cin_igm247.scr`,
which shows the mission 3 stardate and the damaged Dallas), then the team beams into a cargo bay of
the derelict Dallas (`cinematicIntro`). The player wears the EVA suit model
(`models/char/munro_evosuit.tik`) and world gravity is set low (`physicsvar gravity 200`).
`ExploreShip` is shown when the intro ends.

Order of play, from the script and the trigger wiring:

1. **Cargo bay door.** Franklin finds the cargo bay door dead (`sequenceCargoBayDoorLocked`). This
   shows `RestoreGravity` and `ReroutePower`. The door panel `CargoBayDoor1Button` is a tricorder
   routing puzzle; solving it (`CargoBayDoor1Button_Solved`) completes `ReroutePower` and makes
   the doorway trigger usable.
2. **Leaving the bay.** `CargoBayExit` plays a decompression effect with a body drifting past and
   sets the team to follow.
3. **Airlock locked.** At the shuttle-bay airlock (`AirLockDoorLockedSequence`) `UnlockDoors` is
   shown. The player goes on alone through Jefferies tubes (`EnterJTubesSequence`); the team waits
   and the cargo bay door is locked behind.
4. **Gravity unit.** A wall switch (`gravityUnit_ExposeSwitch`) slides the gravity unit out and
   activates the routing puzzle `GravityUnitButton`. Solving it runs
   `gravityUnit_ActivateFunction`: gravity returns, floating barrels and a body fall in a short
   skippable scene, `RestoreGravity` completes, and the broken-turbolift call trigger is enabled.
5. **Broken turbolift.** `triggerElevator_Call` drops the stuck car to a middle position
   (`elevatorFall_MiddlePosition`). `elevatorFall_EndingPosition`, which would drop it the rest of
   the way, is never called.
6. **Shuttle bay door.** The puzzle `ShuttleBayDoor1Button` (solved thread `AirLockDoorButton_Used`)
   unlocks and opens the airlock, warps the three teammates to it, completes `UnlockDoors` and arms
   the airlock call volume.
7. **Exit.** `AirLockCallVolume` requires Chell, Jurot and Franklin inside. When all three are in,
   `AirLockClose` shuts and locks the airlock and makes `exitTrigger` and the use trigger
   `endLevelTrigger` live. Using it runs `ChangeLevel`.

`ChangeLevel` also stores each teammate's position and facing in `game.save*` variables and sets
`game.savedTeamPos`, which `m3l1b` reads to put the team where they stood.

## Characters

| Character | TIKI | Role |
|---|---|---|
| Chell, Jurot, Franklin | `char/hazardteam_evosuit-*.tik` | Teammates, immortal on this map, with mission 3 context dialogue |
| Munro (stand-in) | `char/hazardteam_evosuit-munro.tik` | Intro scene only, removed after |
| FakeMunro | same model | Hidden stand-in used for one dialogue line |
| `scare_lurker1`, `scare_lurker2` | `char/alien-type1a-lurker.tik` / script model | Brief scare appearances, removed afterwards |

No fights are scripted on this map.

## Exits, gates and secrets

| What | Where | Notes |
|---|---|---|
| Exit | `endLevelTrigger` (use) at (-306, 1402, 68), thread `ChangeLevel` | Not usable until the team is inside the airlock call volume |
| Gate | `AirLockCallVolume` at (-360, 1168, 68) | Needs all three teammates inside |
| Puzzles | `CargoBayDoor1Button`, `GravityUnitButton`, `ShuttleBayDoor1Button` | All tricorder routing puzzles (`global_tricorderRoute.scr`) |
| Secret | `trigger_secret` at (-368, -8, 68) | Inside a shuttle opened by `shuttle_secret` (use trigger at (-368, 328, 52)); golden starship `gs_rom-warbird` is moved in |
| Secret | `secretStarshipTrigger` at (-908, 1264, 440) | Enabled by `wallsecret_open`, which also opens a wall panel and unlocks a tube door; golden starship `gs_constitution` |
| Secret | `trigger_secret` at (1230, -188, 336) | Behind a wall that breaks when shot (`CargoBay1Secret_explode`); `secret_goldenstarship_akira` at (1228, -244, 252) |

## ArenaVM status

- November 2026, real game loop, arriving from the bridge at the end of the visit 1 drive (so
  with the visit's game variables; that run's automatic save on arrival was used with
  `ARENAVM_LOAD`): both opening scenes skip, `ExploreShip`, `RestoreGravity` and `ReroutePower`
  show, and the team follows. No drive past the cargo bay yet: the door panel
  `CargoBayDoor1Button` (1048, 1228, 64) sits in a pocket in the bay's north-east corner walled
  in by crates. The 24-unit gap between the crates and the north wall is too narrow, and a
  climb up the crate stack from the south (1136, 770) to (1136, 801) stops against a tall crate
  at y 828. In low gravity (`physicsvar gravity 200`) a jump rises about 180 units, so the way in
  is probably over the crate tops; `--arena-floor-map` with a high `ztop` shows a surface near
  z 288 over the whole east side, which hides the crate tops. Not an engine fault found so far.
- `--arena-visit-check m3l1a-forever` (a staged check that moves the player from trigger to
  trigger, not a play-through) stopped at 45 s with 29 triggers left and 27 threads waiting. The
  player was frozen for all 45 s: the Enterprise approach runs about 20 s and the level's own intro
  holds 44 s of fixed waits plus dialogue, so the check's 45 s idle limit ran out before
  `ExploreShip` was shown. This is a limit of the check, not evidence of a stall.
- The 90 s traced script check shows the teammates reaching their post-intro positions at about
  65 s.
- Not checked: the three routing puzzles (ArenaVM solves puzzles by holding use; the routing
  minigame itself does not run) and the airlock call volume, which uses `requiredentity`, a
  command the script check lists as not implemented.

## Sources

Read from the player's own data: the level script and its includes, the map's entity lump (read
from the BSP), and the objective and dialogue text under `loc/eng/`. No dialogue or script bodies
are copied here.
