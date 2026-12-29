---
id: SCR-EF-07
title: Credits in the menu
status: active
version: 0.1.17
rev: 0
maturity: stub
area: EF
serves: [F-EF-1]
hash: 1def942710ae
pins: [definition@0.6.1]
---

E1: title | the game's word CREDITS on the first page, the group's button text on a group's pages | big, at the top right
E2: group buttons | the game's button texts: RAVEN SOFTWARE, ACTIVISION, ADDITIONAL CREDITS, VOICE TALENTS, SPECIAL THANKS | open the group's first section
E3: heading | the section's own title from the game's strings | over the list
E4: names | the section's rows, read from the data's menu library | two columns in the small letters: the name, then what they did
E5: page buttons | ArenaVM's own "PREVIOUS" and "NEXT" | the group's section before or after; none before the first or after the last
S1: groups: E1, E2 and BACK
S2: section: E1, E3, E4, E5 and BACK
S3: no credits in the data: CREDITS is not on the main menu
I1: entry: CREDITS on the main menu (SCR-EF-04)
I2: a group → its first section; NEXT and PREVIOUS → through the group's sections
I3: BACK on a section → S1; BACK on S1, Escape or the controller's B → the page before
A1: mouse, keyboard and controller
