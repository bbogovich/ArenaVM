---
id: R-EF-007
title: Elite Force's player is equipped
status: active
version: 0.10.19
rev: 3
page: HOME
slot: requirements
order: 100
hash: 99b012bdd03c
source: [F-EF-2]
design: [SCR-EF-01.E8]
reverse_engineered: true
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
C9: The photon burst's second shot MUST look for a living character ahead of it, turn toward the one
  it finds, and go on unguided once that one is dead.
C10: `+zoom` held MUST close the view in to no nearer than 5 degrees under the game's scope, released
  MUST keep the view as close as it came, and pressed again MUST leave it.
C11: A console that has nothing left MUST show its used-up model, where the game has one.
C12: A level script's `SET_ARMOR` and `SET_WEAPON` MUST set the player's armour and the weapon in
  their hands.
C13: Health and armour a level script gives the player MUST stop at the most the player may have on the
  difficulty chosen.
V1: The player can't fire, or runs out with nothing to restock from where the map has it.
