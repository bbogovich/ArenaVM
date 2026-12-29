---
id: SCR-EF-01
title: The display in play
status: active
version: 0.1.6
rev: 0
hash: e6b30ce8be84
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
S1: health under 25: E1 is red and flashes
S2: a weapon that needs no ammunition: E3 is hidden
S3: scene or menu: the display is hidden
I1: entry: playing a level
I2: the weapon keys or the wheel → another weapon comes out and E4 shows
<!-- file: mockup.mockitdown -->
// Elite Force's display in play; the game's own pictures stand where the bars and figures are
VStack(spacing: 14) {
  Text("(the view)")
  HStack { Spacer(); Text("weapon in hand").id("E5") }
  HStack { Spacer(); Text("[1]"); Text("[ 2 ]").foregroundStyle(.orange); Text("[4]"); Spacer() }.id("E4")
  HStack {
    VStack(alignment: .leading, spacing: 6) {
      HStack { Text("87").foregroundStyle(.orange); ProgressView(value: 0.87) }.id("E1")
      HStack { Text("40").foregroundStyle(.purple); ProgressView(value: 0.4) }.id("E2")
    }
    Spacer()
    HStack { ProgressView(value: 0.5); Text("64").foregroundStyle(.blue) }.id("E3")
  }
}
.padding(16)
<!-- file: prose.md -->
The game's own display, drawn from its pictures at the places its program puts them on a page 640 by 480. Where E4 goes and how long it stays, and how fast S1 flashes, are assumed.
