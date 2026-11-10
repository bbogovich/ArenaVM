# Mission 10: Romulan installation

| | |
|---|---|
| Maps | 3, played in a fixed order with no branches |
| Reached from | [`ent-deck8`](ent-deck8.md) in the seventh Enterprise visit (`maps/igm7/ent-deck8-mission7.scr`) |
| Leads to | [`ent-deck8`](ent-deck8.md), the eighth Enterprise visit (`game.globalMissionEnterprise` 8) |
| ArenaVM status | Not played through. No map reached its exit in `--arena-visit-check`. In `m10l2a` the exit lift's move appears not to finish, which would keep the level from changing (not yet confirmed). |

## Maps in order

| # | Map | What it is | Exit |
|---|---|---|---|
| 1 | [`m10l1-romulan_installation`](m10l1-romulan_installation.md) | Stealth in the snow: gates, searchlights, credentials, the informant, a diversion | Script (`openSecondExitDoor`) to `m10l2a` |
| 2 | [`m10l2a-romulan_installation`](m10l2a-romulan_installation.md) | Inside the labs: codes, keypads, the data download, alarms | Script (`ExitEvents`, the exit lift) to `m10l2b` |
| 3 | [`m10l2b-romulan_installation`](m10l2b-romulan_installation.md) | The informant's trap and boss fight; Gonzales rescued | Script, after the closing cinematic, to `ent-deck8` |

There are no branches. `m10l1` ships a branch dialogue file with three trivia questions for the
commander, but no script uses it.

## Summary

Munro beams down in Romulan uniform outside a snowbound installation. He gets past the gate guards
and searchlights by scanning credentials, uses the commander's credentials and a keypad code to
reach the inner area, and meets a Romulan informant who arms him and asks for a distraction. Munro
wrecks the communications equipment and slips inside.

In the labs he gathers access codes, opens the storage area and downloads research data while
alarms bring in Romulan troops. The informant leads him down to where Gonzales is being held, then
turns on him. Munro defeats the informant, frees Gonzales, and the story returns to the
Enterprise.

## Sources

Read from the player's own data: the three level scripts and their includes under `maps/m10/`, the
maps' entity lumps, the cinematic definitions under `cins/`, the IGM 7 script that launches the
mission, `global/leveldefs.txt` and the objective list. No dialogue or script bodies are copied
here.
