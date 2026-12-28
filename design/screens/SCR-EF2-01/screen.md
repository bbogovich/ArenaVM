---
id: SCR-EF2-01
title: Additions to the Controls screen
status: active
version: 0.0.1
rev: 0
maturity: draft
area: EF2
serves: [F-EF2-2]
reverse_engineered: true
hash: dfcb3a4cae38
pins: [definition@0.3.1]
---

E1: Invert Look | setting `m_invert_pitch`, the same one Game Options' Invert Mouse box sets | a checkbox on the Attack/Look tab, low on the left; turns looking up and down around for mouse and right stick; off at first
E2: Debug Dump | binding | a last row in the Gameplay tab's list of commands, rebound as the game's own rows are; F8 at first
S1: Attack/Look tab: E1 is shown
S2: another tab: E1 is hidden
I1: entry: the game's Controls screen, from the main menu or the game menu
I2: a click on E1 → the box changes, with the game's click sound
