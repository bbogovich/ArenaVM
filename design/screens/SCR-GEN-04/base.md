---
id: SCR-GEN-04
title: Setup
status: active
version: 0.1.0
rev: 0
maturity: stub
area: GEN
hash: bd0f14fbaada
serves: [F-GEN-5, F-GEN-3 (E6 E7 S2 S3)]
pins: [definition@0.4.0]
---

E1: heading | fixed | "Choose your game"
E2: explanation | fixed | ArenaVM plays games from your own copy; it holds none itself
E3: game row | one for each supported game | the game's name, how much of it can be played, and where to get it
E4: shop button | the game's shop page | "Buy at GOG…", on the games that are on sale
E5: not on sale | fixed | Alice's row: she isn't sold on its own today; "Download…" opens the question about being entitled to a copy
E6: folder button | macOS's folder chooser | "Choose Folder…", for a game already on this Mac
E7: message | the last choice's result | which game was found and where, or why the folder can't be used
E8: buttons | fixed | "Quit" and "Play"; Play is off until a usable game is chosen
S1: nothing chosen: no message, Play off
S2: game found: its name and folder, Play on
S3: no supported game in the folder: the reason in red, nothing remembered, Play off
I1: entry: opening an app with no game inside that remembers no folder that exists, or with Option held
I2: E4 → the shop's page opens in the browser; the window stays
I3: E6, or a folder dropped on the window → S2 or S3
I4: E8 Play → the folder is remembered and the game starts
I5: E8 Quit → the app ends
A1: every control has a name for VoiceOver and is reached by keyboard; Return is Play, Escape is Quit
<!-- file: mockup.mockitdown -->
// Setup
VStack(alignment: .leading, spacing: 14) {
  Text("Choose your game").font(.title).id("E1")
  Text("ArenaVM plays games from your own copy. It holds none itself.").foregroundStyle(.secondary).id("E2").ref("F-GEN-5.C1")
  VStack(alignment: .leading, spacing: 10) {
    HStack {
      Text("Star Trek: Elite Force II")
      Spacer()
      Button("Buy at GOG…").id("E4").ref("F-GEN-5.AC1")
    }
    HStack {
      Text("Star Trek: Voyager – Elite Force (maps only so far)")
      Spacer()
      Button("Buy at GOG…")
    }
    HStack {
      Text("American McGee's Alice")
      Spacer()
      Text("Not sold on its own today").foregroundStyle(.secondary).id("E5").ref("F-GEN-5.C2")
      Button("Download…")
    }
  }
  .id("E3")
  Divider()
  Button("Choose Folder…").id("E6")
  Text("Elite Force II found in Games/EF2").foregroundStyle(.green).id("E7")
  HStack {
    Spacer()
    Button("Quit")
    Button("Play")
  }
  .id("E8")
}
.padding(24)
<!-- file: prose.md -->
It replaces the bare folder chooser (DLG-GEN-01), which this window opens for its folder button.
