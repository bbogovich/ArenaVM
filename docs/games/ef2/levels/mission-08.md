# Mission 8: Drull ruins

| | |
|---|---|
| Maps | 4, played in a fixed order |
| Reached from | [`m7l2c-attrexian_colony`](m7l2c-attrexian_colony.md), the end of Mission 7 |
| Leads to | [`ent-deck8`](ent-deck8.md), the sixth Enterprise visit (`game.globalMissionEnterprise` 6) |
| ArenaVM status | Not played through. No map reached its exit in `--arena-visit-check`. `m8l1a` opens with the player in the air, and `m8l2a` cannot continue past its opening until branching dialogue is supported. |

## Maps in order

| # | Map | What it is | Exit |
|---|---|---|---|
| 1 | [`m8l1a-drull_ruins2`](m8l1a-drull_ruins2.md) | Shuttle crash and the swamp approach | Map `trigger_changelevel` to `m8l1b` |
| 2 | [`m8l1b-drull_ruins2`](m8l1b-drull_ruins2.md) | Ruins entrance, bridge puzzle, leviathans, capture | Script (`levelTransition`) to `m8l2a` |
| 3 | [`m8l2a-drull_ruins2`](m8l2a-drull_ruins2.md) | Hostage choice, Inigor's death, escort of Krindo | Map `trigger_changelevel` to `m8l2b` |
| 4 | [`m8l2b-drull_ruins2`](m8l2b-drull_ruins2.md) | Lower ruins, rune secret, stalker boss, shuttle out | Script (`cinematicShuttleFly_Skipthread`) to `ent-deck8` |

### The two-destination exits

Two maps name two destinations each. Only one is live in each case:

- `m8l1b` changes level to `m8l2a` when its capture scene ends. Its other exit, to `ent-deck8`,
  runs only if `game.enable_m8l1a_cinematic` is 1 when the player enters the level; nothing in the
  shipped scripts sets that flag.
- `m8l2b` changes level to `ent-deck8` after its shuttle scene. Its lines that would set the flag
  and go back to `m8l1b` are commented out.

So the order is always `m8l1a` → `m8l1b` → `m8l2a` → `m8l2b` → `ent-deck8`. The script comments
suggest an earlier design in which `m8l2b` sent the player back to `m8l1b` for a closing scene of
Munro and Krindo running to a shuttle; that scene now lives in `m8l2b` instead.

The only player choice is the hostage question at the start of `m8l2a`. One answer fails the
mission; the other continues.

## Summary

A lightning storm brings down the Hazard Team's shuttle near the Drull ruins. Munro leaves the
crew at the wreck and heads for the ruins, fighting Idryll rebels, mortar fire and snipers on the
way. At the ruins he restores power to a bridge, survives the creatures in a flooded pit, and is
knocked out and captured.

He comes round facing Krindo, who asks him to agree to a hostage exchange. After he agrees, a
scene with Krindo's father Inigor plays on a viewscreen; the cinematic and thread names indicate
Inigor dies. Then Munro and Krindo escape together through the
collapsing ruins with aliens attacking. Deep in the ruins they face a cloaked stalker creature,
then ride a lift to the surface and fly out, and the story returns to the Enterprise.

## Sources

Read from the player's own data: the four level scripts and their includes under `maps/m8/`, the
maps' entity lumps, the cinematic definitions under `cins/`, `global/leveldefs.txt` and the
objective list. No dialogue or script bodies are copied here.
