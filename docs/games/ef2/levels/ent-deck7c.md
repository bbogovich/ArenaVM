# Enterprise deck 7c: crew quarters (`ent-deck7c`)

| | |
|---|---|
| Part of | The Enterprise between missions; see [ENTERPRISE.md](../ENTERPRISE.md) |
| Reached from | The turbolift (visits 4, 6 and 8) |
| Leads to | [`ent-deck11`](ent-deck11.md) directly (visit 4, if Munro chooses Kleeya), [`ent-deck7a`](ent-deck7a.md) directly (visit 8), other decks by turbolift |
| Script | `maps/ent-deck7c.scr`, with `maps/igm1..igm8/ent-deck7c-mission<N>.scr` and `maps/igm_common/igm_turbolift.scr` |
| ArenaVM status | Not played through. `--arena-visit-check` (visit 1, where nothing happens here) walks the door triggers and stops with no level change, as expected. |

Hazard Team crew quarters and the Hazard Team lounge. This is where the love-interest scenes with
Telsia and Kleeya happen. Quarters doors 1 to 3 are locked and unlocked by the visit scripts
(`lockCrewQuartersDoor`/`unlockCrewQuartersDoor`, with red and green door panels); doors 4 to 9
belong to the base script and stay shut.

## What happens

`checkMissionNumber` reads `game.globalMissionEnterprise`; if unset it writes 1 and runs visit 1.

| Visit | On this deck |
|---|---|
| 4 | Reached by turbolift from the bridge briefing (step 1). Kleeya is behind quarters door 3, Telsia behind door 1. Walking up to door 3 (within 64 units) plays a scene with Kleeya ending in a branching dialogue. One answer: Munro says he will see Telsia first; the `IGM4alt` objectives load and door 1 opens onto a scene with Telsia, with its own branching dialogue that records Telsia or no one as the choice. Afterwards (step 4) the bridge objective shows and the lift goes to the bridge. The other answer records Kleeya as the choice; the scene's end (step 12) changes level straight to [deck 11](ent-deck11.md) for a scene there. Overheard: Alison and Jameson in the lounge. The secret is reachable in this visit (below) |
| 6 | Reached by turbolift from deck 7b (step 2). Two ways to go. Walking into the lounge (`triggerHazardLounge1`) plays `igm6_telsia`, records Telsia if no choice was made yet, and locks Kleeya's door. Or walking up to door 3 plays a scene with Kleeya and a branching dialogue: keep Kleeya (records Kleeya), or end it and go and talk to Telsia (records no one, loads the `IGM6alt` objectives, and the lounge scene follows). Either way Korban then calls Munro (step 4) and the lift goes to [deck 8](ent-deck8.md). Overheard: Chang and Russel in the quarters hall |
| 8 | Reached by turbolift if Munro answered "Telsia" on the bridge. Telsia waits behind door 1; opening it plays `igm8_telsia` (Telsia is recorded as the choice). Its end changes level straight to [deck 7a](ent-deck7a.md) for the briefing. Overheard: Alison and Chell in the hall by Chell's quarters |
| 1, 2, 3 | Crew stand about (visit 3 includes Telsia). No visit routes the lift here |
| 5, 7 | Nothing |

## Characters

| Character | TIKI | Visits |
|---|---|---|
| Telsia | `char/hazardteam_sf-telsia.tik` | 4, 6, 8 |
| Kleeya | `char/kleeya-noweapon.tik` | 4, 6 |
| Tuvok | `char/starfleet_tuvok.tik` | 4 |
| Korban | `char/hazardteam_sf-kourban.tik` | 6 |
| Munro stand-in | `char/hazardteam_sf-munro.tik` (`scriptmunro`) | Used in scripted scenes |
| Crew | `char/hazardteam_sf-*.tik`, `char/starfleet_crew-*.tik` | Ambient in every visit |

No enemies.

## Exits, gates and secrets

| What | Where | Notes |
|---|---|---|
| Start | `info_player_start` at (-9928, 768, 4), presumably in the turbolift | Its `thread` key runs `justLoadedDeckThread`. The exit marker `triggerExit` is just above it |
| Turbolift | `elevatorButton` | Visit 4: to the bridge at step 4. Visit 6: to deck 8 at step 4 |
| Level change | `triggerChangeLevel` | Map set by the turbolift script or a scene's end thread |
| Secret | `secretTrigger` at (-9988, -544, 62) | Armed in visit 4, when quarters door 2 is also unlocked. Entering spawns a golden starship (`secretSpawner` at (-9728, -640, 8), `item/gs_galaxy.tik`) and counts a secret |

## ArenaVM status

- `--arena-visit-check ent-deck7c` runs visit 1 (mission number unset), in which nothing is
  scripted here. It walked the quarters door triggers and locked-door triggers, then stopped at
  68 s with 23 triggers left and 6 threads waiting (turbolift button, crew idle animations, crew
  waiting to be talked to). No level change was expected.
- The scenes that matter here (visits 4, 6, 8) have not been checked. Visits 4 and 6 depend on
  branching dialogue, which ArenaVM does not run yet
  ([ARENAVM.md](../../../../ARENAVM.md#known-gaps)).

## Sources

Read from the player's own data at run time: the map's entities, the deck script and its per-visit
includes, `global/objectiveslist.txt` and the cutscene files. No dialogue or script bodies are
copied here.
