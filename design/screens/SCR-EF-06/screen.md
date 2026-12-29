---
id: SCR-EF-06
title: Video and sound in the menu
status: active
version: 0.1.17
rev: 0
maturity: stub
area: EF
serves: [F-EF-1]
hash: 5940b4fd4a5a
pins: [definition@0.6.1]
---

E1: title | the game's button texts (VIDEO OPTIONS on the video page, SOUND on the sound page) | big, at the top right
E2: full screen | the game's words FULL SCREEN | a mark box; takes and leaves the full screen at once
E3: video mode | the game's words VIDEO MODE | a button showing the window's size; each press takes the next of the sizes ArenaVM's other games offer
E4: effects volume | the game's words EFFECTS VOLUME | a bar from silent to full
E5: music volume | the game's words MUSIC VOLUME | a bar from silent to full
E6: mute | ArenaVM's own "MUTE ALL SOUND" | a mark box
S1: video: E1, E2, E3 and BACK
S2: sound: E1, E4, E5, E6 and BACK
I1: entry: VIDEO or SOUND on CONFIGURE (SCR-EF-05)
I2: a change is obeyed at once and kept for the next start
I3: a bar is dragged with the mouse, or moved by Left and Right of the keys or the controller while the mark is on it
I4: a full screen taken or left outside the menu (Command and Return, the window's green button) is what E2 then shows
I5: BACK, Escape or the controller's B → CONFIGURE
A1: mouse, keyboard and controller
