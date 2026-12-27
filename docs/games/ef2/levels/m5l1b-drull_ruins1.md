# Idryll ruins 1b: the ruined city and the queen bug (`m5l1b-drull_ruins1`)

| | |
|---|---|
| Part of | Mission 5, Idryll ruins, map 2 of 5 (`m5l1a`, `m5l1b`, `m5l2a`, `m5l2b`, back to `m5l2a`, `m5l2c`) |
| Reached from | [`m5l1a-drull_ruins1`](m5l1a-drull_ruins1.md), by script |
| Leads to | [`m5l2a-drull_ruins1`](m5l2a-drull_ruins1.md): the end-lift scene (`liftDown`) fires the `trigger_changelevel` `endLevelTrigger` |
| Script | `maps/m5l1b-drull_ruins1.scr` and the shared `global_*` scripts |
| ArenaVM status | Plays from start to exit and on to `m5l2a` with a player who can die, 7 of 8 (26 December 2026, `scripts/drives/ef2/m5l1b-drull_ruins1.drive`; the eighth ended up on top of something by the exit), its power puzzle solved for the player. |

## What happens

`ProceedToLifeforms` is shown and completed at once, and `FindScouting`, `EnterRuins` and
`FindScientists` are shown.

1. **Cave-in.** Just past the start a cave-in (`caveInThread`) drops rocks and a bug emerges; the
   team comments.
2. **City gate.** A fractured wall can be shot open (`wallFractureThread`), then the team talks
   about the city (`introDialog`). The main gate (`openMainGate`) opens on a switch; bugs burst
   from the ground around it.
3. **Restore power.** A door at the top of a stairwell (`cityStairsofEvil1_button1_use`) has no
   power, which shows `RestorePower`. The power panel `cityPowerRestore_button1` (a tricorder
   puzzle) completes it (`cityPowerRestored`), and the stair door then works.
4. **Traps.** Falling pillars block paths (`cityGiantPillarofDoom1_fall`, `cityPillarTrap1`), and a
   floor of cracking tiles gives way (`cityFloorTrap1`), with a warning from Chell first.
5. **Scouting party.** `cinematicScoutingParty` finds the missing scouts; its end completes
   `FindScouting`.
6. **Rooftop.** Chell opens a door while bugs drop on the team (`chellProtectDoor`,
   `chellProtectFromBugDrop`). A switch reveals a bridge that blinks into being piece by piece
   (`cityBridgeofDoom1_show`), and a second switch restores another (`cityBridgeRestore`).
7. **Queen.** In the queen area bugs ambush from holes near canisters. Opening the exit gate
   (`openExitGate`) starts the fight; the queen bug's kill thread (`queenBugIsDead`) bursts her
   cocoons and removes the blockade.
8. **Exit.** Using the lift (`liftDown`) plays a short scene, tries to complete `EnterRuins`, and
   fires `endLevelTrigger`.

Two slips in `liftDown`: it completes `"EnterRuins "` with a trailing space, which does not match
the objective name, and it calls `$scriptminro.solid()` for `scriptmunro`.

## Characters

| Character | TIKI | Role |
|---|---|---|
| Korban, Chell, Telsia | `char/hazardteam_kourban.tik`, `hazardteam_chell.tik`, `hazardteam_telsia.tik` | Away team |
| `scriptmunro` | Munro stand-in | End scene |

## Enemies

Bugs: small bugs from walls, ceilings and holes, male bugs from the ground
(`char/bug_male.tik`), and the queen (`char/bug_queen.tik`, `queenBug`, at (-1152, 14176, 64)).
Most are spawned through `func_spawn` chains (149 `func_spawn` entities).

## Exits, gates and secrets

| What | Where | Notes |
|---|---|---|
| Exit | `endLevelTrigger` (`trigger_changelevel`) at (-1520, 15992, 448), map `m5l2a-drull_ruins1` | Fired by `liftDown` (use once, at (-1244, 15872, 212)) |
| Gate | Exit gate (`openExitGate`) and the queen fight | The queen's death removes the blockade |
| Puzzle | `cityPowerRestore_button1` at (-3840, 9316, 112) | Tricorder puzzle |
| Secrets | `trigger_secret` at (-3448, 9568, 544), (-1336, 10536, 128), (-512, 9664, 1200), (208, 5512, 112) | Golden starships `gs_nebula`, `gs_intrepid`, `gs_galaxy`, `gs_excelsior1` beside them |
| Secret | `tileSecret` at (1088, 7232, 1408) | Under the cracking floor; `tileSecretBoxGo` breaks a box holding a second `gs_excelsior1` (`tileSecretShip`) |

## ArenaVM status

- December 2026: the way through. Shoot the weak wall by the start, climb the fallen blocks to the window over
  the gate, and drop into the city. Shoot the crate at the foot of the pillar at (-1280, 5952): it falls and
  breaks the wall to the power panel. Back up the stairs, over the solid squares of the falling floor, along to
  the button that opens the doors for the team. Kill eleven bugs at Chell's door, follow the bridge's pieces
  across as they appear, restore it, open the exit gate, and kill the queen.
- Fixed on that way: exploding crates, the queen being out of harm's reach, bugs stranded on ledges, and 10
  frames a second on the roofs (see `KNOWN_ISSUES.md`).
- Fixed (November 2026): a chain of targets that comes back to an entity already firing now stops
  there. `--arena-visit-check m5l1b-drull_ruins1` then runs through the cave-in, shows
  `RestorePower`, completes `FindScouting` at 80 s, and stops at 128 s with 35 triggers left and
  90 threads waiting. The notes below are from before the fix.
- `--arena-visit-check m5l1b-drull_ruins1` (staged, not a play-through) walked into
  `caveInSoundThread` at 0.1 s and the process then **aborted with a stack overflow**. It happened
  on both runs.
- The cause, from the entity lump: the cave-in trigger targets `t398`, which targets
  `caveInTrigger3`, and two of the three entities named `caveInTrigger3` are exploding crates
  (`enviro_drull2_crates_crate3-explode`) whose own `target` is `caveInTrigger3`. Firing that name
  fires those crates, which fire the name again. This was an unbounded trigger loop in ArenaVM's
  target firing (`World::fire` skipped only an entity targeting itself).
- The 90 s traced script check (which does not walk triggers) ran without crashing and reported
  20 commands aimed at absent entities.

## Sources

Read from the player's own data: the level script, the map's entity lump (read from the BSP), and
the objective and dialogue text under `loc/eng/`. No dialogue or script bodies are copied here.
