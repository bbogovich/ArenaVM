# USS Dallas 2: the bridge and the transporter room (`m3l2-forever`)

| | |
|---|---|
| Part of | Mission 3, USS Dallas, map 3 of 3 (`m3l1a`, `m3l1b`, `m3l2`) |
| Reached from | [`m3l1b-forever`](m3l1b-forever.md), by script |
| Leads to | [`ent-deck1_bridge`](ent-deck1_bridge.md), by script; sets `game.globalMissionEnterprise` to 2 |
| Script | `maps/m3l2-forever.scr`, with `maps/m3/m3l2_dialog.scr` and the shared `global_*` scripts |
| ArenaVM status | Script runs. Not played through. The visit check reached the bridge trigger and then stalled; `RetrieveLogs` never completed. |

## What happens

`RetrieveLogs` (from `m3l1b`) is shown at start.

1. **Franklin.** Franklin leads the way toward the bridge (`franklinAttack`). When the player
   catches up (`franklinAttackWait`), he is removed from the roster and a scene
   (`franklin_attack`, a `.cin` cinematic) shows him killed by the aliens. The hallway then blows
   open and aliens attack (`franklinAttackAftermath`).
2. **To the bridge.** Hallway and Jefferies tube sections with ambushes (`sequenceAlienAttack1_1`,
   alien groups 2 to 7) and exploding panels. Force fields block one hallway; their button is
   handled in `brokehall1_fields_button1_wait`.
3. **The bridge.** `onTheBridge` unlocks the bridge door and runs `cinematicBridge`, a long scene
   in which the captain's log is played on the viewscreen (`viewscreen_galloway`; a `galloway`
   captain model is spawned at level start for the scene). Its end completes `RetrieveLogs`, shows `RescueCrew`, and Chell stays behind on the
   bridge. A separate dead-captain scene (`cinematicDeadCaptain`) returns on its first line, so it
   never plays.
4. **Transporter room.** Using `TransporterRoomButton` plays `m3l2-trans`: survivors of the Dallas,
   including Telsia, are beamed aboard. Its end runs `BridgeRescueSequence`.
5. **Back to Chell.** `RescueCrew` completes and `RescueChell` is shown. A 180 s timer starts
   (`bridgeRescueSequenceTimerCount`, shown on a HUD gauge) and alien groups are released along
   the route back. If time runs out, a scene shows Chell overrun and the mission fails
   (`ChellKilled`).
6. **Exit.** Reaching the bridge again (`temp_levelend`, two triggers) runs
   `cinematicBridgeRescueCompleted`: the timer stops, lurkers are removed, `RescueChell` completes
   and a closing scene (`m3l2-chell`) plays. Its end changes level to `ent-deck1_bridge` and sets
   the mission number to 2.

`BridgeRescueAlien_Killed`, which would end the rescue after 11 kills, is not wired to anything;
the level ends by reaching the bridge.

## Characters

| Character | TIKI | Role |
|---|---|---|
| Chell, Jurot | `char/hazardteam_evosuit-*.tik` | Teammates, health 9999 |
| Franklin | `char/hazardteam_evosuit-franklin.tik` | Leads the way, then dies in a scene |
| Telsia | `char/hazardteam_sf-telsia.tik` | Rescued in the transporter room |
| Dallas crew | `char/starfleet_katarina.tik` (`ForeverEngineer`), `char/starfleet_crew-male2.tik` (model changed to the Dallas variant), `char/starfleet_crew-female.tik` | Rescued in the transporter room |
| Picard | `char/starfleet_picard.tik` | Closing scene |

## Enemies

Lurkers (`char/alien-type1a-lurker.tik`), mostly spawned in groups by triggers named
`triggerAlienGroup*`. The `_ab` groups are only enabled for the run back to Chell.

## Exits, gates and secrets

| What | Where | Notes |
|---|---|---|
| Exit | `temp_levelend` at (-1384, 3828, 64) and (-1096, 4260, 64), thread `cinematicBridgeRescueCompleted` | Enabled by `BridgeRescueSequence` |
| Fail | Chell timer, 180 s | `missionfailed( "ChellKilled" )` |
| Secret | `trigger_secret` at (-2140, 3356, -176) | Reached through `secret_jtube_door`, which unlocks once all three `inaccessible_sound_secret*` use triggers have been used (`doInaccessibleSecret`); `gs_nebula` nearby |
| Secret | `transporterSecretTrigger` (entry/exit volume) at (-1240, 1204, 72) | Standing in it over 5 s makes the `gs_sovereign` ship fly along a path |
| Collectible | `secretShipGalaxy` | Moved to one of two tube spots by whichever of `soundAlienSounds2` or `soundAlienSounds3` fires first |
| Secret | `secret_strew` (use once) at (-1096, 4703, 84) | Starts disabled; nothing found in the script enables it |

## ArenaVM status

- `--arena-visit-check m3l2-forever` (staged, not a play-through) showed `RetrieveLogs`, walked
  into the Franklin trigger and 30 more, reached `onTheBridge` at 39 s, then stopped at 86 s with
  74 triggers left and 16 threads waiting. The eight listed were door-button helpers, so the thread
  holding the bridge scene isn't named; `RetrieveLogs` did not complete.
- The 90 s traced script check reported 9 commands aimed at absent entities.

## Sources

Read from the player's own data: the level script and its includes, the map's entity lump (read
from the BSP), and the objective and dialogue text under `loc/eng/`. No dialogue or script bodies
are copied here.
