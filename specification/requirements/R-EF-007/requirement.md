---
id: R-EF-007
title: Elite Force's player is equipped
status: active
version: 0.10.0
rev: 0
page: HOME
slot: requirements
order: 100
hash: 761d4575b2cb
source: [F-EF-2]
requires: [R-EF-003, R-EF-005]
---

C1: Weapons, ammunition, health and armour a map places MUST be there and be picked up as the player touches or uses them.
C2: A weapon the player holds MUST be drawn in the hand, change on the keys of the game's `default.cfg`, and fire both ways at the rate, cost and sound `ext_data/weapons.dat` gives.
C3: A hit MUST take health; damage not found in the game's data or its program's figures MUST be written down as assumed.
C4: Health, armour, ammunition and the weapon held MUST show on the game's own display.
C5: The consoles that give health and energy MUST work with Use.
C6: A map opened from the list MUST give the player what the campaign would by then, or a set written down as assumed.
V1: The player can't fire, or runs out with nothing to restock from where the map has it.
