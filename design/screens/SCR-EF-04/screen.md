---
id: SCR-EF-04
title: The main menu
status: active
version: pending
rev: 2
maturity: stub
area: EF
serves: [F-EF-1]
hash: 459c1d8c7be0
pins: [definition@0.6.1]
refs: [SCR-EF-05, SCR-EF-07, SCR-GEN-01]
---

E1: title | fixed | the game's own "ELITE FORCE : MAIN MENU" lettering, big, at the top right
E2: buttons | titles from the game's button texts | the game's own bar with its round end, black small letters; the one under the pointer or the controller's mark is lit
E3: frame | the game's own corner and edge pictures | an orange bar at the left, a bracket in violet, red and orange around the map
E4: map | the game's picture of the galaxy | 256 by 256 inside the bracket
E5: map list button | fixed, "MAP LIST", ArenaVM's own | opens the list of maps (SCR-GEN-01), for testing
S1: main: NEW GAME, LOAD GAME, CONFIGURE, CREDITS, EXIT PROGRAM, MAP LIST
S2: in play: RESUME GAME, SAVE GAME, LOAD GAME, CONFIGURE, MAIN MENU, QUIT GAME, over the stopped level
S3: skill: the game's four skill names as buttons (EASY for cadets first), each with its note under it, and BACK
I1: entry: the start film's end, or MAIN MENU in play (S1); Escape or the controller's Start in play (S2)
I2: NEW GAME → S3; a skill there → the campaign's first level on that skill
I3: LOAD GAME, SAVE GAME, CONFIGURE → SCR-EF-05
I4: RESUME GAME, or Escape or Start in S2 → the level goes on
I5: MAIN MENU → S1; EXIT PROGRAM and QUIT GAME → the program ends
I6: Escape, or the controller's B, in S3 → back to S1
I7: CREDITS → SCR-EF-07
A1: mouse, keyboard (arrows and Enter) and controller
