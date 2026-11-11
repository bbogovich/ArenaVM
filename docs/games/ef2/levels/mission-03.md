# Mission 3: the USS Dallas

| | |
|---|---|
| Maps | 3, in a straight line, no branches |
| Reached from | [`ent-deck1_bridge`](ent-deck1_bridge.md), end of Enterprise visit 1 (`maps/igm1/ent-deck1_bridge-mission1.scr`) |
| Leads to | [`ent-deck1_bridge`](ent-deck1_bridge.md), Enterprise visit 2 (`game.globalMissionEnterprise` set to 2) |
| ArenaVM status | `m3l1a` is played to its exit in the real loop (`scripts/drives/m3l1a-forever.drive`, November 2026). `m3l1b` and `m3l2` are not driven yet: in `--arena-visit-check`, `m3l1b` stalled at the engineering puzzle and `m3l2` after the bridge scene began. |

## Maps in order

| # | Map | What it is | Exit |
|---|---|---|---|
| 1 | [`m3l1a-forever`](m3l1a-forever.md) | Cargo bay, gravity unit and the shuttle-bay airlock | Script, once the team is in the airlock, to `m3l1b` |
| 2 | [`m3l1b-forever`](m3l1b-forever.md) | Corridors, engineering power and the turbolift | Script, after the turbolift ride, to `m3l2` |
| 3 | [`m3l2-forever`](m3l2-forever.md) | Franklin's death, the bridge, the transporter room and the race back to Chell | Script, after the closing scene, to `ent-deck1_bridge` |

## Summary

The Enterprise finds the USS Dallas drifting and dark, and the Hazard Team beams aboard in EVA
suits, with low gravity and no power. Munro works his way through the ship mostly alone, sending
the team ahead or leaving them behind while he crawls through Jefferies tubes. He opens the cargo
bay, restores gravity and opens the airlock to the rest of the ship.

Deeper in, the crew is gone and something is hunting in the ducts. The team is cut off outside
engineering; Munro brings main power back so they can fight their way in, and reports to Picard.
He then powers the turbolifts so the team can reach the upper decks. On the way to the bridge
Franklin, who knows ships of this class, leads the way and is killed by the aliens.

On the bridge the team plays the captain's last log. Chell stays to work there while Munro goes
to the transporter room and beams out the surviving crew, among them Telsia. Aliens then close in
on the bridge, and Munro has three minutes to get back before Chell is overrun. Reaching her ends
the mission.

## Sources

Read from the player's own data: the three level scripts and their includes, the maps' entity
lumps (read from the BSPs), and the objective and dialogue text under `loc/eng/`. No dialogue or
script bodies are copied here.
