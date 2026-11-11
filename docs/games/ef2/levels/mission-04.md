# Mission 4: the Attrexian station

| | |
|---|---|
| Maps | 3, in a straight line: `m4l1a`, `m4l1b`, `m4l2b`. There is no `m4l2a` map |
| Reached from | The Enterprise, visit 2: `maps/igm2/ent-deck7b-mission2.scr` changes level to `m4l1a-attrexian_station` |
| Leads to | [`ent-deck8`](ent-deck8.md), Enterprise visit 3 (`game.globalMissionEnterprise` set to 3) |
| ArenaVM status | Reached from Enterprise visit 2 in the real loop (November 2026); `m4l1a` plays its opening and the start of the bay fight, the climb out of the bay not yet driven. Not played through. `m4l1a` and `m4l2b` were still in their opening scenes at the visit check's 45 s limit; `m4l1b` reached the command-core fight but did not finish it, and its pod launch timed out. |

## Maps in order

| # | Map | What it is | Exit |
|---|---|---|---|
| 1 | [`m4l1a-attrexian_station`](m4l1a-attrexian_station.md) | Shuttle bay, the cart, escorting an Attrexian to a weapons locker | `trigger_changelevel` entity at the top of the end lift, to `m4l1b` |
| 2 | [`m4l1b-attrexian_station`](m4l1b-attrexian_station.md) | Control room and escape pod, then defending the command core | Script, after the rescue scene, to `m4l2b` |
| 3 | [`m4l2b-attrexian_station`](m4l2b-attrexian_station.md) | Gonzales, the chief engineer and the power core | Script, after the closing scene, to `ent-deck8` |

## The missing `m4l2a`

Nothing changes level to an `m4l2a` map and no such map, script or entity lump ships. Leftovers
name it: an uncalled loadout function in `global_playerLoadout.scr`, the comment heading the shared
`m4l2-attrexian_station` objective block (which `m4l2b` loads), a dialogue list nearly identical to
`m4l2b`'s, and music scripts for both `m4l2a` and `m4l2c`. The second half of the mission appears
to have been cut down to the one map. Details in
[`m4l2b-attrexian_station`](m4l2b-attrexian_station.md#the-missing-m4l2a).

## Summary

The Enterprise goes to an Attrexian mining station under alien attack, looking for the missing
Dallas crew. Munro lands alone in a shuttle bay under attack and fights through the
damaged station, using a maintenance cart that is wrecked on the way. He meets an armed Attrexian
and escorts him to a weapons locker for better arms, surviving a hull breach on the way.

On the next level an Attrexian crew have trapped a large alien in an escape pod, and Munro has
moments to launch it. He reaches the command core, wins the officials' trust and holds the core
against waves of aliens until the rest of the Hazard Team arrives.

Finally he rides a tram deeper into the station, finds Gonzales of the Dallas crew, and frees the
station's chief engineer from a sealed room. The engineer is taken to the power core and restores
power while Munro holds off attacks, and the team returns to the Enterprise.

## Sources

Read from the player's own data: the three level scripts and their includes, the maps' entity
lumps (read from the BSPs), `global/objectiveslist.txt`, the pak file lists, and the objective and
dialogue text under `loc/eng/`. No dialogue or script bodies are copied here.
