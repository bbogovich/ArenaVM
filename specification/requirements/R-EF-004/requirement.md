---
id: R-EF-004
title: Elite Force's level scripts run
status: active
version: 0.10.16
rev: 5
page: HOME
slot: requirements
order: 70
hash: d1737739d404
source: [F-EF-2]
requires: [R-EF-001]
---

C1: Compiled ICARUS scripts (`.ibi`) MUST be read, and every command in the data identified.
C2: A level's start, use and trigger scripts MUST run in their order, with waits, tasks and signals.
C3: Doors, movers, sounds and cameras MUST follow the scripts; a command not yet done MUST be reported once and skipped.
C4: What a script asks of a character MUST NOT hold the script up while the character can't do it.
C5: A level saved in the middle of a script MUST go on from there when loaded.
C6: A scene's camera MUST go along the track, keep the distance and fly the recorded flight its script names, and a thing given a recorded flight MUST move and turn as recorded.
C7: A map's doors, sounds, triggers and usable brushes MUST do what their entity keys say: a team's doors move together with their sound set, sound sets and groups play, a one-way trigger answers only from its side, and a usable brush the map gives to the hand or to hits answers them.
C8: Objectives, tactical notes and mission text MUST show as the scripts set them, and objectives MUST be kept in a saved game and between levels.
C9: The music, a script set for later and the slowing of time MUST follow the scripts.
C10: What a map's entity flags leave out on the skill being played MUST be absent, a script asking for the skill MUST be told it, and a level change or a saved game MUST keep it, a save without one meaning medium.
V1: A script of the game's data can't be read, or a scripted door or scene doesn't happen, or a scene is shown from elsewhere than its script says, or a script stops for good at a wait or after a load, or a door, sound, trigger or usable brush of a map ignores its keys, or an objective a script sets isn't listed or is lost over a save or a level change.
