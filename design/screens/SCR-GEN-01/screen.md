---
id: SCR-GEN-01
title: List of maps
status: active
version: pending
rev: 1
maturity: draft
area: GEN
serves: [F-EF-1]
reverse_engineered: true
hash: 6c6586a99ae2
pins: [definition@0.6.1]
refs: [SCR-EF-02, SCR-GEN-02]
---

E1: heading | fixed | "ArenaVM: choose a map"
E2: hint and filter | typed text | "Up/Down or wheel, Enter to open, type to filter: " followed by what has been typed; letters are taken as lower case, Backspace removes one
E3: map list | in a game that asks for the skill and has its campaign's first map, "New Game" first; then every map in the data, those in folders with their path | one name a row, as many as fit, scrolled to keep the selected one near the middle; a click opens a row
E4: selected map | selection | drawn in yellow, the others in light grey
S1: populated: every map, the first row selected; opened from a map, that map is selected
S2: filtered: only names containing the typed text; if the selected one drops out, the first that remains is selected
S3: nothing matches: an empty list, and Enter does nothing
I1: entry: start-up on data with no main menu and no `--map`; backquote in developer mode
I2: Up, Down or the wheel → the selection moves and stops at both ends
I3: Enter or a click → the map loads (SCR-GEN-02); in a game that asks for the skill, the skill is asked first (SCR-EF-02), "New Game" standing for the campaign's first map; from the backquote key no skill is asked
I4: there is no way back without opening a map; closing the window ends the app
A1: keyboard and mouse; the controller does not move this list
