---
id: SCR-EF2-05
title: The warning that someone takes aim at the player
status: draft
version: pending
rev: 0
maturity: stub
area: EF2
serves: [F-EF2-1]
hash: b410a5deb774
---

E1: targeted mark | the game's targeted screen (`targeted.urc`) | its mark in the middle of the view, moving round and round, while an enemy takes aim at the player
S1: nobody takes aim: not shown
S2: an enemy takes aim at the player (`SnipeEnemy`), or a script says one does (`setenemytargeted`): shown until the shot, until it gives the aim up, or a script takes it down
S3: scene or a menu open: not drawn
I1: entry: playing a level
