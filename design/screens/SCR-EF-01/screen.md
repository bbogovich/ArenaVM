---
id: SCR-EF-01
title: The display in play
status: active
version: 0.1.7
rev: 1
hash: c518270eac65
maturity: draft
area: EF
serves: [F-EF-2]
reverse_engineered: true
pins: [definition@0.6.1]
---

E1: health | the player's health, a figure and a bar, 100 when full | lower left, in the game's own pictures and orange; lit for a moment as it rises
E2: armour | the player's armour, a small figure and a bar, 100 when full | under E1, in violet
E3: ammunition | what the weapon held can draw on, a figure and a bar against the most that can be carried | lower right, in the colour of its kind: blue for Starfleet's, pink for the crystals, yellow for the phaser's; the figure lit for a moment as it changes
E4: weapons carried | an icon each, in the game's order, the one in hand framed | a row above the foot of the screen, in the middle, for 1.4 s after a change
E5: weapon in hand | the weapon held, with its movement for a shot and for being taken out | in front of the view, behind the display
E6: objectives | the level's shown objectives and tactical notes | while Tab is held: the view darkened, "Objectives", a row each, long ones wrapped, "[done]" in green or "[failed]" in red before those that are
E7: mission text | what a script says to read | centred over the view: a short notice for a few seconds, a long one rolling up a few lines at a time during its scene
S1: health under 25: E1 is red and flashes
S2: a weapon that needs no ammunition: E3 is hidden
S3: scene or menu: the display is hidden
I1: entry: playing a level
I2: the weapon keys or the wheel → another weapon comes out and E4 shows
I3: Tab or Back held → E6; released → gone
