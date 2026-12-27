# Mission 9: Klingon base

| | |
|---|---|
| Maps | 3, played in a fixed order with no branches |
| Reached from | [`ent-deck7b`](ent-deck7b.md) in the sixth Enterprise visit (`maps/igm6/ent-deck7b-mission6.scr`) |
| Leads to | [`ent-deck1_bridge`](ent-deck1_bridge.md), the seventh Enterprise visit (`game.globalMissionEnterprise` 7) |
| ArenaVM status | All three play through from start to exit by recorded routes (25 December 2026). A player who can die survives `m9l1b`, `m9l2` in 8 of 10 plays and `m9l1a` in 7 of 10 (26 December 2026). |

## Maps in order

| # | Map | What it is | Exit |
|---|---|---|---|
| 1 | [`m9l1a-klingon_base`](m9l1a-klingon_base.md) | Arrival, the bar, the cage match, meeting Omag | Map `trigger_changelevel` to `m9l1b` (spawn spot `m9l1a-to-m9l1b`) |
| 2 | [`m9l1b-klingon_base`](m9l1b-klingon_base.md) | Running fights while following Omag | Exit lift to the map `trigger_changelevel` to `m9l2` (spawn spot `m9l1b-to-m9l2`) |
| 3 | [`m9l2-klingon_base`](m9l2-klingon_base.md) | Boss arena: the Klingon mercenary boss | Script, after the closing cinematic, to `ent-deck1_bridge` |

There are no branches. The two dialogue choices with Omag in `m9l1a` only repeat a question until
the right answer is picked; no answer fails the mission.

## Summary

Munro, Krindo, Gonzales and Sydney arrive at a mercenary starbase to find a Ferengi contact named
Omag. Munro takes Krindo to the bar, where the way to Omag's private room is locked. To open it he
wins a bat'leth fight in a cage against a Nausicaan. Omag questions him, then agrees to lead the way.

Omag runs ahead through the base while mercenaries attack, and leaves by his own lift. Munro
follows him down into a docking arena, where a Klingon mercenary boss attacks from a crane rig.
Munro wears the rig down by steering it over a fire vent and burning it, then defeats the boss on
foot, and the story returns to the Enterprise.

## Sources

Read from the player's own data: the three level scripts and `maps/m9/`, the maps' entity lumps,
the branch dialogue file for `m9l1a`, the cinematic definitions under `cins/`, the IGM 6 script
that launches the mission, `global/leveldefs.txt` and the objective list. No dialogue or script
bodies are copied here.
