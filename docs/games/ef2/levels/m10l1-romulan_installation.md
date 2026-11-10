# Romulan installation: the outer base (`m10l1-romulan_installation`)

| | |
|---|---|
| Part of | Mission 10 (Romulan installation), level 1 of 3. See [Mission 10](mission-10.md) |
| Reached from | [`ent-deck8`](ent-deck8.md) during the seventh Enterprise visit: `maps/igm7/ent-deck8-mission7.scr` (`stevensonDialog7_10`) changes level here and sets `game.globalMissionEnterprise` to 8 |
| Leads to | [`m10l2a-romulan_installation`](m10l2a-romulan_installation.md), when the second exit door is used (`openSecondExitDoor`) |
| Script | `maps/m10l1-romulan_installation.scr`, with `maps/m10/m10_common.scr`, `m10_searchlight.scr`, `m10_doors.scr`, `m10l1_dialog.scr`, `maps/m11/m11_groupspawn.scr` and global scripts (tricorder puzzles, archetypes, sound panning) |
| ArenaVM status | Opening and the first stealth section run. Not played through; the staged check stopped during the long informant scene. |

## What happens

A stealth level in snow. Munro is disguised in a Romulan uniform; the player model in the scenes
is `hazardteam_munro-rom-uniform.tik`.

1. **Arrival.** `introCinematic` has a camera follow a three-part ship model
   (`entPart1..3`, apparently the Enterprise) along a path; the end thread beams the player in
   at the `info_player_start` (10000, -5744, 64), starts snow and wind, and adds the `tripwire`
   view mode. Objectives `EnterBase` and `MeetInformant` are shown.
2. **Gates and searchlights.** Two gate guards (`gus1`, `gus2`) block the outer gates. Each has a
   tricorder `puzzle_object` for credentials (`gus1Credentials` at (6326, -3256, -44),
   `gus2Credentials` at (10056, 74, -44), 1 s with the tricorder). With credentials the guard
   opens his gate; using the guard without them only gets a refusal. Passing the first gate shows
   `AvoidBioScanners`, completed at the second. Searchlight towers sweep the yard
   (`m10_searchlight.scr`): a light that catches the player fires at them four times, turns `gus2`
   hostile, and fails the mission 6 s later if the player is still alive. Patrolling and stationary
   snow guards are set up neutral (`setupStationaryGuard`, `setupPatrollingGuard`).
3. **Commander Khoal.** Inside, the commander (`khoal`) sits at his desk. Scanning his credentials
   (`khoalCredentials` at (12934, -3062, 64)) unlocks the security door and sets
   `level.securityAccess` to 1. Using the security station (`securityStationOnUse`) adds a code to
   the HUD and moves the marker to the stage 2 door.
4. **Stage 2 door.** `stage2Puzzle` at (14576, -2480, -40) runs a Romulan tricorder keypad
   (`globalTricorderKeypad_Run`). Solving it opens the door and sets `level.securityAccess` to 2.
5. **Informant.** `cinematicInformant` at (15472, -2888, 208) plays a long conversation with the
   Romulan informant, who then gives the player a Romulan disruptor and fades out. `MeetInformant`
   completes; `CreateDiversion` is shown.
6. **Diversion.** Three pieces of comm-station equipment (`destroyEquipment` triggers at
   (15682, -128, 392), (15295, -130, 392), (15488, 306, 520)) must be destroyed. After the third, a
   red alert sounds, the comm room hallway collapses (`commCenterHallwayDestroy`), and the markers
   move to the exit doors.
7. **Exit.** `openFirstExitDoor` (use trigger at (18018, -1528, 100)) raises a five-part door;
   `openSecondExitDoor` (use-once trigger at (18194, -1528, 100)) spawns a `trigger_changelevel` to
   `m10l2a-romulan_installation`.

Several overheard guard conversations play from triggers (`triggerUpgradeConversation`,
`triggerProtectionConversation`, `triggerReadinessConversation`, `triggerHoundConversation`). If the
guards are alerted, `m10l1_FromStateMachine_ToEnemy` turns every guard group hostile with 360°
vision; a map trigger at (13148, -2304, 132) also runs it.

The level's branch dialogue file (`loc/eng/dialog/m10l1-romulan_installation.blg`) defines three
trivia questions for the commander (`commanderBranchDialog1..3`), but no script calls them.

## Characters

| Character | TIKI | Role |
|---|---|---|
| Snow guards | `char/romulan-m10-snowguard-rifle-m.tik` | 21 placed: patrols, stationary guards and the gate guards |
| Installation guards | `char/romulan-m10-instguard-pistol-*.tik` (`worker1..4`) | Neutral workers |
| Commander Khoal | `char/romulan-m10-commander-pistol-m.tik` (`khoal`) | Credentials target |
| Informant | `char/romulan-m10-informant-noweapon.tik` (`informant`) | Contact inside the base |

## Exits, gates and secrets

| What | Where | Notes |
|---|---|---|
| Start | `info_player_start` (10000, -5744, 64) | |
| Exit | Script, `openSecondExitDoor` | To `m10l2a-romulan_installation` |
| `trigger_exit` | `triggerExitIndicator` at (18144, -1472, 104) | |
| Fail | Searchlight detection | `missionfailed` 6 s after a light attacks |
| Secrets | `trigger_secret` at (17952, 208, 168), (10054, -6796, 125), (12976, -3464, 56), (11108, -668, -216) | Four secret areas. The one at (10054, -6796) is behind a rock (`secretRock0`) that shows in the structural-integrity view mode and can be blown up |
| Collectibles | Golden starships: Galaxy (12965, -3466, 80), Excelsior (11160, -680, -120), Centaur (17948, 214, 136), Constitution (11688, -3372, 204), Akira (10008, -6932, 48) | |

## ArenaVM status

- `--arena-visit-check m10l1-romulan_installation` (staged: the player is moved from trigger to
  trigger; not a play-through): `EnterBase` and `MeetInformant` shown; the staged order destroyed
  the comm equipment (completing `CreateDiversion`) before meeting the informant, and it walked
  into the trigger that makes all guards hostile. At 43.6 s it reached `cinematicInformant` and
  stopped at 89 s with 34 triggers left and 35 threads waiting. One was the informant scene,
  waiting on a line of dialogue; the rest were searchlight and crate-selector loops. The scene
  has about 20 lines, so the check may have stopped while it was still playing rather than at a
  stall; this was not separated.
- Credential scans and the keypad use tricorder puzzles; ArenaVM solves puzzles by holding the use
  key, and the keypad minigame (`tri_keypad`) does not run (see
  [ARENAVM.md](../../../../ARENAVM.md#known-gaps)).
- `--arena-script-check` with `ARENAVM_TRACE`: 54 characters and props, 28 with state machines.
  Not implemented here: `addcustomthread`, `allowfall`, `closeportal`, `endpath`, `farplane_fog`,
  `getnextentity`, `target`, `watch`, `weather`, `wind_intensity`.

## Sources

Read from the player's own data: the level script and its includes, the map's entity lump, the
branch dialogue file (dialogue names only), the IGM 7 script that leads here, and the objective
list. No dialogue or script bodies are copied here.
