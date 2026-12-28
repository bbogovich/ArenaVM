---
id: R-EF-007
title: Elite Force's player is equipped
status: active
version: pending
rev: 2
page: HOME
slot: requirements
order: 100
hash: b4636a778502
source: [F-EF-2]
requires: [R-EF-003, R-EF-005]
---

C1: Weapons, ammunition, health and armour a map places MUST be there and be picked up as the player touches or uses them.
C2: A weapon the player holds MUST be drawn in the hand, change on the keys of the game's `default.cfg`, and fire both ways at the rate, cost and sound `ext_data/weapons.dat` gives.
C3: A hit MUST take health; damage not found in the game's data or its program's figures MUST be written down as assumed.
C4: Health, armour, ammunition and the weapon held MUST show on the game's own display.
C5: The consoles that give health and energy MUST work with Use, a little at a time until used up, stopped or left; those that give crystals MUST do so by touch.
C6: A map opened from the list MUST give the player what the campaign would by then, or a set written down as assumed.
C7: What has been taken and what a console has left MUST be kept in a saved game.
C8: A weapon with nothing to fire MUST say so with its sound and give way to one that can.
V1: The player can't fire, or runs out with nothing to restock from where the map has it.
