---
id: SCR-EF-05
title: Load, save and settings in the menu
status: active
version: 0.1.15
rev: 0
maturity: stub
area: EF
serves: [F-EF-1]
hash: 5d13de05c930
pins: [definition@0.6.1]
---

E1: title | the menu's page | the game's own words for it, big, at the top
E2: saved games | the saves on disk, newest first | the list ArenaVM draws on every game's screens of saves (SCR-EF2-03)
E3: buttons | LOAD or SAVE, DELETE, BACK; YES and NO when deleting | as on SCR-EF-04
E4: settings | INVERT MOUSE, ALWAYS RUN, MOUSE SPEED and CONTROLS | a mark box, a mark box, a bar to drag, a button
E5: keys | the game's commands with their keys and controller inputs | a table in the game's small font, one page of movement and one of weapons; a row picked waits for a key, Escape cancels; the names are ArenaVM's English
E6: page button | to the other page of keys | reads WEAPONS on movement, MOVEMENT on weapons
S1: load: the saves, LOAD, DELETE, BACK; "No saved games" when there are none
S2: save: a new save offered first, SAVE, DELETE, BACK
S3: delete: DELETE SAVED GAME?, the save's name, then YES and NO
S4: settings: E4 and BACK
S5: controls, movement: E5, E6 and BACK
S6: controls, weapons: E5, E6 and BACK
I1: entry: LOAD GAME, SAVE GAME or CONFIGURE on SCR-EF-04
I2: Enter, a double click or LOAD or SAVE → the save is loaded, or written
I3: BACK, Escape or the controller's B → the page before
A1: mouse, keyboard and controller
<!-- file: mockup.mockitdown -->
// Load game, and settings, 640 by 480 each
VStack(spacing: 16) {
  ZStack(alignment: .topLeading) {
    Color.black.frame(width: 640, height: 480)
    Text("LOAD GAME").font(.title).foregroundStyle(.orange).offset(x: 440, y: 20).id("E1")
    VStack(alignment: .leading, spacing: 4) {
      Text("save002").foregroundStyle(.yellow)
      Text("save001").foregroundStyle(.white)
      Text("quick").foregroundStyle(.white)
    }.offset(x: 60, y: 110).id("E2")
    Group {
      Text("LOAD").font(.caption).bold().foregroundStyle(.black).frame(width: 130, height: 18, alignment: .leading).background(Capsule().fill(Color(red: 0.65, green: 0.56, blue: 0.78))).offset(x: 129, y: 430)
      Text("DELETE").font(.caption).bold().foregroundStyle(.black).frame(width: 130, height: 18, alignment: .leading).background(Capsule().fill(Color(red: 0.65, green: 0.56, blue: 0.78))).offset(x: 305, y: 430)
      Text("BACK").font(.caption).bold().foregroundStyle(.black).frame(width: 130, height: 18, alignment: .leading).background(Capsule().fill(Color(red: 0.65, green: 0.56, blue: 0.78))).offset(x: 481, y: 430)
    }.id("E3")
  }
  ZStack(alignment: .topLeading) {
    Color.black.frame(width: 640, height: 480)
    Text("CONFIGURE").font(.title).foregroundStyle(.orange).offset(x: 440, y: 20)
    VStack(alignment: .leading, spacing: 10) {
      Text("INVERT MOUSE  [ ]")
      Text("ALWAYS RUN  [x]")
      Text("MOUSE SPEED  ----o-----")
      Text("CONTROLS")
    }.foregroundStyle(.white).offset(x: 200, y: 140).id("E4")
      Text("BACK").font(.caption).bold().foregroundStyle(.black).frame(width: 130, height: 18, alignment: .leading).background(Capsule().fill(Color(red: 0.65, green: 0.56, blue: 0.78))).offset(x: 481, y: 430)
  }
  // Delete, then the keys (movement; the weapons page is the same with its own rows)
  ZStack(alignment: .topLeading) {
    Color.black.frame(width: 640, height: 480)
    Text("DELETE SAVED GAME?").foregroundStyle(.orange).offset(x: 240, y: 200)
    Text("YES").font(.caption).bold().foregroundStyle(.black).frame(width: 130, height: 18, alignment: .leading).background(Capsule().fill(Color(red: 0.65, green: 0.56, blue: 0.78))).offset(x: 129, y: 300)
    Text("NO").font(.caption).bold().foregroundStyle(.black).frame(width: 130, height: 18, alignment: .leading).background(Capsule().fill(Color(red: 0.65, green: 0.56, blue: 0.78))).offset(x: 381, y: 300)
  }
  ZStack(alignment: .topLeading) {
    Color.black.frame(width: 640, height: 480)
    Text("CONTROLS").font(.title).foregroundStyle(.orange).offset(x: 440, y: 20)
    VStack(alignment: .leading, spacing: 2) {
      Text("COMMAND    PRIMARY    ALTERNATE    CONTROLLER")
      Text("FORWARD    W    UP    PAD LS UP")
      Text("JUMP    SPACE    ---    PAD A")
    }.font(.caption).foregroundStyle(.yellow).offset(x: 60, y: 80).id("E5")
    Text("WEAPONS").font(.caption).bold().foregroundStyle(.black).frame(width: 130, height: 18, alignment: .leading).background(Capsule().fill(Color(red: 0.65, green: 0.56, blue: 0.78))).offset(x: 129, y: 430).id("E6")
    Text("BACK").font(.caption).bold().foregroundStyle(.black).frame(width: 130, height: 18, alignment: .leading).background(Capsule().fill(Color(red: 0.65, green: 0.56, blue: 0.78))).offset(x: 481, y: 430)
  }
}
<!-- file: prose.md -->
The other pages of the first Elite Force's menu. The original's pages have many more settings; only those ArenaVM obeys are offered. Where these pages put things is assumed, apart from the buttons, which are the main menu's.
