# Enterprise deck 7b: shuttle bay (`ent-deck7b`)

| | |
|---|---|
| Part of | The Enterprise between missions; see [ENTERPRISE.md](../ENTERPRISE.md) |
| Reached from | The turbolift (visits 2 and 6); [`ent-deck1_bridge`](ent-deck1_bridge.md) directly (visit 4); [`ent-deck8`](ent-deck8.md) directly (visit 6) |
| Leads to | [`m4l1a-attrexian_station`](m4l1a-attrexian_station.md) (end of visit 2), [`m9l1a-klingon_base`](m9l1a-klingon_base.md) (end of visit 6), [`ent-deck1_bridge`](ent-deck1_bridge.md) directly (visit 4), other decks by turbolift |
| Script | `maps/ent-deck7b.scr`, with `maps/igm1..igm8/ent-deck7b-mission<N>.scr`, `maps/igm_common/igm_turbolift.scr`, `maps/global_scripts/global_shuttles.scr` and `global_tricorderMod.scr` |
| ArenaVM status | Visit 2 played in the real loop (`scripts/drives/ent-deck1-visit2.drive`, November 2026), through the repair to `m4l1a-attrexian_station`. Visits 4 and 6 not checked. |

Hazard Team areas and the shuttle bay: four shuttle pads on lifts (`shuttleBayLift1` to `4`, called
with `triggerSuttleBayLift*` use triggers), three space doors (left, centre, right) opened from
panels, and a sky portal for the view outside. Two missions start from here by shuttle.

## What happens

`checkMissionNumber` reads `game.globalMissionEnterprise`. If it is unset the script writes 1 but
runs visit **2** itself, an apparent developer leftover.

| Visit | On this deck |
|---|---|
| 2 | Reached by turbolift from the bridge. Walking into bay 2 raises a shuttle on its lift (`raiseShuttleGo`); walking into bay 1 sends another shuttle in through the right-hand door (`sendInOtherShuttleGo`). Chell waits at the shuttle, marked as the objective. Talking to her starts a short exchange and then a fault: plasma vents from the shuttle, the objective changes to repairing it, and an 80-second countdown (`burnOutCounterIGM2`) starts. Using the tricorder on the shuttle console (`tricorderPuzzleShuttle`) runs a tricorder modulation puzzle with the time left; if the countdown ends first the mission fails. Once repaired, walking behind the shuttle (`triggerBehindShuttle`) plays a scripted departure: Munro, Chell, Chang, Jurot and Sydney gather at the shuttle, the centre door opens and the camera follows a shuttle out. Its end launches [`m4l1a-attrexian_station`](m4l1a-attrexian_station.md) and sets the mission number to 3 |
| 4 | Arrives straight from the bridge scene at step 5. `igm4_leave` plays at once: Picard, Tuvok and Munro see Kleeya, Krindo and Inigor off, and the Drull shuttle leaves through the left door. Its end (step 6) changes level straight back to the bridge |
| 6 | Arrives straight from the brig scene on deck 8 (step 1). A scripted scene at the Drull shuttle with Krindo and Barclay plays at once; afterwards (step 2) the objective is to choose between Telsia and Kleeya, and the lift goes to [deck 7c](ent-deck7c.md). Back here at step 7 (Barclay's call from deck 8), walking into bay 3 (`enterShuttleBay3`/`inShuttleBay3`) plays the departure: the Drull shuttle leaves through the left door. Its end launches [`m9l1a-klingon_base`](m9l1a-klingon_base.md) and sets the mission number to 7 |
| 1, 3 | No shuttles in the bay; a few crew (visit 3: Sydney, Thompson). No visit routes the lift here |
| 5, 7, 8 | Nothing |

**Optional conversations (visit 2).** Overheard exchanges start when walking past: Thompson and
Russel in the hall, Gray and Alison in the bay, Waters and Katcherside in bay 3. Miyamoto can be
talked to. In visit 6, Sydney and Katcherside can be talked to.

## Characters

| Character | TIKI | Visits |
|---|---|---|
| Chell | `char/hazardteam_chell.tik` | 2: starts the repair |
| Sydney, Chang, Jurot | `char/hazardteam_sydney.tik`, `hazardteam_chang.tik`, `hazardteam_jurot.tik` | 2: hidden until the departure scene |
| Krindo | `char/krindo-noweapon.tik` (visit 6), `char/drull_son-male.tik` (visit 4) | 4, 6 |
| Kleeya, Inigor | `char/kleeya-noweapon.tik`, `char/inigor-noweapon.tik` | 4 (and Kleeya in 6) |
| Barclay | `char/starfleet_barclay.tik` | 6 |
| Picard, Tuvok, Telsia, Gonzales | `char/starfleet_picard.tik`, `starfleet_tuvok.tik`, `hazardteam_sf-telsia.tik`, `hazardteam_sf-gonzales.tik` | 4, 6 |
| Munro stand-in | `char/hazardteam_munro.tik` (visit 2), `char/hazardteam_sf-munro.tik` | Used in scripted scenes |

No enemies.

## Exits, gates and secrets

| What | Where | Notes |
|---|---|---|
| Start | `info_player_start` at (-9696, -3560, 4) | Its `thread` key runs `justLoadedDeckThread` |
| Turbolift | `elevatorButton`; exit marker `triggerExit` at (-9695, -3561, 84) | Visit 2: nowhere until departure. Visit 6: to deck 7c at step 2 |
| Level change | `triggerChangeLevel` | Map set by the turbolift script or a scene's end thread |
| Bay doors | `triggerBayDoorLeft`, `Center`, `Right` | Open and close the space doors; the scripts also open them for departures |
| Secret (visit 2) | A plasma inverter (`shuttleBayObject`) in the bay; `triggerPlaceInverterIntoShuttle`; `shuttleSecret` at (-9248, -5976, -88) | Using the inverter picks it up; carrying it to the placement trigger reveals a hidden shuttle (`shuttleSecretShip`) and enables `shuttleSecret`. Entering spawns a golden starship (`secretSpawner`, `item/gs_rom-warbird.tik`) and counts a secret. The objective list also has inverter objectives (`IGM2RetrivePlasmaInverter`, `IGM2PlaceInShuttle`), but no script shows them |

## ArenaVM status

- `--arena-visit-check ent-deck7b` runs visit 2 (mission number unset). It raised the bay 2
  shuttle, sent the other shuttle in, cycled the bay doors and lifts and walked the conversation
  triggers, then stopped at 82 s with 38 triggers left and 16 threads waiting: turbolift button
  waits, crew idle animations and crew waiting to be talked to. No level change was expected: the
  visit waits for the player to talk to Chell.
- November 2026, real game loop, visit 2 (`scripts/drives/ent-deck1-visit2.drive`): out of the
  lift (its doors face north-east), along the corridors to the bay 3 gallery, down on bay lift 3,
  three talks with Chell (the third starts the fault and the 80 s countdown), up the shuttle's
  rear ramp, round the cabin's side aisle (the middle is walled off level with the side doors) to
  the left console, holding Use on it (the stand-in for the modulation minigame) about 20 s into
  the countdown completes `IGM2RepairShuttle`; back down the ramp, `triggerBehindShuttle` plays
  the departure (skipped), which launches `m4l1a-attrexian_station`.
- The ramp couldn't be climbed before a fix: `rotateXdown` turned the ramp about the world's
  x axis, rolling it sideways instead of lowering its far end (fixed November 2026).
- Visits 4 and 6 have not been checked.

## Sources

Read from the player's own data at run time: the map's entities, the deck script and its per-visit
includes, `global/objectiveslist.txt` and the cutscene files. No dialogue or script bodies are
copied here.
