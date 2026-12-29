# Screens

### DLG-EF2-01 Delete a saved game? { #dlg-ef2-01 }

**Kind:** — · **Use cases:** [UC-EF2-02](use-cases.md#uc-ef2-02) · **Status:** draft

**Purpose.** The game's own question before a save is deleted. It is asked for every save, `quick` and `auto` included.

**Mockup.**

```mockitdown
// Delete a saved game?
Card("The game's own question, over the dimmed load or save screen (frame drawn from its own data)") {
  VStack(alignment: .leading, spacing: 12) {
    Text("(the game's question)").id("E1")
    Text("save002").bold().foregroundStyle(.yellow).id("E2")
    Button("Delete").id("E3")
    Button("Cancel").id("E4")
  }
}
```

**States.**

- asking: no button is current until the arrows, Enter or the controller choose one, so the press that opened the question can't answer it

**Elements.**

| Element | Content source | Behaviour |
|---|---|---|
| question | the game's own words | on the game's own screen for it, over the load or save screen, which is dimmed |
| save's name | the save on the list's current row | under the question, in yellow; added by ArenaVM, as the game's screen doesn't say which save |
| Delete button | the game's own | deletes that save |
| Cancel button | the game's own | goes back to the list |

**Entry and exit.**

- entry: the Delete button of the load or save screen, with a save on the current row (SCR-EF2-03.E6)
- Delete → the save's file, and what a write cut short left of it, are removed, and nothing else; the list is back without it
- Delete, when the save can't be removed → the list is back, and says so (SCR-EF2-03.E4)
- Cancel, Esc or B → the list is back on the same row, and nothing is deleted
- Up and Down, or the controller, move between the buttons, and Enter or A presses the current one; or a click presses one

### DLG-GEN-01 Game folder chooser { #dlg-gen-01 }

**Kind:** — · **Use cases:** [UC-GEN-01](use-cases.md#uc-gen-01), [UC-GEN-05](use-cases.md#uc-gen-05) · **Status:** draft

**Purpose.** Setup's folder button.

**Mockup.** _To draw._

**States.**

- shown: over setup (SCR-GEN-04)
- cancelled: setup stays as it was

**Elements.**

| Element | Content source | Behaviour |
|---|---|---|
| prompt | fixed | "Choose the folder you copied your game into, or a .7z or .zip archive of it.", in macOS's file chooser |

**Entry and exit.**

- entry: setup's folder button (SCR-GEN-04 E6)
- choosing a folder → setup says what it holds (SCR-GEN-04 S2 or S3); choosing an archive → Alice's set-up imports it first

### SCR-EF2-01 Additions to the Controls screen { #scr-ef2-01 }

**Kind:** — · **Use cases:** [UC-EF2-01](use-cases.md#uc-ef2-01) · **Status:** draft

**Purpose.** Only these two are ArenaVM's; the screen around them is the game's (UXD-1).

**Mockup.**

```mockitdown
// Additions to the Controls screen
Card("The game's Controls screen (drawn from its own data)") {
  VStack(alignment: .leading, spacing: 10) {
    Text("Gameplay tab: the game's list of commands, then ArenaVM's row").foregroundStyle(.secondary)
    Row("Debug Dump", detail: "F8").id("E2")
    Divider()
    Text("Attack/Look tab: below the game's list").foregroundStyle(.secondary)
    Toggle("Invert Look", isOn: false).id("E1").ref("F-EF2-2.C2")
  }
}
```

**States.**

- Attack/Look tab: E1 is shown
- another tab: E1 is hidden

**Elements.**

| Element | Content source | Behaviour |
|---|---|---|
| Invert Look | setting `m_invert_pitch`, the same one Game Options' Invert Mouse box sets | a checkbox on the Attack/Look tab, low on the left; turns looking up and down around for mouse and right stick; off at first |
| Debug Dump | binding | a last row in the Gameplay tab's list of commands, rebound as the game's own rows are; F8 at first |

**Entry and exit.**

- entry: the game's Controls screen, from the main menu or the game menu
- a click on E1 → the box changes, with the game's click sound

### SCR-EF2-02 Additions to the Game Options screen { #scr-ef2-02 }

**Kind:** — · **Use cases:** [UC-EF2-01](use-cases.md#uc-ef2-01) · **Status:** draft

**Purpose.** Two boxes near the bottom left of the game's screen, in its own letters.

**Mockup.**

```mockitdown
// Additions to the Game Options screen
Card("The game's Game Options screen (drawn from its own data)") {
  VStack(alignment: .leading, spacing: 8) {
    Spacer()
    Toggle("Developer overlay while Caps Lock is on", isOn: true).id("E1")
    Toggle("Play the tricorder's puzzles (off: hold Use)", isOn: true).id("E2").ref("F-EF2-2.C2")
  }
  .frame(height: 160)
}
```

**States.**

- each box ticked or clear, as the setting was last left

**Elements.**

| Element | Content source | Behaviour |
|---|---|---|
| "Developer overlay while Caps Lock is on" | setting `arenavm_overlay` | checkbox, on at first |
| "Play the tricorder's puzzles (off: hold Use)" | setting `arenavm_puzzles` | checkbox below E1, on at first; off, holding Use works a puzzle and no puzzle screen opens |

**Entry and exit.**

- entry: the game's Game Options screen
- a click on a box → it changes and applies at once, with the game's click sound

### SCR-EF2-03 Saved games on the load and save screens { #scr-ef2-03 }

**Kind:** — · **Use cases:** [UC-EF2-02](use-cases.md#uc-ef2-02) · **Status:** draft

**Purpose.**

ArenaVM's own list on the game's frame, worked by the game's own Load, Save and Delete buttons; the game's
thumbnails and descriptions are not filled. A click only chooses, as in the game's own list, because the mouse has to
cross other rows to reach the buttons. Saving over a save doesn't ask.

**Mockup.**

```mockitdown
// Saved games on the load and save screens
VStack(alignment: .leading, spacing: 16) {
  Card("The game's Load or Save screen, more than twelve saves (frame drawn from its own data)") {
    VStack(alignment: .leading, spacing: 8) {
      Text("1 to 12 of 16").foregroundStyle(.secondary).id("E3")
      Text("New save: save015 (save screen only)").id("E2")
      VStack(alignment: .leading, spacing: 8) {
        Text("quick")
        Text("auto").bold().foregroundStyle(.yellow)
        Text("save014")
        Text("save013")
        Text("… twelve rows in all")
      }
      .id("E1").ref("F-GEN-2.C1")
      Text("Can't load auto: it can't be read").foregroundStyle(.orange).id("E4")
      Button("Delete").id("E6")
      Button("Load (on the save screen, Save)").id("E5").ref("F-GEN-2.C1")
    }
  }
  Card("The Load screen with no saves") {
    VStack(alignment: .leading, spacing: 8) {
      Text("No saved games")
      Text("Delete").foregroundStyle(.secondary)
      Text("Load").foregroundStyle(.secondary)
    }
  }
}
```

**States.**

- populated: one row is current, and yellow, whichever of the keyboard, the mouse and the controller is in use; the first row when the screen opens
- empty: the load screen says "No saved games" where the first row would be, in the menu's letters
- a pick or a deletion failed: E4 shows, and the list stays open on the same row

**Elements.**

| Element | Content source | Behaviour |
|---|---|---|
| save list | the saves on this computer, newest first | twelve rows of names at a time on the game's load or save screen, the same from the main menu and in a level; a longer list scrolls |
| new save row | the first unused `save001`, `save002`, … | on the save screen only, first in the list, as "New save: <name>" |
| place in the list | which rows show, of how many | above the list, as "5 to 16 of 16", only when there are more than twelve |
| message | why the save picked was not loaded, or the save chosen not deleted | under the list, in orange, as "Can't load <name>: it can't be read" or "Can't load <name>: its level isn't in the game", or "Can't delete <name>:" and "it isn't there any more", "it isn't allowed" or "its file can't be removed"; gone when the screen is opened again |
| Load or Save button | the game's own | on the load screen Load, on the save screen Save; acts on the current row; Load is grey and can't be reached when there are no saves |
| Delete button | the game's own | on both screens; asks about the save on the current row (DLG-EF2-01); grey, and can't be reached, when there is none, as on the new save row |

**Entry and exit.**

- entry: the game's Load or Save screen, from the main menu or in a level
- Enter or the controller's A on the current row, a double click on a row (two clicks within half a second), or the Load or Save button → load that save, or save under that name, replacing one of the same name without asking; the menus close
- Up and Down, or the controller, move the current row, and go round from either end to the other; a click makes a row current, and passing over one doesn't, so the mouse can cross the list to the buttons
- Esc or B → back
- the list scrolls to keep the current row showing; the mouse wheel scrolls it a row at a time
- Right → from the list to the screen's buttons, where the arrows move and Enter or A presses; Left → back to the list
- Delete → DLG-EF2-01; once the save is deleted the list is back without it, and the row that takes its place is current

### SCR-EF2-04 ArenaVM's marks over the game in play { #scr-ef2-04 }

**Kind:** — · **Use cases:** [UC-EF2-02](use-cases.md#uc-ef2-02), [UC-EF2-03](use-cases.md#uc-ef2-03) · **Status:** draft

**Purpose.** What the engine draws itself; the health, ammunition and other panels are the game's HUD (UXD-1).

**Mockup.**

```mockitdown
// ArenaVM's marks over the game in play
VStack(spacing: 14) {
  HStack {
    Text("Game saved").foregroundStyle(.yellow).id("E1")
    Spacer()
    VStack { Image(systemName: "dot.radiowaves.left.and.right"); Text("Resonance beacon") }.id("E8")
  }
  HStack {
    VStack { Image(systemName: "person.crop.square"); Text("speaker") }
    Text("Spoken words, a part at a time").padding(8).border(.orange)
  }
  .id("E11")
  HStack {
    HStack { Image(systemName: "shield"); Text("Picked up 10 Shielding") }.id("E9")
    Spacer()
    HStack { Image(systemName: "list.bullet.clipboard"); Text("Objectives updated") }.id("E10")
  }
  Card("Objectives") {
    VStack(alignment: .leading, spacing: 6) {
      Text("[done] An objective").foregroundStyle(.green)
      Text("An objective")
      Text("[failed] An objective").foregroundStyle(.red)
    }
  }
  .id("E2")
  HStack { Spacer(); Text("-  +  -").id("E6"); Spacer(); HStack { Text("[  thing  ]"); Text("Its description") }.foregroundStyle(.cyan).id("E4") }
  ProgressView(value: 0.4).id("E5")
  Text("A spoken line, captioned while it plays.").id("E3")
  VStack(spacing: 4) {
    Text("[other weapon of the group]")
    HStack(spacing: 8) { Text("1"); Text("[ weapon in hand ]").padding(6).border(.orange); Text("3  4  5  6") }
  }
  .id("E12")
  Text("(red tint over the view when hurt)").foregroundStyle(.red).id("E7")
}
.padding(16)
```

**States.**

- nothing to report: only the game's own HUD is over the view
- scene: the marks of play (crosshair, flash) the game's screens E9 to E11 and the weapon bar (E12) are not drawn
- between maps of one level: the game's within-level loading screen

**Elements.**

| Element | Content source | Behaviour |
|---|---|---|
| notice | the last thing to report | one line in gold, top left, for a few seconds: controller connected or disconnected, "Game saved", "Can't save during a scene or a puzzle", "Save failed: <reason>", "No saved game to load", "Objectives updated  (Tab)" where the game has no objective screens of its own, or where a debug dump went |
| objectives | the level's shown objectives | while Tab is held: the view darkened, "Objectives", a row each, "[done]" in green or "[failed]" in red before those that are |
| caption | the spoken line's text from the game's dialogue files | centred above the status panels, wrapped to most of the width, while the line plays; not where the game's own speaker screens show it (E11) |
| identification frame | the player looks at a thing the game's database shows one for | the game's frame stretched round the thing, in its kind's colour, fading in and out; its description beside it, typed out, longer while the tricorder's fire is held |
| hold bar | progress of a puzzle solved by holding | a blue bar below the centre |
| crosshair | a weapon is out and no menu is open | four short white lines at the centre |
| hit flash | the player is hurt | the view tinted red for a moment |
| radar | playing | the game's own radar screen, top right: the full one with its frame and the chosen thing's name while the tricorder is in hand, else the plain one from above, with enemies only |
| item taken | a thing is taken | the game's item screen at the left: its picture and "Picked up …", for two seconds |
| objectives sign | a script gives an objective to show | the game's sign until the objectives are looked at, its words for two seconds |
| speaker | someone speaks, as the dialog text setting says | the game's screens: the speaker's head top left, the words in their frame at the top, a part at a time if too long for it |
| weapon bar | the player changes weapon | the game's selection bar at the bottom for two seconds: the groups' numbers in a row, the weapon in hand in its frame and, above it, the others of its group |

**Entry and exit.**

- entry: playing a level
- Tab or Back held → E2; released → gone

### SCR-EF2-05 The warning that someone takes aim at the player { #scr-ef2-05 }

**Kind:** — · **Use cases:** — · **Status:** stub

**Purpose.** The screen is the game's own; ArenaVM shows it over the view of play. Elite Force II only.

**Mockup.**

```mockitdown
// The warning that someone takes aim at the player
VStack {
  Spacer()
  Image(systemName: "scope").foregroundStyle(.red).id("E1")
  Spacer()
}
.padding(40)
```

**States.**

- nobody takes aim: not shown
- an enemy takes aim at the player (`SnipeEnemy`), or a script says one does (`setenemytargeted`): shown until the shot, until it gives the aim up, or a script takes it down
- scene or a menu open: not drawn

**Elements.**

| Element | Content source | Behaviour |
|---|---|---|
| targeted mark | the game's targeted screen (`targeted.urc`) | its mark in the middle of the view, moving round and round, while an enemy takes aim at the player |

**Entry and exit.**

- entry: playing a level

### SCR-EF-01 The display in play { #scr-ef-01 }

**Kind:** — · **Use cases:** — · **Status:** draft

**Purpose.** The game's own display, drawn from its pictures at the places its program puts them on a page 640 by 480. Where E4 goes and how long it stays, and how fast S1 flashes, are assumed. E6 and E7 are ArenaVM's own marks, not the game's screens (#57). The scan lines and the scrolling of E8's bars are not reproduced.

**Mockup.**

```mockitdown
// Elite Force's display in play; the game's own pictures stand where the bars and figures are
VStack(spacing: 14) {
  Text("(the view)")
  HStack {
    VStack { Text("|"); Text("- |"); Text("|") }
    Spacer()
    Text("(scope: dark rim)")
    Spacer()
    VStack(alignment: .trailing) { Text("34881"); Text("| -"); Text("|") }
  }
  .id("E8")
  Card("Objectives") {
    VStack(alignment: .leading, spacing: 6) {
      Text("[done] An objective").foregroundStyle(.green)
      Text("An objective too long for the width goes on to a second row")
      Text("[failed] An objective").foregroundStyle(.red)
    }
  }
  .id("E6")
  Text("A notice or a scrolling text the level's script put up.").id("E7")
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
```

**States.**

- health under 25: E1 is red and flashes
- a weapon that needs no ammunition: E3 is hidden
- scene or menu: the display is hidden
- zoomed: E8 shows and the view is narrower

**Elements.**

| Element | Content source | Behaviour |
|---|---|---|
| health | the player's health, a figure and a bar, 100 when full | lower left, in the game's own pictures and orange; lit for a moment as it rises |
| armour | the player's armour, a small figure and a bar, 100 when full | under E1, in violet |
| ammunition | what the weapon held can draw on, a figure and a bar against the most that can be carried | lower right, in the colour of its kind: blue for Starfleet's, pink for the crystals, yellow for the phaser's; the figure lit for a moment as it changes |
| weapons carried | an icon each, in the game's order, the one in hand framed | a row above the foot of the screen, in the middle, for 1.4 s after a change |
| weapon in hand | the weapon held, with its movement for a shot and for being taken out | in front of the view, behind the display |
| objectives | the level's shown objectives and tactical notes | while Tab is held: the view darkened, "Objectives", a row each, long ones wrapped, "[done]" in green or "[failed]" in red before those that are |
| mission text | what a script says to read | centred over the view: a short notice for a few seconds, a long one rolling up a few lines at a time during its scene |
| scope | the game's dark rim, its two gauges with their scrolling bars, a mark on each that draws to the middle as the view closes, and the figure it reads | over the view while zoomed, under the figures of E1 to E3 |

**Entry and exit.**

- entry: playing a level
- the weapon keys or the wheel → another weapon comes out and E4 shows
- Tab or Back held → E6; released → gone
- the zoom key held → the view closes in under E8 (S4); released → it stays; pressed again → it leaves

### SCR-EF-02 Choose the skill { #scr-ef-02 }

**Kind:** — · **Use cases:** [UC-GEN-02](use-cases.md#uc-gen-02) · **Status:** stub

**Purpose.**

Shown by the first Elite Force between its list of maps and the level: the skill decides which of a map's entities are there.
The names are the game's; which of them goes with which of the three skills is read from their order (assumed).
The game's own menu also offers "EASY, FOR CADETS", the first skill with more health; it is not offered here.

**Mockup.**

```mockitdown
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
```

**States.**

- populated: three skills, one of them selected

**Elements.**

| Element | Content source | Behaviour |
|---|---|---|
| heading | fixed | "Choose the skill" |
| hint | fixed, with the map picked | "For <map>. Up/Down or wheel, Enter to start, Escape to go back" |
| skills | the names and notes of the game's own button texts, "Easy", "Medium", "Hard" where the data has none | three rows, easiest first, each a name with its note under it |
| selected skill | the skill played or chosen last, at first the second | its name in yellow, the others light grey |

**Entry and exit.**

- entry: a row picked on the list of maps (SCR-GEN-01) in a game that asks for the skill
- Up, Down or the wheel → the selection moves and stops at both ends
- Enter or a click on a row → the map loads on that skill (SCR-GEN-02)
- Escape or Backspace → back to the list of maps

### SCR-EF-03 A film { #scr-ef-03 }

**Kind:** — · **Use cases:** — · **Status:** stub

**Purpose.**

Shown by the first Elite Force as a player starts it, and where a level's script plays one of the game's films. No hint names the key that skips it, as with
scenes. A film that can't be read is not shown, and the game goes on.

**Mockup.** _To draw._

**States.**

- from black: the first picture grows bright over a second, without sound, if the script asks for it
- playing: the pictures and their sound; the level stands still, nothing else is drawn
- to black: the last picture grows dark over a second, if the script asks for it

**Elements.**

| Element | Content source | Behaviour |
|---|---|---|
| picture | the film the game shows as it starts, or a level's script plays | as large as the window allows in its own shape, black around it |

**Entry and exit.**

- entry: a level's script plays a film, or the game starts (before its menu or list of maps)
- the film's end → the level goes on where it stood; after the start film, the menu or list of maps
- Escape or the controller's Start, once 1.2 seconds have passed → the same, at once

### SCR-GEN-01 List of maps { #scr-gen-01 }

**Kind:** — · **Use cases:** [UC-GEN-02](use-cases.md#uc-gen-02), [UC-GEN-03](use-cases.md#uc-gen-03) · **Status:** draft

**Purpose.** A plain list on a dark background, in the engine's built-in letters.

**Mockup.**

```mockitdown
// List of maps
VStack(alignment: .leading, spacing: 10) {
  Text("ArenaVM: choose a map").font(.title).id("E1").ref("F-EF-1.C1")
  Text("Up/Down or wheel, Enter to open, type to filter: ").foregroundStyle(.secondary).id("E2")
  VStack(alignment: .leading, spacing: 6) {
    Text("New Game (first Elite Force)")
    Text("folder/map_one")
    Text("folder/map_two (selected, yellow)").bold().foregroundStyle(.yellow).id("E4")
    Text("map_three")
    Text("map_four")
  }
  .id("E3")
}
.padding(24)
```

**States.**

- populated: every map, the first row selected; opened from a map, that map is selected
- filtered: only names containing the typed text; if the selected one drops out, the first that remains is selected
- nothing matches: an empty list, and Enter does nothing

**Elements.**

| Element | Content source | Behaviour |
|---|---|---|
| heading | fixed | "ArenaVM: choose a map" |
| hint and filter | typed text | "Up/Down or wheel, Enter to open, type to filter: " followed by what has been typed; letters are taken as lower case, Backspace removes one |
| map list | in a game that asks for the skill and has its campaign's first map, "New Game" first; then every map in the data, those in folders with their path | one name a row, as many as fit, scrolled to keep the selected one near the middle; a click opens a row |
| selected map | selection | drawn in yellow, the others in light grey |

**Entry and exit.**

- entry: start-up on data with no main menu and no `--map`; backquote in developer mode
- Up, Down or the wheel → the selection moves and stops at both ends
- Enter or a click → the map loads (SCR-GEN-02); in a game that asks for the skill, the skill is asked first (SCR-EF-02), "New Game" standing for the campaign's first map; from the backquote key no skill is asked
- there is no way back without opening a map; closing the window ends the app

### SCR-GEN-02 Map view and developer line { #scr-gen-02 }

**Kind:** — · **Use cases:** [UC-GEN-02](use-cases.md#uc-gen-02), [UC-GEN-03](use-cases.md#uc-gen-03) · **Status:** draft

**Purpose.** The view every map is judged in. A game's own HUD is drawn over it where its data brings one (UXD-1).

**Mockup.**

```mockitdown
// Map view and developer line
VStack(alignment: .leading, spacing: 8) {
  Text("map_name  (3/104)  0 0 0  60 fps  walking   ` maps  [ ] next  V walk/fly  Hold Return hurry  F2 fullbright  T material  F6 export").font(.caption).id("E2")
  Text("Exported to Documents/ArenaVM Exports/q3").foregroundStyle(.yellow).id("E3").ref("F-GEN-4.AC3")
  Card {
    VStack {
      Spacer()
      Text("The loaded map").foregroundStyle(.secondary)
      Spacer()
    }
    .frame(height: 320)
  }
  .id("E1").ref("F-EF-1.C1")
}
.padding(12)
```

**States.**

- walking: on foot with collision, by the game's movement keys
- flying: W and S along the view, A and D sideways, Q and E down and up, Shift faster; the start state where there is no room to stand or with `--fly`
- developer mode off: no developer line; the backquote, bracket and Return keys do nothing for it

**Elements.**

| Element | Content source | Behaviour |
|---|---|---|
| view | the loaded map | the whole window, through the player's eyes or the free camera |
| developer line | map name, its number of all, camera position, frames a second, walking or flying | in developer mode only, top left in white, followed by "` maps  [ ] next  V walk/fly  Hold Return hurry  F2 fullbright  T material  F6 export" |
| status line | the last developer action | yellow under the developer line: "No room to stand here", "Exported to <folder>", "Export failed: <reason>" or "The script asked for a map that isn't there: <name>"; it stays until another replaces it |

**Entry and exit.**

- entry: a map chosen in SCR-GEN-01, `--map`, or a level change
- F1 → developer mode on or off
- V → walk or fly; F2 → lighting off or on; F6 → export the map; T → print the materials in view to the terminal
- in developer mode: backquote → SCR-GEN-01; `]` and `[` → the next and previous map, started afresh; Return held → scripts and world run 8 times as fast
- Esc → the game menu where the data has one (during a skippable scene it skips the scene instead); otherwise it releases or takes back the mouse

### SCR-GEN-03 State of play overlay { #scr-gen-03 }

**Kind:** — · **Use cases:** [UC-GEN-03](use-cases.md#uc-gen-03) · **Status:** draft

**Purpose.** A dark box of light green text at the top left, under the developer line.

**Mockup.**

```mockitdown
// State of play overlay
VStack(alignment: .leading) {
  Card {
    VStack(alignment: .leading, spacing: 4) {
      Text("ArenaVM 0.0.0  ef2  map name  60 fps  16.7 ms  surfaces 0  tris 0  draws 0  cluster 0").id("E1")
      Text("feet 0 0 0  yaw 0  pitch 0  velocity 0 0 0  grounded").id("E2")
      Text("(what the level reports around the player)").id("E3")
      Text("script threads: 2").id("E4")
      Text("menus: none").id("E5")
    }
    .font(.caption)
    .padding(8)
  }
}
.padding(12)
```

**States.**

- shown: while Caps Lock is on and the overlay is allowed, which it is unless cleared on Game Options
- hidden: otherwise

**Elements.**

| Element | Content source | Behaviour |
|---|---|---|
| header | engine version, game, map | with "(paused)" when paused, then frames a second, frame time, surfaces, triangles, draws and map cluster |
| player line | the player or camera | feet, facing, speed, grounded or airborne, crouched and ladder; or "flying at" with position and facing |
| world lines | the level | what the level reports about what is around the player |
| script threads | the level script | their number and the first eight; "no level script" where there is none |
| menus | open screens | their names, "(script)" after those a script opened, or "none" |

**Entry and exit.**

- entry and exit: turning Caps Lock on and off
- the Debug Dump key writes a longer report, with every thread, the HUDs, settings and bindings, to a file, and a notice names the file

### SCR-GEN-04 Setup { #scr-gen-04 }

**Kind:** — · **Use cases:** [UC-GEN-01](use-cases.md#uc-gen-01), [UC-GEN-05](use-cases.md#uc-gen-05) · **Status:** draft

**Purpose.** It replaces the bare folder chooser (DLG-GEN-01), which this window opens for its folder button. Built as `macos/SetupHelper`; the rows, the download question and the verdict on a folder come from the engine.

**Mockup.**

```mockitdown
// Setup
VStack(alignment: .leading, spacing: 14) {
  Text("Choose your game").font(.title).id("E1")
  Text("ArenaVM plays games from your own copy. It holds none itself.").foregroundStyle(.secondary).id("E2").ref("F-GEN-5.C1")
  VStack(alignment: .leading, spacing: 10) {
    HStack {
      VStack(alignment: .leading) {
        Text("Star Trek: Elite Force II")
        Text("single player, still experimental").font(.caption).foregroundStyle(.secondary)
      }
      Spacer()
      Button("Buy at GOG…").id("E4").ref("F-GEN-5.AC1")
    }
    HStack {
      VStack(alignment: .leading) {
        Text("Star Trek: Voyager – Elite Force")
        Text("maps only so far").font(.caption).foregroundStyle(.secondary)
      }
      Spacer()
      Button("Buy at GOG…")
    }
    HStack {
      VStack(alignment: .leading) {
        Text("American McGee's Alice")
        Text("single player").font(.caption).foregroundStyle(.secondary)
      }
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
```

**States.**

- nothing chosen: no message, Play off
- game found: its name and folder, Play on
- no supported game in the folder: the reason in red, nothing remembered, Play off

**Elements.**

| Element | Content source | Behaviour |
|---|---|---|
| heading | fixed | "Choose your game" |
| explanation | fixed | ArenaVM plays games from your own copy; it holds none itself |
| game row | one for each supported game | the game's name, how much of it can be played, and where to get it |
| shop button | the game's shop page | "Buy at GOG…", on the games that are on sale |
| not on sale | fixed | Alice's row: she isn't sold on its own today; "Download…" opens the question about being entitled to a copy |
| folder button | macOS's folder chooser | "Choose Folder…", for a game already on this Mac (DLG-GEN-01) |
| message | the last choice's result | which game was found and where, or why the folder can't be used |
| buttons | fixed | "Quit" and "Play"; Play is off until a usable game is chosen |
| language | the chosen data's languages | a picker and "Apply Language", only for Alice data holding more than one language |
| progress | a download or import under way | what is being done, how far along, and "Cancel" |

**Entry and exit.**

- entry: opening an app with no game inside that remembers no folder that exists, or with Option held
- E4 → the shop's page opens in the browser; the window stays
- E6, or a folder dropped on the window → S2 or S3; an archive chosen or dropped is imported by Alice's set-up first (E10)
- E5 "Download…" → a macOS alert with Alice's question; "Don't Download" (the default) and "I'm Entitled, Download"
- E9 "Apply Language" → the language is changed, as a copy when the data is outside the app's folder
- E8 Play → the folder is remembered and the game starts
- E8 Quit → the app ends
