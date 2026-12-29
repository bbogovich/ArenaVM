---
id: SCR-EF-02
title: Choose the skill
status: active
version: pending
rev: 2
maturity: stub
area: EF
serves: [F-EF-1]
reverse_engineered: true
hash: 7eee36b89721
pins: [definition@0.6.1]
refs: [SCR-GEN-01, SCR-GEN-02]
---

E1: heading | fixed | "Choose the skill"
E2: hint | fixed, with the map picked | "For <map>. Up/Down or wheel, Enter to start, Escape to go back"
E3: skills | the names and notes of the game's own button texts, "Easy", "Medium", "Hard" where the data has none | four rows, easiest first (the cadet's choice where the data has it), each a name with its note under it
E4: selected skill | the choice played or made last, at first CHALLENGING | its name in yellow, the others light grey
S1: populated: four skills, one of them selected
I1: entry: a row picked on the list of maps (SCR-GEN-01) in a game that asks for the skill
I2: Up, Down or the wheel → the selection moves and stops at both ends
I3: Enter or a click on a row → the map loads on that skill (SCR-GEN-02)
I4: Escape or Backspace → back to the list of maps
A1: keyboard and mouse; the controller does not move this screen
