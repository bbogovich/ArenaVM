---
id: UC-GEN-05
title: Get a game and set it up
status: active
version: 0.1.0
rev: 0
maturity: stub
area: GEN
hash: 1ccaf261c45a
serves: [F-GEN-5]
persona: all
screens: [SCR-GEN-04, DLG-GEN-01]
flow: FL-GEN-05
pins: [definition@0.4.0]
---

G1: Start playing without a game on this Mac yet.
P1: An app with no game inside.
T1: The player opens it for the first time.
S1: Setup lists the games (SCR-GEN-04).
S2: The player opens a game's shop page, buys the game and installs or unpacks it.
S3: The player chooses its folder.
S4: Setup names the game it found, and the player starts it.
X1: S1 — the player already has a copy → S3.
X2: S3 — the folder holds no supported game → setup says so and asks again.
X3: S1 — the player quits → nothing is remembered.
O1: The game runs, and the next start asks nothing.
W1: From a terminal, `--data <folder>` starts a game without setup.
