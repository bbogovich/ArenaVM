# Mission 5: the Idryll ruins

| | |
|---|---|
| Maps | 5 maps, 6 visits: `m5l1a`, `m5l1b`, `m5l2a`, `m5l2b`, `m5l2a` again, `m5l2c`. There is no `m5l1c` map |
| Reached from | The Enterprise, visit 3: `maps/igm3/ent-deck7a-mission3.scr` changes level to `m5l1a-drull_ruins1` |
| Leads to | [`ent-deck1_bridge`](ent-deck1_bridge.md), Enterprise visit 4 (`game.globalMissionEnterprise` set to 4) |
| ArenaVM status | Not played through. Only `m5l1a` reached its exit in `--arena-visit-check`. `m5l1b` crashes the check with a stack overflow; `m5l2a`, `m5l2b` and `m5l2c` stalled. The route can't currently be completed: the second visit to `m5l2a` depends on a game variable ArenaVM doesn't carry between levels. |

## Maps in order

| # | Map | What it is | Exit |
|---|---|---|---|
| 1 | [`m5l1a-drull_ruins1`](m5l1a-drull_ruins1.md) | The scientists' camp outside the ruins | Script, at the cave mouth, to `m5l1b` |
| 2 | [`m5l1b-drull_ruins1`](m5l1b-drull_ruins1.md) | The ruined city and the queen bug | End-lift scene fires a `trigger_changelevel` to `m5l2a` |
| 3 | [`m5l2a-drull_ruins1`](m5l2a-drull_ruins1.md), first visit | Turrets and the gas chamber | `trigger_changelevel`, east, to `m5l2b` |
| 4 | [`m5l2b-drull_ruins1`](m5l2b-drull_ruins1.md) | The biofactory; the team is trapped and Munro goes on alone | Script, to `m5l2a` at spawn spot `m5l2b-to-m5l2a` |
| 5 | [`m5l2a-drull_ruins1`](m5l2a-drull_ruins1.md), second visit | Rejoining the team in the hub | `trigger_changelevel`, west, to `m5l2c` |
| 6 | [`m5l2c-drull_ruins1`](m5l2c-drull_ruins1.md) | Turret chamber, the scientists, the bashers and the son | Script, after the closing scene, to `ent-deck1_bridge` |

## The branch

`m5l2a` has two exits, east to `m5l2b` and west to `m5l2c`, but the player does not choose
between them. The order is fixed by one variable, `game.statusM5L2CUnlocked`:

- On the first visit it is unset. `m5l2a` runs its normal set-up: the west door is locked and only
  the east exit to `m5l2b` can be reached.
- In `m5l2b`, using the console in the final room (`useConsoleFinalRoom`) sets it to 1 and unlocks
  the door to the exit back to `m5l2a`.
- On the second visit `m5l2a` sees the variable at 1 and runs `initSecondTime`: the east exit is
  disabled, the west door opens, the team is placed in the main room, and the player goes west to
  `m5l2c`.

So `m5l2b` is a loop out of the hub and back, and `m5l2c` is only reachable after it.

`m5l1c` is named only by leftovers: an uncalled loadout function, a dialogue script
`maps/m5/m5l1c_dialog.scr` that no level includes, a dialogue list identical to `m5l1a`'s, and
`music/m5l1c.mus`.

## Summary

The Enterprise reaches a world of ancient Idryll ruins where a party of Idryll scientists is
working. The away team beams down to their camp, learns that a scouting party and other scientists
have gone into the ruins, and follows them in.

Inside is a buried city overrun by giant bugs. The team restores power to ancient doors, avoids
collapsing pillars and floors, finds the scouting party and kills a bug queen to get
deeper. Below the city is a working alien complex. The team destroys its security turrets and seals
a gas trap, then enters a biofactory where Munro, trying to disable a tripwire field, cuts himself
off from the others. He continues alone through the factory, unlocks the way back and rejoins them.

Together they push through a last turret chamber to the surviving scientists, a father and a
colleague, whose son is trapped further down. Munro descends alone, fights through two large
bashers, and finds the son as the chamber collapses around them, and the team is recalled to the
Enterprise.

## Sources

Read from the player's own data: the five level scripts and their includes, the maps' entity
lumps (read from the BSPs), `global/objectiveslist.txt`, `global_playerLoadout.scr`, the pak file
lists, and the objective and dialogue text under `loc/eng/`. ArenaVM behaviour from
`src/arena/viewer.rs`. No dialogue or script bodies are copied here.
