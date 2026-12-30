---
id: R-EF-009
title: Elite Force's campaign is played through
status: active
version: 0.11.22
rev: 4
page: HOME
slot: requirements
order: 120
hash: e75c5d21618d
source: [F-EF-2]
requires: [R-EF-004, R-EF-008]
reverse_engineered: true
refs: [SCR-EF-06, SCR-EF-07]
---

C1: New Game MUST start the campaign at its first level on the chosen difficulty, from the game's own menu.
C2: A level's exit MUST lead to the level it names, with the player's weapons, health and ammunition carried over.
C3: Objectives, dialogue, subtitles and scenes MUST show and play as the scripts ask.
C4: The Hazard Team MUST follow, fight and act as the scripts ask, and MUST NOT shut the player in where the way is narrow.
C5: Saving, quick saving and the maps' autosaves MUST bring a level back as it was.
C6: Each campaign level MUST have a recorded route from its start to its exit, or a written reason it has none.
C7: A brush the maps mark as a ladder MUST be climbed like any other ladder, and MUST NOT hold a body up.
C8: A character who joins the player's squad MUST follow the player until it leaves the squad or is told to do
  something else.
C9: A brush that can break MUST break when hits have taken its health or when it is set off by name, and
  MUST then set off its targets.
C10: The game's own menu MUST offer the video, sound and credits pages (SCR-EF-06, SCR-EF-07). A setting it shows
  MUST take effect at once and be held over a restart, and it MUST offer no setting the engine can't obey.
C11: The maps' teleporters MUST take the player where they lead, facing the way the destination says, only while they
  are switched on.
C12: A script that puts a character at a place at once, asks where a character is, or picks one of several targets by
  chance MUST get what the game would give it, and a name MUST mean one who is there before one still to come.
C13: In the air the player MUST step onto a ledge a step higher once no longer rising, as the game does.
C14: A weapon a script tells a character to drop MUST lie there to be taken, in a saved game too, and taking it
MUST set off what the character names for that.
V1: A level can't be finished, or its exit leads nowhere.
