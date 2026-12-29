---
id: SCR-EF-04
title: The main menu
status: active
version: 0.1.15
rev: 0
maturity: stub
area: EF
serves: [F-EF-1]
hash: 6cd355b2a052
pins: [definition@0.6.1]
---

E1: title | fixed | the game's own "ELITE FORCE : MAIN MENU" lettering, big, at the top right
E2: buttons | titles from the game's button texts | the game's own bar with its round end, black small letters; the one under the pointer or the controller's mark is lit
E3: frame | the game's own corner and edge pictures | an orange bar at the left, a bracket in violet, red and orange around the map
E4: map | the game's picture of the galaxy | 256 by 256 inside the bracket
E5: map list button | fixed, "MAP LIST", ArenaVM's own | opens the list of maps (SCR-GEN-01), for testing
S1: main: NEW GAME, LOAD GAME, CONFIGURE, EXIT PROGRAM, MAP LIST
S2: in play: RESUME GAME, SAVE GAME, LOAD GAME, CONFIGURE, MAIN MENU, QUIT GAME, over the stopped level
S3: skill: the game's three skill names as buttons, each with its note under it, and BACK
I1: entry: the start film's end, or MAIN MENU in play (S1); Escape or the controller's Start in play (S2)
I2: NEW GAME → S3; a skill there → the campaign's first level on that skill
I3: LOAD GAME, SAVE GAME, CONFIGURE → SCR-EF-05
I4: RESUME GAME, or Escape or Start in S2 → the level goes on
I5: MAIN MENU → S1; EXIT PROGRAM and QUIT GAME → the program ends
I6: Escape, or the controller's B, in S3 → back to S1
A1: mouse, keyboard (arrows and Enter) and controller
<!-- file: mockup.mockitdown -->
// The main menu, 640 by 480
ZStack(alignment: .topLeading) {
  Color.black.frame(width: 640, height: 480)
  Text("ELITE FORCE : MAIN MENU").font(.title).foregroundStyle(.orange).offset(x: 240, y: 20).id("E1")
  Group {
    Text("NEW GAME").font(.caption).bold().foregroundStyle(.black).frame(width: 130, height: 18, alignment: .leading).background(Capsule().fill(Color(red: 0.65, green: 0.56, blue: 0.78))).offset(x: 129, y: 62)
    Text("LOAD GAME").font(.caption).bold().foregroundStyle(.black).frame(width: 130, height: 18, alignment: .leading).background(Capsule().fill(Color(red: 0.65, green: 0.56, blue: 0.78))).offset(x: 129, y: 86)
    Text("CONFIGURE").font(.caption).bold().foregroundStyle(.black).frame(width: 130, height: 18, alignment: .leading).background(Capsule().fill(Color(red: 0.65, green: 0.56, blue: 0.78))).offset(x: 129, y: 109)
    Text("EXIT PROGRAM").font(.caption).bold().foregroundStyle(.black).frame(width: 130, height: 18, alignment: .leading).background(Capsule().fill(Color(red: 0.65, green: 0.56, blue: 0.78))).offset(x: 305, y: 109)
  }.id("E2")
  Text("MAP LIST").font(.caption).bold().foregroundStyle(.black).frame(width: 130, height: 18, alignment: .leading).background(Capsule().fill(Color(red: 0.65, green: 0.56, blue: 0.78))).offset(x: 481, y: 86).id("E5")
  Rectangle().fill(.orange).frame(width: 47, height: 186).offset(x: 30, y: 203).id("E3")
  RoundedRectangle(cornerRadius: 16).stroke(Color(red: 0.31, green: 0.27, blue: 0.38), lineWidth: 16).frame(width: 366, height: 208).offset(x: 104, y: 192)
  Text("map of the galaxy").foregroundStyle(.secondary).frame(width: 256, height: 208).border(.gray).offset(x: 168, y: 192).id("E4")
}
<!-- file: prose.md -->
The first Elite Force's own main menu, after its start film and in play, drawn on a 640 by 480 page from the game's pictures, letters and button texts.
The places, sizes and colours of the buttons and the frame are read from `efuix86.dll`, not run. Where the title stands is assumed.
Left out, as ArenaVM can't do them: VOYAGER CREW, CREDITS, VIRTUAL VOYAGER, MODS and Holomatch, and the map's clickable places.
The pictures are not reproduced here: the mockup shows where they go.
