# Enterprise deck 7a: Hazard Team operations (`ent-deck7a`)

| | |
|---|---|
| Part of | The Enterprise between missions; see [ENTERPRISE.md](../ENTERPRISE.md) |
| Reached from | The turbolift (visits 1, 3, 7); [`ent-deck11`](ent-deck11.md) or [`ent-deck7c`](ent-deck7c.md) directly (visit 8) |
| Leads to | [`m5l1a-drull_ruins1`](m5l1a-drull_ruins1.md) (end of visit 3), [`m11l1a-drull_ruins3`](m11l1a-drull_ruins3.md) (end of visit 8), other decks by turbolift |
| Script | `maps/ent-deck7a.scr`, with `maps/igm1..igm8/ent-deck7a-mission<N>.scr` and `maps/igm_common/igm_turbolift.scr` |
| ArenaVM status | Every visit that comes here plays through: 1, 3, 7 and 8 (25 December 2026; routes in [ENTERPRISE.md](../ENTERPRISE.md#arenavm-status)). |

The Hazard Team's deck: the operations and briefing room, the locker room, and halls. Three visits
end with a briefing here.

## What happens

`checkMissionNumber` reads `game.globalMissionEnterprise`; if unset it writes 1 and runs visit 1.

| Visit | On this deck |
|---|---|
| 1 | Reached from [deck 8](ent-deck8.md) after the arrival scene. Two of the visit's five steps are here: talking to Jurot by the lockers and talking to Chell in the briefing room each count once (their first conversation, while the matching objective is open). The lift goes back to deck 8 until all five steps are done, then to the bridge. Overheard exchanges start when walking past: Katcherside and Devaldenebro by the lockers, Alison and Stockman in the hall, Tuvok and Chang in operations (by its clip names, about Jurot's locker). Optional conversations: Sydney, Gray, and the overheard pairs afterwards. Jurot's locker hides a secret weapon (below) |
| 3 | Reached from [deck 11](ent-deck11.md) after the library. Walking into operations (`triggerHazardOps1`/`2`) at step 2 plays `igm3_brief`: Picard and Tuvok brief the whole Hazard Team. Its end launches [`m5l1a-drull_ruins1`](m5l1a-drull_ruins1.md) and sets the mission number to 4 |
| 7 | Reached from [deck 8](ent-deck8.md) after the tetryon lesson (step 4). Walking into operations plays `igm7_brief` with Picard and Tuvok. Afterwards (step 5) the sick bay objective shows and the lift goes back to deck 8. Overheard: Alison and Gray in the hall, Stockman and Waters in operations. The secret door opens in this visit (below) |
| 8 | Arrives straight from Kleeya's scene on deck 11 or Telsia's on deck 7c. The briefing starts on arrival: a scripted scene in operations with Picard, Tuvok, Kleeya and the Hazard Team, with pictures on the briefing screen (`briefingScreen_IGM8_Plate1` to `4`). Its end launches [`m11l1a-drull_ruins3`](m11l1a-drull_ruins3.md) and sets the mission number to 9 |
| 2, 4, 6 | Crew stand about (visit 4: Mustaine; visit 6: Mustaine, Waters, Law, Thompson). No visit routes the lift here in these visits |
| 5 | Nothing |

## Characters

| Character | TIKI | Visits |
|---|---|---|
| Jurot | `char/hazardteam_sf-jurot.tik` | 1 (a step), 3, 7, 8 |
| Chell | `char/hazardteam_sf-chell.tik` | 1 (a step), 3, 7, 8 |
| Picard, Tuvok | `char/starfleet_picard.tik`, `char/starfleet_tuvok.tik` | 3, 7, 8 briefings; Tuvok also 1 |
| Hazard Team | `char/hazardteam_sf-telsia.tik`, `-chang.tik`, `-sydney.tik`, `-kourban.tik`, `-gonzales.tik`, `-redshirt*.tik` | Seated for the briefings |
| Kleeya | `char/kleeya-noweapon.tik` | 8 |
| Crew | `char/starfleet_crew-*.tik` (Alison, Gray, Jacobs, Jameson) | Ambient |

No enemies.

## Exits, gates and secrets

| What | Where | Notes |
|---|---|---|
| Start | `info_player_start` at (-9928, 768, 0), presumably in the turbolift | Its `thread` key runs `justLoadedDeckThread`. The exit marker `triggerExit` (`trigger_exit`) is just above it, off at load and on when the script wants the player to leave |
| Turbolift | `elevatorButton` | Visit 1: to deck 8 (steps 1 to 4) or the bridge (5). Visit 3: to deck 8 at step 3, which is never reached because the briefing changes level. Visit 7: to deck 8 at step 5 |
| Level change | `triggerChangeLevel` | Map set by the turbolift script or a scene's end thread |
| Lockers | `lockerDoorPuzzel1` to `10`, `lockerDoorPuzzelMunro`, `lockerDoorPuzzelJurot` | Each opens with a tricorder keypad puzzle (`tri_keypad`). Ten have a random code; Munro's has a fixed code marked as already scanned; Jurot's has a fixed code, and in visit 1 a code tablet (`jurotCodeTablet`) is shown |
| Secret weapon | Jurot's locker, visit 1 | Once the locker is open, using it or the I-Mod model inside sets `game.secretWeapon_IMOD`; `global_playerLoadout.scr` then adds the I-Mod to later mission loadouts |
| Secret area | `secretDoor` at (-10952, -2284, 62), `secretTrigger` at (-10974, -2304, 70) | Locked at load; unlocked in visit 7. Entering spawns a golden starship (`secretSpawner`, `item/gs_constitution.tik`) and counts a secret |

## ArenaVM status

- November 2026, real game loop, visit 1 (`scripts/drives/ef2/ent-deck8-visit1.drive`, arriving by
  the lift from deck 8 with the step counter at 3): talking to Jurot by the lockers completes
  `IGM1VisitLockers`, talking to Chell in the briefing room completes `IGM1VisitBreifing` and
  shows `IGM1GoToBridge` (counter 5), and the lift button changes level to the bridge. The lift
  needed the script command `map`, which points the deck's `trigger_changelevel` at the next
  deck; it was ignored, so no lift went anywhere (fixed). The button answers within 84 units.
- `--arena-visit-check ent-deck7a` runs visit 1 (mission number unset). It walked into the three overheard
  conversations (Katcherside and Devaldenebro, Alison and Stockman, Tuvok and Chang) and the
  locked-door triggers, then stopped at 62 s with 17 triggers left and 18 threads waiting: turbolift
  button waits, crew idle animations and crew waiting to be talked to (`workUntilUsed`). No level
  change was expected: in visit 1 this deck is left by the lift after talking to Jurot and Chell,
  and with a fresh step counter the lift has nowhere to go.
- The locker keypads are a tricorder minigame, which ArenaVM does not run yet
  ([ARENAVM.md](../../../../ARENAVM.md#known-gaps)).

## Sources

Read from the player's own data at run time: the map's entities, the deck script and its per-visit
includes, `global/objectiveslist.txt`, `maps/global_scripts/global_playerLoadout.scr` and the
cutscene files. No dialogue or script bodies are copied here.
