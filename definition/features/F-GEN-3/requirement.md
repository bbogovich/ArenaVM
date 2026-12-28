---
id: F-GEN-3
title: A game is played from the player's own copy
status: active
version: 0.3.1
rev: 0
page: HOME
slot: features
order: 5
hash: 5176272a4419
reverse_engineered: true
---

G1: Play an old game on a current computer from the copy the player already owns.
C1: The engine reads the game's own data files where the player put them; it ships none of them.
C2: Which game the data is, the engine works out itself.
C3: The player can make a macOS app holding their copy of a game, for their own computer.
AC1: A folder holding `.pk3` archives, directly or in folders named `base` up to five levels down, is used as it is,
  without unpacking; where two archives hold the same file, the one later by name wins.
AC2: The game is chosen from the data's map format alone.
AC3: No program of the original game is run or loaded, and the repository holds no game data.
AC4: `tools/build_bundle.py --game <ef2 or alice> --data <folder>` makes an app that holds a copy of the data, opens
  without being told where it is, and carries a notice that it is for local use only.
N1: The tool can also make an app with no game inside, which asks for the folder when it first opens; this has not
  been tried. The Windows build inherited from Looking Glass has not been built since the fork.
N2: Mod folders and a mod packaging tool are planned and not built.
