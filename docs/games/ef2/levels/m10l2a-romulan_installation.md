# Romulan installation: the research labs (`m10l2a-romulan_installation`)

| | |
|---|---|
| Part of | Mission 10 (Romulan installation), level 2 of 3. See [Mission 10](mission-10.md) |
| Reached from | [`m10l1-romulan_installation`](m10l1-romulan_installation.md), through its second exit door |
| Leads to | [`m10l2b-romulan_installation`](m10l2b-romulan_installation.md), when the exit lift is used (`ExitEvents`) |
| Script | `maps/m10l2a-romulan_installation.scr`, with `maps/m10/m10_doors.scr`, `m10l2_tripwires.scr`, `m10l2a_dialog.scr`, `m10_common.scr` and global scripts (tripwires, tricorder keypad, archetypes) |
| ArenaVM status | Plays through from start to exit by a recorded route, with a player who can die (3 of 6 plays, 26 December 2026). |

## What happens

The player starts at the `info_player_start` (-320, 648, -544); the script sets the view angle by
hand because the two maps are oriented differently. Most doors are locked at the start
(`radgunDoor`, `liftDoor`, `compDoor`, `storageDoor`).

1. **Briefing.** `informantCinematic` at (-96, 1384, -312) plays a scene with the informant, who
   then fades out. Objectives `DownloadData`, `GainStorageAccess` and `RescueGonzalez` are shown,
   with the marker on the security access panel.
2. **Security code.** Using the security access panel (`securityAccessPuzzleObject` at
   (2858, 898, 56)) runs `securityAccessGained`: `GainStorageAccess` completes and a code is
   added to the HUD.
3. **Storage.** `storagePuzzle` at (1328, 1896, 40) runs a Romulan tricorder keypad (three tries).
   Solving it unlocks the storage door and moves the marker to the research station.
4. **Research data.** Using the research station (`researchPuzzle` at (2780, 2176, 64)) completes
   `DownloadData`, shows `FindExit`, unlocks the computer room door, and moves the informant to
   the exit area.
5. **Informant again.** `informantFound` at (3008, 150, -172) removes every remaining actor
   (`killclass( "Actor" )`), plays a short scene, and shows `FollowInformant`. The informant opens a
   panel that drops the lift's forcefield.
6. **Exit.** Using the exit lift (`ExitEventsTrigger`, use-once at (3533, 96, -115)) holds the
   player, lowers the lift 128 units over 2 s, and then spawns and fires a `trigger_changelevel`
   to `m10l2b-romulan_installation`.

**Alarms.** Tripwires (`m10l2_tripwires.scr`, visible in the `tripwire` view mode) and alarm panels
(`triggerAlarm` use triggers) set off a red alert. While it is on, waves of three Romulans beam in
at the spawners closest to the player (21 spawners). Using an alarm panel again turns it off.
Guards can also pull alarms themselves (`pullalarm` tendency).

**Other.** A tricorder ladder console (`ladderPuzzle` at (1264, 1056, -328), 3 s) unfolds a ladder.
A dancer model (`ddr`, from Mission 9) can be shown, scaled up and down from three use triggers
near (2299, 255, -120). The informant's death fails the mission (`fail`).

## Characters

| Character | TIKI | Role |
|---|---|---|
| Informant | `char/romulan-m10-informant-noweapon.tik` (`romulan_informant`) | Guide; must survive |
| Romulan soldiers | `char/romulan-m10-soldier-rifle-*.tik`, `char/romulan-m10-soldier-pistol-*.tik` (`guard1..6`, `secretGuard1`) | Enemies; more beam in during alarms |

## Exits, gates and secrets

| What | Where | Notes |
|---|---|---|
| Start | `info_player_start` (-320, 648, -544) | |
| Exit | Script, `ExitEvents` | To `m10l2b-romulan_installation` |
| `trigger_exit` | `triggerExitIndicator` at (3424, 96, -92) | Made triggerable after the data download |
| Fail | Informant's death | |
| Secret weapon | `weaponFound` at (984, 166, -118) | Sets `game.secretWeapon_RomulanExperimental`. `activateSecretGuard` at (916, 384, 244) wakes `secretGuard1` nearby; the radgun door is unlocked by `unlockRadgunDoor` at (992, 568, -52) |
| Secrets | `trigger_secret` at (1184, 2064, -64), (2432, 1760, -64), (1400, 640, 52) | Three secret areas |
| Collectibles | Golden starships: Romulan warbird (1696, 2032, -220), Intrepid (-8, 992, -320), Idryll (2288, 1836, -64), Galaxy (1176, 2068, -72) | |

## ArenaVM status

- `scripts/drives/ef2/m10l2a-romulan_installation.drive` plays the whole level through the real game loop, 2 of 2 plays
  with a player who can't die: the briefing, the ladder console, the security panel (5 s with the tricorder),
  the storage keypad, the pit and the ducts under the hall, the data download, the computer room door, the
  informant and the exit lift. The light beams of the first room set off the alarm on the way in, and guards
  beam in from then on; one who can die has to stop and shoot them, and came through 3 of 6 (26 December 2026). The security room's door shuts by itself a few seconds after its console is used, so go straight through. The console at (608, 1040, -328) switches those beams off; no play used it.
- The double door at (2272, 496) stays locked (`lock` 1 in the map). The way to the informant is the
  door at (3104, 752), at the east end of the hall.
- Keypad puzzles use `tri_keypad`, which does not run in ArenaVM; holding the use key solves them
  (see [ARENAVM.md](../../../../ARENAVM.md#known-gaps)).
- `--arena-script-check` with `ARENAVM_TRACE`: 19 characters and props, 9 with state machines. Not
  implemented here: `addcustomthread`, `target`, `getnextentity`, `playerviewangles` (so the
  start-direction fix does not apply).

## Sources

Read from the player's own data: the level script and its includes, the map's entity lump, and the
objective list. No dialogue or script bodies are copied here.
