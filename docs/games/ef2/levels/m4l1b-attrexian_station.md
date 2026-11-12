# Attrexian station 1b: control room and command core (`m4l1b-attrexian_station`)

| | |
|---|---|
| Part of | Mission 4, Attrexian station, map 2 of 3 (`m4l1a`, `m4l1b`, `m4l2b`) |
| Reached from | [`m4l1a-attrexian_station`](m4l1a-attrexian_station.md), through its `trigger_changelevel` |
| Leads to | [`m4l2b-attrexian_station`](m4l2b-attrexian_station.md), by script (`end_level`) |
| Script | `maps/m4l1b-attrexian_station.scr`, with `maps/m4/m4l1b_dialog.scr` and the shared `global_*` scripts |
| ArenaVM status | Played in the real loop from the opening lift to the control room (November 2026); the pod launch is not yet reached. The visit check reached the command-core fight but did not finish it. |

## What happens

The level opens with the lift ride from `m4l1a` (`levelStartSequence`). `CommandCenter` and
`FindDallasCrew` are shown.

1. **Hallways.** A chewer chases an Attrexian down a hall (`hallway_seq01`), then two armed
   Attrexians chase a chewer (`hallway_seq02`).
2. **Control room.** A scene (`controlRoom_seq01_cinematic`) shows Attrexians who have trapped a
   basher in an escape pod. Afterwards one of them works a panel to lower a lift for the player
   (`controlRoom_seq02`), and a 35 s timer (`pod_launch_countdown`, HUD `m4l1b-podtimer`) shows
   `LaunchPod`.
3. **Pod launch.** Using `controlRoom_seq03_launchPod` in time launches the pod with the basher
   inside, completes `LaunchPod`, and the Attrexian opens a health and ammo room
   (`controlRoom_seq04`). If the timer runs out, `LaunchPod` fails and the basher (health 700)
   breaks out and attacks the two Attrexians (`controlRoom_seq03`). The mission continues either
   way.
4. **Command core.** `cinematic_commandCore` has Munro meet the station's officials. Its end
   completes `CommandCenter`, shows `HelpDefendStation` and starts `commandCore_seq01`: four alien
   wave groups attack the core. Official `commandOfficial01` has a boss health bar (250); if she
   dies, a scene plays and the mission fails (`cinematicDeath`).
5. **Rescue.** After the waves, the Hazard Team arrives (`commandCore_seq02`),
   `HelpDefendStation` completes and `cinematicEndRescue` plays a long scene with Chell, Chang and
   Jurot. If `game.attrexianWeaponFound` is not 1, Chell and Munro are handed Attrexian rifles in
   the scene. Its end runs `end_level`, which changes level to `m4l2b-attrexian_station`.

The script does not gate the command core on the control room; the trigger for the command-core
scene is never disabled. Because the command-core defence leads straight to the level end, the
intended route appears to be control room first.

`FindDallasCrew` is shown here but never completed; `m4l2b` completes it.

## Characters

| Character | TIKI | Role |
|---|---|---|
| Command officials | `char/attrexian_command-female.tik`, `char/attrexian-m4-noweapon-colonist-m*.tik` (`commandOfficial01..03`) | Officials in the core; 01 must survive |
| Control-room Attrexians | `controlRoom_seq02_attrexian`, `controlRoom_seq02_attrexian2` | Run the lift and pod |
| Hallway Attrexians | `hallway_seq01_attrexian`, `chaser1`, `chaser2` | Hallway scenes |
| Chell, Chang, Jurot | `char/hazardteam_*.tik` | Arrive at the end |
| Munro, Picard (stand-ins) | `char/hazardteam_munro.tik`, `char/starfleet_picard.tik` | Scene stand-ins |

## Enemies

Lurkers and chewers, and one basher (`controlRoomPodBasher`) if the pod is not launched in time.
Command-core waves use `globalSpawnWave_Start` groups `commandCoreGroupOne..Four`.

## Exits, gates and secrets

| What | Where | Notes |
|---|---|---|
| Exit | Script thread `end_level` | After the closing rescue scene |
| Timer | Pod launch, 35 s | Failing it releases the basher, does not fail the mission |
| Fail | `commandOfficial01` killed | `cinematicDeath`, then `missionFailed` |
| Secrets | None placed | No `trigger_secret` or golden starship in the entity lump |

## ArenaVM status

- `--arena-visit-check m4l1b-attrexian_station` (staged, not a play-through) took the
  command-core trigger first, because it was nearest: the scene ran, `CommandCenter` completed at
  44 s and `HelpDefendStation` was shown. It then went to the control room: `LaunchPod` was shown
  at 94 s, the check walked through the launch use trigger at 97 s, but the launch thread did not
  run, and at 129 s `LaunchPod` failed on the timer. Whether that is the check's use timing (it
  presses use once every 2 s and stays 1 s per trigger) or an engine gap was not established. It
  stopped at 174 s with 15 triggers left; the waiting threads were spawn waves and light
  blinkers, and `HelpDefendStation` was not completed.

- November 2026, real game loop from a save made on the opening lift (`ARENAVM_AIM=1`, no
  teleports, not yet a drive in `scripts/drives/`): the save had kept the player mid-ride over an
  empty shaft (fixed: a rider is saved where its platform is going). From the top the hallways
  play through, past both hallway scenes, to the control room (route by
  `--arena-route-check`; the doorway into the control room's corridor is only about 64 wide at
  (7078, 3066), so a route through (7105, 3069) wedges on its jamb). The control-room scene
  plays and `LaunchPod` shows at 84 s. Not established yet: how the player reaches the pod
  launch trigger (`controlRoom_seq03_launchPod`, (8044, 3744, 2420), on the upper level). The
  lift `controlRoomLift` (top at about z 2184, 72 above the control-room floor) was not climbed
  onto from (7584, 3569), and its use trigger was not reached; the 35 s timer ran out. Next:
  look at it with captures and `ARENAVM_TRACE_FEET` while `lift_activate` lowers it.

## Sources

Read from the player's own data: the level script and its includes, the map's entity lump (read
from the BSP), and the objective and dialogue text under `loc/eng/`. No dialogue or script bodies
are copied here.
