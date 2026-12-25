# USS Dallas 1a: gravity and the airlock (`m3l1a-forever`)

| | |
|---|---|
| Part of | Mission 3, USS Dallas, map 1 of 3 (`m3l1a`, `m3l1b`, `m3l2`) |
| Reached from | [`ent-deck1_bridge`](ent-deck1_bridge.md), end of Enterprise visit 1 (`maps/igm1/ent-deck1_bridge-mission1.scr` spawns the change of level) |
| Leads to | [`m3l1b-forever`](m3l1b-forever.md), by script (`ChangeLevel`) |
| Script | `maps/m3l1a-forever.scr`, with `maps/igm_common/ent_cin_igm247.scr` and the shared `global_*` scripts |
| ArenaVM status | Played to its exit in the real loop (November 2026), `scripts/drives/ef2/m3l1a-forever.drive` |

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

- November 2026, real game loop: `scripts/drives/ef2/m3l1a-forever.drive` plays the level from the
  arrival at the end of Enterprise visit 1 (the visit chain's automatic save on arrival, with
  `ARENAVM_LOAD`) to its exit into `m3l1b`, no teleports, about 5 minutes of play. The route:
  - The cargo bay door panel's pocket is reached over the diagonal crate stack, climbed from the
    west at (740, 1150) and walked along its top (about z 130), not from the south, where a
    crate wall about 250 high stands.
  - The Jefferies tube doors here are manual: use the cover, then pull the lever three times.
  - The turbolift shaft is crossed in one low-gravity jump from the south room's floor to the
    north ledge (z 192). This needed `physicsvar gravity` (fixed November 2026: it was an
    unknown command, so gravity stayed 800 and the jump was impossible).
  - The gravity chamber's floor is reached by its ladder; its wall switch, then the unit's puzzle.
  - On the way back the call trigger by the north door drops the broken turbolift; its roof is
    the way to the shaft's ladder, climbed at its west end (x -2755; at x -2724 pipes stop the
    climb at z 190) to the upper deck and the level 2 door.
  - The catwalk tubes lead to the airlock's ladder; the shuttle bay door panel is used from
    inside the airlock. The team came in only once the airlock doors stayed open (their
    spawnflag 32) and the invisible airlock clip started not solid (its `notsolid` map key)
    (both fixed November 2026).
- `--arena-visit-check m3l1a-forever` (a staged check that moves the player from trigger to
  trigger, not a play-through) stopped at 45 s with 29 triggers left and 27 threads waiting. The
  player was frozen for all 45 s: the Enterprise approach runs about 20 s and the level's own intro
  holds 44 s of fixed waits plus dialogue, so the check's 45 s idle limit ran out before
  `ExploreShip` was shown. This is a limit of the check, not evidence of a stall.
- The 90 s traced script check shows the teammates reaching their post-intro positions at about
  65 s.
- The three routing puzzles are solved by holding Use (the routing minigame itself does not run).

## Sources

Read from the player's own data: the level script and its includes, the map's entity lump (read
from the BSP), and the objective and dialogue text under `loc/eng/`. No dialogue or script bodies
are copied here.
