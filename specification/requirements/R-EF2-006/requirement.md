---
id: R-EF2-006
title: A character the player kept off its place goes there once they move
status: active
version: 0.9.0
rev: 0
page: HOME
slot: requirements
order: 97
source: [F-EF2-1]
requires: [R-GEN-003]
hash: c69bbad784fb
---

C1: A character whose own walk to a node ends early because the player is by that node MUST count as arrived, and MUST
  walk the rest of the way once the player is no longer in the way of it.
C2: It MUST set off only while at rest where it stopped: not in a clip a script or its machine plays, held, bound,
  hidden or dead, nor while a behaviour is walking it somewhere.
C3: At the node it MUST stand turned as it stood before it set off.
C4: Moved from where it stopped, or sent somewhere else, it MUST NOT go to the node on this account; nor MUST one that was
  following or closing in on the player go to where the player stood.
C5: A saved game MUST keep that a character is still to go to its node.
V1: A character who can't be pushed stands for good in a doorway it was sent to stand beside, and nobody can pass.
V2: A character leaves a scene, a place it was put or a clip it was given to walk to an old node.
