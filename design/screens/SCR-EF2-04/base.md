---
id: SCR-EF2-04
title: ArenaVM's marks over the game in play
status: active
version: 0.0.1
rev: 0
maturity: draft
area: EF2
serves: [F-EF2-1, F-EF2-2]
reverse_engineered: true
hash: 2d51dc521a2e
pins: [definition@0.3.1]
---

E1: notice | the last thing to report | one line in gold, top left, for a few seconds: controller connected or disconnected, "Game saved", "Can't save during a scene or a puzzle", "Save failed: <reason>", "No saved game to load", "Objectives updated  (Tab)", or where a debug dump went
E2: objectives | the level's shown objectives | while Tab is held: the view darkened, "Objectives", a row each, "[done]" in green or "[failed]" in red before those that are
E3: caption | the spoken line's text from the game's dialogue files | centred above the status panels, wrapped to most of the width, while the line plays
E4: scan text | the game's description of what the tricorder is on | light blue lines right of centre
E5: hold bar | progress of a puzzle solved by holding | a blue bar below the centre
E6: crosshair | a weapon is out and no menu is open | four short white lines at the centre
E7: hit flash | the player is hurt | the view tinted red for a moment
S1: nothing to report: only the game's own HUD is over the view
S2: scene: the marks of play (crosshair, flash) are not drawn
I1: entry: playing a level
I2: Tab or Back held → E2; released → gone
<!-- file: mockup.mockitdown -->
// ArenaVM's marks over the game in play
VStack(spacing: 14) {
  HStack { Text("Game saved").foregroundStyle(.yellow).id("E1"); Spacer() }
  Card("Objectives") {
    VStack(alignment: .leading, spacing: 6) {
      Text("[done] An objective").foregroundStyle(.green)
      Text("An objective")
      Text("[failed] An objective").foregroundStyle(.red)
    }
  }
  .id("E2")
  HStack { Spacer(); Text("-  +  -").id("E6"); Spacer(); Text("Scan description").foregroundStyle(.blue).id("E4") }
  ProgressView(value: 0.4).id("E5")
  Text("A spoken line, captioned while it plays.").id("E3")
  Text("(red tint over the view when hurt)").foregroundStyle(.red).id("E7")
}
.padding(16)
<!-- file: prose.md -->
What the engine draws itself; the health, ammunition and other panels are the game's HUD (UXD-1).
