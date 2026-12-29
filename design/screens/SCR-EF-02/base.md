---
id: SCR-EF-02
title: Choose the skill
status: active
version: 0.1.9
rev: 0
maturity: stub
area: EF
serves: [F-EF-1]
reverse_engineered: true
hash: 7916f9da7dde
pins: [definition@0.6.1]
---

E1: heading | fixed | "Choose the skill"
E2: hint | fixed, with the map picked | "For <map>. Up/Down or wheel, Enter to start, Escape to go back"
E3: skills | the names and notes of the game's own button texts, "Easy", "Medium", "Hard" where the data has none | three rows, easiest first, each a name with its note under it
E4: selected skill | the skill played or chosen last, at first the second | its name in yellow, the others light grey
S1: populated: three skills, one of them selected
I1: entry: a row picked on the list of maps (SCR-GEN-01) in a game that asks for the skill
I2: Up, Down or the wheel → the selection moves and stops at both ends
I3: Enter or a click on a row → the map loads on that skill (SCR-GEN-02)
I4: Escape or Backspace → back to the list of maps
A1: keyboard and mouse; the controller does not move this screen
<!-- file: mockup.mockitdown -->
// Choose the skill
VStack(alignment: .leading, spacing: 10) {
  Text("Choose the skill").font(.title).id("E1").ref("F-EF-1.C1")
  Text("For map_one. Up/Down or wheel, Enter to start, Escape to go back").foregroundStyle(.secondary).id("E2")
  VStack(alignment: .leading, spacing: 12) {
    VStack(alignment: .leading) {
      Text("NORMAL")
      Text("FOR BRIDGE CREW").foregroundStyle(.secondary)
    }
    VStack(alignment: .leading) {
      Text("CHALLENGING (selected, yellow)").bold().foregroundStyle(.yellow).id("E4")
      Text("FOR SEASONED OFFICERS").foregroundStyle(.secondary)
    }
    VStack(alignment: .leading) {
      Text("DIFFICULT")
      Text("ONLY FOR THE MOST EXPERIENCED VETERANS").foregroundStyle(.secondary)
    }
  }
  .id("E3")
}
.padding(24)
<!-- file: prose.md -->
Shown by the first Elite Force between its list of maps and the level: the skill decides which of a map's entities are there.
The names are the game's; which of them goes with which of the three skills is read from their order (assumed).
The game's own menu also offers "EASY, FOR CADETS", the first skill with more health; it is not offered here.
