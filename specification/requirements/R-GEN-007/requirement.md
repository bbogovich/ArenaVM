---
id: R-GEN-007
title: Setup covers every game
status: active
version: 0.4.0
rev: 0
page: HOME
slot: requirements
order: 38
hash: 4b903d251e62
source: [F-GEN-5]
requires: [R-GEN-005]
constrained_by: [A-GEN-001, A-GEN-009]
design: [SCR-GEN-04]
---

C1: Setup MUST list every game that has a package in `src/games/`, from what that package declares: its label, how much of
  it is playable, and its shop page or the words that say it isn't on sale.
C2: The shop pages of Elite Force and Elite Force II MUST be their GOG pages, opened in the default browser over HTTPS and
  only when the player asks for it.
C3: The Internet Archive offer MUST stay with Alice alone and MUST keep its question about being entitled to a copy, with
  No as its default.
C4: Setup MUST recognise the chosen folder's game as R-GEN-005.C4 does, and MUST turn down a folder with no supported
  game, saying why and remembering nothing.
C5: An app with no game inside MUST open setup in place of the folder chooser alone; an app with a game inside MUST NOT.
V1: A supported game is missing from the list, or named without where to get it.
V2: A folder without a game is remembered, or a page or a download opens unasked.
