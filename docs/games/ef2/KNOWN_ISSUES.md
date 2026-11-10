# Elite Force II: known issues

Gaps found while writing the level notes (November 2026), grouped by what they block. Most were
found by reading the scripts and ArenaVM's source and by the staged checks, not by playing, so
treat "blocks" as "the scripts suggest it blocks". The engine-wide list is in
[ARENAVM.md](../../../ARENAVM.md#known-gaps).

## Blocks the campaign

| Gap | Effect | Where |
|---|---|---|
| `branchdialog` doesn't run | Conversations with choices stall | m2l1, m8l2a, m9l1a, ent-deck11 and most visits |
| `useentity`, `getstage`, `snipeenemy` missing; `followpath` works for things but not characters | Specific scenes and enemies don't act | m6-exterior, m11l3b, secret2, sniper levels |
| m7l1b's script has a typo in four functions, which don't compile | The team reunion and the gate after the basher pit | m7l1b |

## Gameplay

| Gap | Effect |
|---|---|
| Armour pickups are TIKI `BasicArmor`, which ArenaVM doesn't accept | Shields can't be picked up |
| Every surface layer in view is a draw call | Busy views of secret1 (over a thousand calls) run near 40 fps at Retina resolution; training3 runs near 90 |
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

- secret3 doesn't answer movement or look.
- secret4 (`ef2_minigame2`) starts the player over empty space.

Each level note has its own status section with what its staged check showed.
