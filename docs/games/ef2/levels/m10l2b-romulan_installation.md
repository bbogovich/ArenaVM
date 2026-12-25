# Romulan installation: the informant (`m10l2b-romulan_installation`)

| | |
|---|---|
| Part of | Mission 10 (Romulan installation), level 3 of 3. See [Mission 10](mission-10.md) |
| Reached from | [`m10l2a-romulan_installation`](m10l2a-romulan_installation.md), by its exit lift |
| Leads to | [`ent-deck8`](ent-deck8.md), after the closing cinematic. Sets `game.globalMissionEnterprise` to 8 |
| Script | `maps/m10l2b-romulan_installation.scr`, with `maps/m10/m10_doors.scr`, `m10_common.scr` and global scripts |
| ArenaVM status | Plays through from start to exit by a recorded route, with a player who can die (25 December 2026). |

## What happens

1. **Lift down.** The player starts at the `info_player_start` (1568, 1300, 704) on a big lift
   (`BigLift`), which descends 708 units. The informant, waiting below, works a panel, opens a door
   and walks on. Objectives `FollowInformant` and `RescueGonzalez` are shown. Snow and wind are on;
   steam vents puff on a loop (`runSteam`).
2. **The trap.** A trigger at (3696, 1472, 288) runs `Cinematic_BossFight`: the door behind the
   player closes, `FollowInformant` completes, and the armature cinematic `m10-l2b-rom` plays with
   Munro, Gonzales and the informant. Gonzales is held behind a forcefield (`gonzoField`) with four
   neutral mercenaries watching. The script speaks to Gonzales as `gonzalez`, the name the
   cinematic gives its actor; there is no placed entity of that name.
3. **Boss.** `Cinematic_BossFightEnd` hands the player the Romulan disruptor, shows
   `DefeatInformant`, and fades in `informantBoss` (300 health, boss bar). The mercenaries and
   Gonzales cheer, and Gonzales cheers when the boss is damaged (`addcustomthread` on `damaged`).
   The boss's state machine moves it between path nodes in four stages
   (`InformantBoss_PickNewNodeID_Stage1..4`), calls `m10l2b_FromStateMachine_StageTransition` for
   short exchanges of dialogue between stages. In some stages the boss warps between nodes and
   says a random taunt each time (`InformantBoss_WarpToNode_Stage1`/`3`, `warnPlayer`). A
   `spawnRomulans` thread for 11 spawners (`func_spawn` with
   `char/romulan-m10-bossguard-rifle-m.tik`) exists, but no script or state machine was found that
   calls it.
4. **End.** The boss's death (`Cinematic_LevelEnd`, its `killthread`) completes `DefeatInformant`,
   makes the player invulnerable, plays the informant's death with an orbiting camera, removes the
   forcefield, and plays the armature cinematic `m10l2-gonz` (Munro, Gonzales, a Romulan
   commander, guards and a Romulan rebel). Its end thread changes level to `ent-deck8` with
   mission number 8.

The plain informant actor's death before the trap fails the mission (`failed`).

## Characters

| Character | TIKI | Role |
|---|---|---|
| Informant | `char/romulan-m10-informant-noweapon.tik` (`informant`) | Leads the player in; removed when the trap springs |
| Informant boss | `char/romulan_informant-boss.tik` (`informantBoss`) | Boss, 300 health |
| Gonzales | `char/hazardteam_gonzales-rom-uniform.tik`, from the cinematic | Prisoner to rescue |
| Mercenaries | `char/human-m9-merc-pistol-f1-neutral.tik`, `char/andorian-m9-merc-grenade-m1-neutral.tik`, `char/klingon-m9-merc-knife-m1-neutral.tik` (`merc1..4`) | Spectators |
| Boss guards | `char/romulan-m10-bossguard-rifle-m.tik`, on spawners | Apparently unused (see above) |

## Exits, gates and secrets

| What | Where | Notes |
|---|---|---|
| Start | `info_player_start` (1568, 1300, 704) | No name; `m10l2a`'s exit names no spawn spot |
| Exit | Script, `skipCinematicLevelEnd` | To `ent-deck8`, mission number 8 |
| Gate | Boss death | |
| Ladders | `trigger_ladder` at (3788, 1072, 144) and (5172, 1912, 164) | |
| Secret | `trigger_secret` at (1524, 1112, 176) | Counts a secret area |
| Collectible | `secret_goldenstarship_nebula` at (1504, 1118, 160) | Golden starship |

## ArenaVM status

- `scripts/drives/ef2/m10l2b-romulan_installation.drive` plays the whole level through the real game loop, 4 of 4 plays
  with a player who can die (25 December 2026): the lift, the trap, the fight, and on to `ent-deck8`.
- The fight runs: the informant closes in, strafes, cloaks and warps between nodes, and strikes up close for 35.
  About 30 hits from the disruptor finish them. That each of the four stages keeps to its own
  nodes and talk wasn't checked.
- The closing cinematic lasts 3,659 frames, about three minutes. The route skips it.
- Not looked at: whether Gonzales cheers when the boss is hit, and the `closeportal`, `openportal`, `weather`
  and `wind_intensity` commands, which did nothing when last checked.

## Sources

Read from the player's own data: the level script and its includes, the map's entity lump, the
cinematic definitions `cins/m10-l2b-rom.cin` and `cins/m10l2-gonz.cin`, and the objective list. No
dialogue or script bodies are copied here.
