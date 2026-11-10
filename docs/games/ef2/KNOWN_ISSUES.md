# Elite Force II: known issues

Gaps found while writing the level notes (November 2026), grouped by what they block. Most were
found by reading the scripts and ArenaVM's source and by the staged checks, not by playing, so
treat "blocks" as "the scripts suggest it blocks". The engine-wide list is in
[ARENAVM.md](../../../ARENAVM.md#known-gaps).

## Blocks the campaign

| Gap | Effect | Where |
|---|---|---|
| `game.` variables don't carry between levels | The Enterprise visits can't tell which visit it is; m5l2a's second visit and the m1l2b/m1l2c crossing can't happen; conversation choices are lost | Most missions, [ENTERPRISE.md](ENTERPRISE.md) |
| `spawnspot` on level changes is ignored | Second arrivals start at the map's default start | m1l2, m5l2a |
| `branchdialog` doesn't run | Conversations with choices stall | m2l1, m8l2a, m9l1a, ent-deck11 and most visits |
| `$actor.killthread(...)` from a script does nothing (only the entity key works) | Fights that count deaths never end | ent-training_weap1–4, secret1, secret3, m6, m7 |
| `groupdeaththread`, `setgroupid` do nothing | Same | Weapon training, others |
| `spawnnow` returns nothing | Spawned waves never appear | m6-deck1_bridge_redalert (454 calls), m6-deck16, m11l3b, ef2_minigame2 |
| `useentity`, `getstage`, `followpath`, `snipeenemy` missing | Specific scenes and enemies don't act | m6-exterior, m11l3b, secret2, sniper levels |
| m7l1b's script has a typo in four functions, which don't compile | The team reunion and the gate after the basher pit | m7l1b |
| A crate chain that targets itself appears to recurse | `--arena-visit-check m5l1b` overflows its stack | m5l1b |

## Gameplay

| Gap | Effect |
|---|---|
| Armour pickups are TIKI `BasicArmor`, which ArenaVM doesn't accept | Shields can't be picked up |
| `dispenser_type ammo` is treated as health | Energy terminals heal instead of giving ammunition |
| Golden starships (`SecretItem`) can't be collected | Secret count stays 0, so the Secrets menu never opens |
| Enemy health comes from the TIKI or 100, not `global/gameplay.gdb` | Many enemies are far weaker than in the original (the Stalker: 40 against 1800) |
| Tricorder minigames, view modes | Puzzles are solved by holding Use; the tricorder shows nothing |
| Weapon effects | Shots are lines and dots; muzzle flashes, beams and impact sprites aren't drawn |
| Skies on outdoor maps | Not drawn (reported on the secret maps) |
| Per-character fading | Characters pop in and out rather than fade (Tuvok in training) |
| Lip-sync on Tuvok in training | Reported missing; the `.lip` files and face morphs exist, cause not found yet |
| `RenderModel` widgets | The starfield behind menus and the controls screen's player preview aren't drawn |

## Reported by hand testing, not yet investigated

- secret1 runs slowly; the other secret maps don't.
- secret3 doesn't answer movement or look.
- secret4 (`ef2_minigame2`) starts the player over empty space.

Each level note has its own status section with what its staged check showed.
