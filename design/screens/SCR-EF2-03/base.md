---
id: SCR-EF2-03
title: Saved games on the load and save screens
status: active
version: 0.0.1
rev: 0
maturity: draft
area: EF2
serves: [F-GEN-2]
reverse_engineered: true
hash: c128d5cd6b1a
pins: [definition@0.3.1]
---

E1: save list | the saves on this computer, newest first | up to twelve rows of names on the game's load or save screen; older ones are not reachable from it
E2: new save row | the first unused `save001`, `save002`, … | on the save screen only, first in the list, as "New save: <name>"
S1: populated: the row under the mouse, or the controller's row, is yellow
S2: empty: the load screen shows no rows
S3: opened from the main menu, with no level running: no rows are listed, whatever saves there are
I1: entry: the game's Load or Save screen
I2: a click, or the controller's A on the highlighted row → load that save, or save under that name, replacing one of the same name without asking; the menus close
I3: the arrows or the controller move the row; the highlight shows only while a controller is in use, and Enter does not choose
I4: Esc or B → back
<!-- file: mockup.mockitdown -->
// Saved games on the load and save screens
Card("The game's Load or Save screen (frame drawn from its own data)") {
  VStack(alignment: .leading, spacing: 8) {
    Text("New save: save003 (save screen only)").id("E2")
    VStack(alignment: .leading, spacing: 8) {
      Text("quick").bold().foregroundStyle(.yellow)
      Text("auto")
      Text("save002")
      Text("save001")
    }
    .id("E1").ref("F-GEN-2.C1")
  }
}
<!-- file: prose.md -->
ArenaVM's own list on the game's frame; the game's thumbnails and descriptions are not filled.
