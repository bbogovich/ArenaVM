---
id: R-EF2-008
title: The game's own screens tell what has happened
status: active
version: 0.10.15
rev: 0
page: HOME
slot: requirements
order: 99
source: [F-EF2-1]
requires: [R-GEN-003]
design: [SCR-EF2-04.E3, SCR-EF2-04.E9, SCR-EF2-04.E10, SCR-EF2-04.E11]
reverse_engineered: true
hash: 91fa4946cc72
---

C1: A thing the player takes MUST be told on the game's item screen, with its picture and the game's words for it, for two
  seconds; a newer one replaces it.
C2: When a script gives the player an objective to show, the game's sign MUST appear and stay until the objectives are looked
  at, with its words for two seconds.
C3: While a line is spoken, the speaker's head and the words MUST show on the game's screens or as a caption, as the dialog
  text setting says: 0 captions only, 1 (at the start) screens for others than the player, 2 for the player too. Words the
  screen's box cannot hold MUST show a part at a time, in step with the line (assumed).
C4: Going between maps of one level MUST show the game's loading screen for that in place of the mission's (the condition is
  assumed).
C5: A choice on the options screen MUST show the value in force and take the next when chosen; the radar's way of turning
  chosen there MUST change the radar.
C6: These screens MUST NOT show over a cutscene.
V1: A thing is taken, an objective arrives or someone speaks and nothing of the game's own screens says so.
V2: A line's words end before the end of the box, or run out of it.
V3: Choosing another radar view leaves the radar as it was.
