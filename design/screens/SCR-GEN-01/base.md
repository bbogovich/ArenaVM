---
id: SCR-GEN-01
title: List of maps
status: active
version: 0.0.1
rev: 0
maturity: draft
area: GEN
serves: [F-EF-1]
reverse_engineered: true
hash: a07e23acd89a
pins: [definition@0.3.1]
---

E1: heading | fixed | "ArenaVM: choose a map"
E2: hint and filter | typed text | "Up/Down or wheel, Enter to open, type to filter: " followed by what has been typed; letters are taken as lower case, Backspace removes one
E3: map list | every map in the data, those in folders with their path | one name a row, as many as fit, scrolled to keep the selected one near the middle; a click opens a row
E4: selected map | selection | drawn in yellow, the others in light grey
S1: populated: every map, the first selected; opened from a map, that map is selected
S2: filtered: only names containing the typed text; if the selected one drops out, the first that remains is selected
S3: nothing matches: an empty list, and Enter does nothing
I1: entry: start-up on data with no main menu and no `--map`; backquote in developer mode
I2: Up, Down or the wheel → the selection moves and stops at both ends
I3: Enter or a click → the map loads (SCR-GEN-02)
I4: there is no way back without opening a map; closing the window ends the app
A1: keyboard and mouse; the controller does not move this list
<!-- file: mockup.mockitdown -->
// List of maps
VStack(alignment: .leading, spacing: 10) {
  Text("ArenaVM: choose a map").font(.title).id("E1").ref("F-EF-1.C1")
  Text("Up/Down or wheel, Enter to open, type to filter: ").foregroundStyle(.secondary).id("E2")
  VStack(alignment: .leading, spacing: 6) {
    Text("folder/map_one")
    Text("folder/map_two (selected, yellow)").bold().foregroundStyle(.yellow).id("E4")
    Text("map_three")
    Text("map_four")
  }
  .id("E3")
}
.padding(24)
<!-- file: prose.md -->
A plain list on a dark background, in the engine's built-in letters.
