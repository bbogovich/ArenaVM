# Enterprise deck 16: main engineering (`ent-deck16_engineering`)

| | |
|---|---|
| Part of | The Enterprise between missions; see [ENTERPRISE.md](../ENTERPRISE.md) |
| Reached from | Nothing in the story: no visit sends the turbolift here (deck number 16) |
| Leads to | [`ent-deck8`](ent-deck8.md) by turbolift, under the rules below |
| Script | `maps/ent-deck16_engineering.scr`, with `maps/igm1..igm8/ent-deck16_engineering-mission<N>.scr` and `maps/igm_common/igm_turbolift.scr` |
| ArenaVM status | Loads and runs its script; nothing is scripted to happen. `--arena-visit-check` stops with no level change, as expected. |

Main engineering of the Enterprise for the between-mission visits. It is a separate map from
`m6-deck16_engineering`, the red-alert version used in mission 6.

## What happens

Nothing. `checkMissionNumber` reads `game.globalMissionEnterprise` (writing 1 if unset) and starts
the matching visit setup, but all eight visit scripts for this deck are empty stubs: no characters,
objectives or scenes. Their only content is a turbolift rule, and none of the visits'
turbolift rules on other decks ever chooses deck 16, so in normal play the deck appears to be
unreachable. It was presumably planned and left out.

The turbolift rules here (copied between visits) send the lift to deck 8 when a step counter is 1:
`game.checkEntMission1RoomsVisited`, `game.checkEntMission2RoomsVisited`, or, in visits 3 to 8,
`game.checkEntMission7RoomsVisited` (visit 7's counter, reused).

## Characters

None. No enemies.

## Exits, gates and secrets

| What | Where | Notes |
|---|---|---|
| Start | `info_player_start` at (-1242, -447, 0) | Its `thread` key runs `justLoadedDeckThread`. Exit marker `triggerExit` at (-1242, -446, 84) |
| Turbolift | `elevatorButton` | See above |
| Level change | `triggerChangeLevel` | Map set by the turbolift script |
| Ladders | Two `trigger_ladder` volumes | Not used by the script |

No secret.

## ArenaVM status

- `--arena-visit-check ent-deck16_engineering` runs visit 1 (mission number unset). It walked into
  the first trigger and a locked door, then stopped at 46 s with 8 triggers left and 2 threads
  waiting, both the turbolift button. No level change was expected.
- The known problem with `m6-deck16_engineering` (the player ends up in the air) is a different map.

## Sources

Read from the player's own data at run time: the map's entities and the deck script with its
per-visit includes. No script bodies are copied here.
