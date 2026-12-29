---
id: R-EF-004
title: Elite Force's level scripts run
status: active
version: pending
rev: 2
page: HOME
slot: requirements
order: 70
hash: 9860731d6c0f
source: [F-EF-2]
requires: [R-EF-001]
---

C1: Compiled ICARUS scripts (`.ibi`) MUST be read, and every command in the data identified.
C2: A level's start, use and trigger scripts MUST run in their order, with waits, tasks and signals.
C3: Doors, movers, sounds and cameras MUST follow the scripts; a command not yet done MUST be reported once and skipped.
C4: What a script asks of a character MUST NOT hold the script up while the character can't do it.
C5: A level saved in the middle of a script MUST go on from there when loaded.
C6: A scene's camera MUST go along the track, keep the distance and fly the recorded flight its script names, and a thing given a recorded flight MUST move and turn as recorded.
V1: A script of the game's data can't be read, or a scripted door or scene doesn't happen, or a scene is shown from elsewhere than its script says, or a script stops for good at a wait or after a load.
