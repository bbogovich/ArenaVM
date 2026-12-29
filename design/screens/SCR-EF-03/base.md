---
id: SCR-EF-03
title: A film
status: active
version: 0.1.13
rev: 0
maturity: stub
mockup: none — only the film's own picture on black; the app draws nothing of its own
area: EF
hash: 0d07750d0f5a
serves: [F-EF-2]
reverse_engineered: true
pins: [definition@0.6.1]
---

E1: picture | the film a level's script plays | as large as the window allows in its own shape, black around it
S1: from black: the first picture grows bright over a second, without sound, if the script asks for it
S2: playing: the pictures and their sound; the level stands still, nothing else is drawn
S3: to black: the last picture grows dark over a second, if the script asks for it
I1: entry: a level's script plays a film
I2: the film's end → the level goes on where it stood
I3: Escape or the controller's Start, once 1.2 seconds have passed → the same, at once
A1: keyboard and controller
<!-- file: prose.md -->
Shown by the first Elite Force where a level's script plays one of the game's films. No hint names the key that skips it, as with
scenes. A film that can't be read is not shown, and the level goes on.
