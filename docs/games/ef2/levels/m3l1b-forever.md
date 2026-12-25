# USS Dallas 1b: engineering and the turbolift (`m3l1b-forever`)

| | |
|---|---|
| Part of | Mission 3, USS Dallas, map 2 of 3 (`m3l1a`, `m3l1b`, `m3l2`) |
| Reached from | [`m3l1a-forever`](m3l1a-forever.md), by script |
| Leads to | [`m3l2-forever`](m3l2-forever.md), by script (`enterTurbolift`) |
| Script | `maps/m3l1b-forever.scr` and the shared `global_*` scripts |
| ArenaVM status | Played to its exit in the real loop (November 2026), `scripts/drives/ef2/m3l1b-forever.drive` |

## What happens

`restoreTeamPositions` places the team where `m3l1a` left them, if `game.savedTeamPos` is set.
`RestorePower` is shown at start, pointing at the engineering panel.

1. **Corridors.** A run of scare and ambush sequences as the team heads for engineering: the first
   lurkers (`firstEncounter1..3`), a body dragged into a hole (`sequenceBodyDrag`), an alien
   lashing out from a hole (`deadHole1_thread`), a hallway that explodes and forces another route
   (`brokenhall1_explode1`), and blips on the scanner in the observation lounge
   (`sequenceLoungeAlienSpoof`), where a structural-integrity door can be shot open.
2. **Into the tubes.** The team stops at a Jefferies tube (`sequenceEnterJeffriesTubes`); the
   player goes through alone, past a lurker that flees down the tube (`alienJtube_sequence`).
3. **Engineering.** Outside engineering the team is attacked behind a door
   (`dialogTeamUnderAttack` and `sequenceTeamUnderAttack`); the two attackers are immortal for now.
   The player reaches the engineering console `panelEngineering`, a tricorder routing puzzle.
   Solving it (`engineeringRestorePower`) restores power, completes `RestorePower`, opens the west
   door and makes the two attackers killable.
4. **Picard.** When both attackers die (`checkTeamUnderAttackAliensKilled`), a scene in
   engineering (`sequenceEngineering`) includes a call with Picard. Its end shows `RetrieveLogs`,
   warps the player to (256, 4032, 1), and unlocks the way on.
5. **Turbolift power.** At the dead turbolift (`dialogTurbolift`) `TurboliftPower` is shown and the
   player again goes alone through a tube. A switch (`switchExposeSubsystem`) exposes the
   routing puzzle `TurboliftUnitButton`; solving it (`sequenceSubsystemOn`) completes
   `TurboliftPower`, unlocks and opens the turbolift and arms the exit.
6. **Exit.** Using `turboliftSwitch` runs `enterTurbolift`: a short ride scene, then a change of
   level to `m3l2-forever`.

## Characters

| Character | TIKI | Role |
|---|---|---|
| Chell, Jurot, Franklin | `char/hazardteam_evosuit-*.tik` | Teammates, immortal on this map |
| Munro (stand-in) | `char/hazardteam_evosuit-munro.tik` | Scene stand-in |
| Picard | `char/starfleet_picard.tik` | In the engineering scene only |

## Enemies

| Who | How | Notes |
|---|---|---|
| Lurkers (`char/alien-type1a-lurker.tik`) | Placed (`sequenceUnderFloor_alien1..5`, `alienJTube_alien1`, `sequenceHallwayAlien1_alien1`) and spawned by `func_spawn` in the encounter scripts | The two engineering attackers (`alien1TeamUnderAttack`, `alien2TeamUnderAttack`) use `ai/Lurk/MS_Aln_Lurk.st` |

## Exits, gates and secrets

| What | Where | Notes |
|---|---|---|
| Exit | `turboliftSwitch` (use once) at (1268, 4561, 69), thread `enterTurbolift` | Usable only after `sequenceSubsystemOn`. A `trigger_exit` (`exittrigger`) at (1284, 4656, 68) is armed at the same time |
| Puzzles | `panelEngineering` at (128, 3720, 48), `TurboliftUnitButton` at (1340, 4188, -192) | Tricorder routing puzzles |
| Secret | `trigger_secret` at (400, 2744, 41) | Behind `secretDoor`, a structural-integrity door that breaks when shot (`secretDoorExplode`); `gs_excelsior1` at (384, 2764, 0) |
| Secret | `trigger_secret` at (-460, 3044, 234) | `gs_intrepid` at (-472, 3036, 300) |
| Collectible | `secret_goldenstarship_ecentaur` at (136, 4772, 202) | No `trigger_secret` of its own |

## ArenaVM status

- November 2026, real game loop: `scripts/drives/ef2/m3l1b-forever.drive` (with `ARENAVM_AIM`)
  plays the level from the arrival at the end of `m3l1a` to the turbolift's change of level to
  `m3l2`, no teleports and no god mode, about 4 minutes of play. The route, which the script
  forces: the hall north of the start blows up behind the player and broken doors close both
  side corridors at y 2476, so the way is west through the observation lounge, out by its far
  door (shot open), along the north corridor to the Jefferies tube entrance, where the team
  waits; down the tube's ladder, east and south under the deck to the observation room by
  engineering; round the east side through the east lounge to engineering's east door (two
  aliens on the way); the console, the two attackers at the west door, the Picard scene
  (skipped); then the turbolift corridor, the power unit below deck and the turbolift.
- The observation lounge's scare (`sequenceLoungeAlienSpoof`) arms its far door about 30 s
  after the player crosses its trigger, so the drive waits there. Why it takes that long was not
  found (observed, not explained).
- Team positions from `m3l1a` are kept in `game.*` variables, which ArenaVM carries across a
  change of level; that the team starts where it stood was not checked.
- `--arena-visit-check m3l1b-forever` (staged, not a play-through) showed `RestorePower` at start,
  walked into 58 triggers in order, and stopped at 114 s with 58 triggers left and 10 threads
  waiting (door-button helpers, two banging broken doors and a sound pan). `RestorePower` never
  completed: the engineering console is a puzzle object, not a trigger, and the check did not solve
  it, so nothing after it ran.
- The 90 s traced script check reported no commands aimed at absent entities.

## Sources

Read from the player's own data: the level script, the map's entity lump (read from the BSP), and
the objective and dialogue text under `loc/eng/`. No dialogue or script bodies are copied here.
