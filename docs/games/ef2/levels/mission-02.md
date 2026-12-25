# Mission 2: Starfleet Academy

| | |
|---|---|
| Maps | 3, played in a fixed order with no branches |
| Reached from | [`m1l3-borg_boss`](m1l3-borg_boss.md), the end of [Mission 1](mission-01.md) |
| Leads to | [`ent-deck8`](ent-deck8.md), the first visit to the Enterprise |
| ArenaVM status | `m2l0-sfa` and `m2l1-sfa` played to their exits in the real loop (`scripts/drives/ef2/`, November 2026); `m2l2-sfa` driven as far as its barracks wave (see its note). |

## Maps in order

| # | Map | What it is | Exit |
|---|---|---|---|
| 1 | [`m2l0-sfa`](m2l0-sfa.md) | Cutscene level: Voyager comes home, then the Academy | Script spawns a `trigger_changelevel` to `m2l1-sfa` |
| 2 | [`m2l1-sfa`](m2l1-sfa.md) | Academy campus, a walking level with no combat | Script, after the Telsia scene, to `m2l2-sfa` |
| 3 | [`m2l2-sfa`](m2l2-sfa.md) | Holodeck exercise in a Klingon facility | Script, after the closing scene, to `ent-deck8` |

There are no branches. The only choice in the mission is a dialogue choice near the end of
`m2l1-sfa`. It changes the Telsia romance state, and all three answers lead to the same next map.

### The `m2l3-sfa` reference

`m2l2-sfa.scr` mentions a fourth map, `m2l3-sfa`, but only in a line that is commented out at the
end of its ending thread. The line that actually runs changes level to `ent-deck8`. No pak has a
`m2l3-sfa` map, and nothing includes `maps/m2/m2l3_dialog.scr`. The cinematic and cameras named
`m2l3-picard` play inside `m2l2-sfa`, so the planned fourth level appears to have been folded into
the end of `m2l2-sfa`. The path cannot be reached.

## Summary

Voyager gets home through a Borg conduit. A Starfleet fleet meets it, and Voyager
destroys the Borg sphere that followed it out. At Starfleet Academy, an official named Stemmons
breaks up the Hazard Team and assigns Munro to teach. Munro spends a day on campus. He meets
Tuvok, gets a broken turbolift working so he can reach the headmaster, and has a conversation with
Telsia about her career.

The last map moves forward in time. Munro runs a holodeck exercise with Korban, escaping a Klingon
facility under Romulan attack, which ends in a bat'leth fight. When he leaves the holodeck, Picard
and Stemmons are waiting, and the story moves to the Enterprise.

## Sources

Read from the player's own data: the three level scripts and their includes under `maps/m2/`, the
maps' entity lumps, and the objective and dialogue text under `loc/eng/`. No dialogue or script
bodies are copied here.
