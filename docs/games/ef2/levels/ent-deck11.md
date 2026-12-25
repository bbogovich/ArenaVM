# Enterprise deck 11: library and astrometrics (`ent-deck11`)

| | |
|---|---|
| Part of | The Enterprise between missions; see [ENTERPRISE.md](../ENTERPRISE.md) |
| Reached from | The turbolift (visits 3, 4 and 8); [`ent-deck7c`](ent-deck7c.md) directly (visit 4, if Munro chooses Kleeya) |
| Leads to | [`ent-deck7a`](ent-deck7a.md) directly (visit 8), other decks by turbolift |
| Script | `maps/ent-deck11.scr`, with `maps/igm1..igm8/ent-deck11-mission<N>.scr` and `maps/igm_common/igm_turbolift.scr` |
| ArenaVM status | Every visit that comes here plays through: 3, 4 and 8 (25 December 2026; routes in [ENTERPRISE.md](../ENTERPRISE.md#arenavm-status)). |

The ship's library and the astrometrics lab. The astrometrics dome can show planets: the base script
spawns models for Earth, the Moon, a sun and Vazbaj (Kleeya's world, by the model name
`sky_planet_vazbaj`) and hides or shows them for the visit 4 scene. A portal in the astrometrics hall
is opened and closed by two triggers.

## What happens

`checkMissionNumber` reads `game.globalMissionEnterprise`. If it is unset the script writes 1 but
runs visit **3** itself, an apparent developer leftover.

| Visit | On this deck |
|---|---|
| 3 | Reached by turbolift after the sick bay autopsy (step 1); the objective is to go to the library. Walking towards the library (`munroApproachingLibrary`) plays a scene where Telsia greets Munro, ending in a branching dialogue. One answer has Telsia come along (Telsia is recorded as the choice) and leaves one library terminal active; the other sends her off and leaves four terminals active. Using a terminal opens six pages of research on screen (`ent-console_page1-IGM3` to `page6`); if Telsia came along she comments on pages 1, 3 and 5. Using a terminal completes the library objective (step 2). Walking out through the library (`triggerLibrary`) then has Picard call a briefing, and the lift goes to [deck 7a](ent-deck7a.md). Overheard: Alison and Russel in the hall. Miyamoto can be talked to |
| 4 | If Munro chose Kleeya on deck 7c, the scene's end loads this deck directly. A scene in astrometrics with Kleeya and Tuvok shows her home world on the dome, then Munro's (Earth and the Moon). Afterwards (step 4) the bridge objective shows and the lift goes to the bridge. Crew about: Stratton, Miyamoto, Russel, Thompson |
| 8 | Reached by turbolift if Munro answered "Kleeya" on the bridge. Kleeya is recorded as the choice. Walking into astrometrics (`triggerAstrometrics`) plays `igm8_kleeya`; its end changes level straight to [deck 7a](ent-deck7a.md) for the briefing. Overheard: Stockman and Katcherside in the hallway; Sydney and Chell are about |
| 1, 2, 5, 6, 7 | Nothing scripted; no visit routes the lift here |

## Characters

| Character | TIKI | Visits |
|---|---|---|
| Telsia | `char/hazardteam_sf-telsia.tik` | 3 |
| Kleeya | `char/kleeya-noweapon.tik` | 4, 8 |
| Tuvok | `char/starfleet_tuvok.tik` | 4 |
| Picard | `char/starfleet_picard.tik` | 3 (appears for the call) |
| Munro stand-in | `char/hazardteam_sf-munro.tik` (`scriptmunro`) | Used in scripted scenes |
| Crew | `char/starfleet_crew-*.tik`, `char/hazardteam_sf-*.tik` | Ambient |

No enemies.

## Exits, gates and secrets

| What | Where | Notes |
|---|---|---|
| Start | `info_player_start` at (-9928, 1, 0) | Its `thread` key runs `justLoadedDeckThread`. Exit marker `triggerExit` at (-9928, 0, 84) |
| Turbolift | `elevatorButton` | Visit 3: to deck 7a at step 2. Visit 4: to the bridge at step 4 |
| Level change | `triggerChangeLevel` | Map set by the turbolift script or a scene's end thread |
| Secret | `secretDoor` (two leaves, at (-10952, 84, 62) and (-10952, 44, 62)), `secretTrigger` at (-10968, 64, 64) | Locked at load; unlocked in visit 3. Entering spawns a golden starship (`secretSpawner` at (-10816, -136, -184), `item/gs_centaur.tik`) and counts a secret |

## ArenaVM status

- `--arena-visit-check ent-deck11` runs visit 3 (mission number unset). It walked into
  `queTelsiaForIGM3Cinematic` at 2 s, which starts the Telsia scene, then stopped at 48 s with 24
  triggers left and 7 threads waiting, held by Telsia's branching dialogue. With `branchdialog`
  running, the check answers at 33 s (`ARENAVM_CHOICE=1` runs `entDeck8IGM3Option1`, `=2`
  `entDeck8IGM3Option2`), walks to the library terminals and stops at about 105 s with 21 to 24
  triggers left and the lift waiting (`turboliftDeckChangeWait`). In the real loop the game's
  choice screen shows the question and both answers.
- The library pages are HUD menus added with `addhud`; whether they show and page has not been
  checked.

## Sources

Read from the player's own data at run time: the map's entities, the deck script and its per-visit
includes, `global/objectiveslist.txt` and the cutscene files. No dialogue or script bodies are
copied here.
