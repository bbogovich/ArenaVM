# Drull ruins: the leviathan pit (`m8l1b-drull_ruins2`)

| | |
|---|---|
| Part of | Mission 8 (Drull ruins), level 2 of 4. See [Mission 8](mission-08.md) |
| Reached from | [`m8l1a-drull_ruins2`](m8l1a-drull_ruins2.md), through that map's `trigger_changelevel` |
| Leads to | [`m8l2a-drull_ruins2`](m8l2a-drull_ruins2.md), after Munro is captured (`levelTransition`). The script also names [`ent-deck8`](ent-deck8.md), but that path cannot be reached in the shipped data (see Branches) |
| Script | `maps/m8l1b-drull_ruins2.scr`, with global scripts for loadout, tricorder puzzles, maths and accelerated movement |
| ArenaVM status | Plays from start to finish on the real game loop, by the recorded route `scripts/drives/ef2/m8l1b-drull_ruins2.drive`, with a player who can die (4 of 4 plays, 26 December 2026). Not played by hand. |

## What happens

The map continues in the rain from `m8l1a`. `setupWorld` loads `m8l1-drull_ruins2` again and shows
`FindEntrance` with the marker on the pit door (`pit_door1`). The player starts at the
`info_player_start` (232, -6272, -32), just behind `triggerCheckForEndingCinematic` (see Branches).

1. **Approach.** Idryll rebels hold the way in. Two triggers wake them: `changeRebelState1` takes
   a mortar (`idryll_mortar3`) out of turret mode, and `changeRebelState2` shows and wakes the
   soldiers, snipers and mortars. A stair trigger (`spawnStairWave`) spawns two more rebels.
2. **Bridge power.** The bridge (`bridge1`) is out of position. A power regulator
   (`puzzle_object` `bridgePower` at (3026, -3944, 98)) runs a two-wave tricorder modulation
   puzzle (`globalTricorderMod_Run`). Solving it (`bridgeSwitchOn`) enables the bridge switch
   (`bridgeSwitch`, a `trigger_use` at (488, -4885, -6)); using it moves the bridge out in two
   moves, 15 s and then 4 s. Before that, the switch's twin (`bridgeSwitchReject`) only runs an empty refusal thread.
3. **Mortars.** Triggers fire mortars at a bridge section (`mortarBridgeSequence`) and at a column
   (`mortarColumnSequence`, trigger `destroyBridge` at (0, 4236, 652)). Damage to the section drops
   it (`bridgeDestroy`); damage to the column collapses a bridge section (`bridgeCollapse`). The
   player takes no damage while the section falls; the script suggests the player is meant to
   ride it down toward the leviathan pit.
4. **Leviathans.** A trigger at (0, 4560, -898) runs `cutsceneLeviathan1`: a leviathan
   (`leviathan1`) wakes in the water. It gets a boss health bar. Its death runs
   `cutsceneLeviathan2`, which opens two doors and wakes `leviathan2` and `leviathan3`.
5. **Capture.** When both of the last two leviathans are dead (their group 1 death thread
   `cutsceneCaptureEnable`, and a kill counter in `leviathanKillThread_check`), the trigger `cutsceneCapture_trigger` at (0, 5708, -640) is enabled. Walking into it plays the
   armature cinematic `m8l1b_knockout`, in which Idryll rebels knock Munro out, and raises the pit
   door. The end thread runs `levelTransition`: `FindEntrance` is completed and the script changes
   level to `m8l2a-drull_ruins2`.

A Drull shuttle (`shuttleDoors1`) has a tricorder `puzzle_object` (`shuttlepuzzle` at
(3136, 1116, -16), 5 s with the tricorder); solving it opens the shuttle's doors. What is inside
was not checked.

## Branches

The script has two exits:

| Thread | Destination | When |
|---|---|---|
| `levelTransition` | `m8l2a-drull_ruins2` | End of the capture cinematic. This is the normal path |
| `cutsceneFinal` / `cutsceneFinal_SkipThread` | `ent-deck8`, setting `game.globalMissionEnterprise` to 6 | Only if `game.enable_m8l1a_cinematic` is 1 when the player enters `triggerCheckForEndingCinematic` at (232, -6240, 0). The scene shows Munro and Krindo running to a shuttle |

`checkForEndingCinematic` polls the flag every 0.05 s for 100 tries (about 5 s) and then removes
its trigger. Nothing in the shipped scripts sets the flag to 1: the only line that does is
commented out in `m8l2b-drull_ruins2.scr`'s `levelTransition`, next to a commented-out change of
level back to this map. `m8l2b` now ends with its own shuttle scene and changes level to
`ent-deck8` itself. So the `ent-deck8` exit here appears to be left over from an earlier plan in
which the mission returned to this map for its ending. It cannot be reached in normal play.

## Characters

| Character | TIKI | Role |
|---|---|---|
| Idryll rebels | `char/idryll-m8-rebel-gauntlet-shield-*.tik`, `char/idryll-m8-elite-gauntlet-shield-*.tik` | Enemies |
| Idryll gunners and mortar crews | `char/idryll-m8-rebel-gunner-*.tik`, `char/idryll-m8-rebel-mortar-m2.tik` | Snipers (`snipeenemy`) and mortars |
| Leviathans | `char/m8-drull_leviathan.tik` (`leviathan1..3`) | Boss-style fights in the pit |
| Drull rebel guards | `char_drull_rebel-elite-male` (`guard1..3`), hidden | Hidden at start; hidden again for the capture scene |
| Munro, Krindo | `cinematicMunro1`, `cinematicMunro2`, `cinematicKrindo` | Only used by the scenes; the ending scene that uses Krindo cannot be reached |

## Exits, gates and secrets

| What | Where | Notes |
|---|---|---|
| Start | `info_player_start` (232, -6272, -32) | `m8l1a`'s exit names no spawn spot |
| Exit | Script, `levelTransition` | Spawns a `trigger_changelevel` to `m8l2a-drull_ruins2` |
| Unreachable exit | Script, `cutsceneFinal_SkipThread` | To `ent-deck8`; see Branches |
| Bridge gate | `bridgePower` puzzle, then `bridgeSwitch` | Tricorder modulation puzzle |
| Capture gate | `cutsceneCapture_trigger` | Enabled only when the second and third leviathans are dead |
| Secret | `trigger_secret` at (2674, 4, 108) | Counts a secret area |
| Collectible | `secret_goldenstarship_Idryll` at (2668, -484, 68) | Golden starship |

## ArenaVM status

- **Played through** by the recorded route on 25 December 2026, with auto-aim and a player who can die. In the
  pit, each leviathan has 500 health; the Attrexian rifle takes 15 a hit. Once the last two are dead the
  staircases at both sides of the door (`staircase1`), which the script lowers as the level starts, come up again:
  they are the only way to the capture scene.
- `--arena-visit-check m8l1b-drull_ruins2` (staged: the player is moved from trigger to trigger;
  not a play-through): `FindEntrance` was shown, the rebel and mortar triggers ran, and
  `cutsceneLeviathan1` played at 12 s. The check then stopped at 69 s with 6 triggers left and 3
  threads waiting: the two damage waits for the bridge section and column, and a reject sound.
  The next step needs `leviathan1` to be killed, which the staged check does not do, so this is the
  expected stopping point rather than a script fault.
- The tricorder modulation puzzle does not run in ArenaVM; holding the use key on the puzzle solves
  it after its set time (see [ARENAVM.md](../../../../ARENAVM.md#known-gaps)).
- `--arena-script-check` with `ARENAVM_TRACE`: 39 characters and props, 21 with state machines.
  Commands not yet implemented here: `weather`, the AI package `idryll_m8_mortarhold`, and three
  `ai_off` calls.

## Sources

Read from the player's own data: the level script, the map's entity lump, the cinematic definition
`cins/m8l1b_knockout.cin`, and the objective list. No dialogue or script bodies are copied here.
