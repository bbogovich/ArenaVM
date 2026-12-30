---
id: R-EF2-011
title: What breaks apart bursts where it is seen
status: active
version: 0.11.20
rev: 1
page: HOME
slot: requirements
order: 111
source: [F-EF2-1]
requires: [R-EF2-002]
hash: f3c6acf1df78
---

C1: The effect a breakable brush gives when it breaks MUST play inside the box the brush fills where it then stands, with
  or without an origin of its own, moved or not.
C2: A breakable brush whose map lists pieces for it (`debrismodel`) MUST throw them from within it as it breaks, and they
  MUST be gone a few seconds later.
C3: A breakable brush of Elite Force II MUST go off again every `wait` seconds until its `duration` is over, from another
  place in its box each time, with its effect and its pieces.
C4: Each explosion MUST harm those near it by the brush's `dmg`, less with distance, and none where `dmg` is 0.
C5: A breakable brush whose map asks for an earthquake MUST shake the view once as it breaks.
C6: A breakable brush its map does not mark as shown MUST NOT be seen or stand in the way before it breaks, unless it has
  health to be shot away.
C7: An exploding wall MUST come off when set off or hit hard enough at once, fly the way its map says, harm what it
  touches, and explode and be gone where it meets the level.
V1: The effect plays away from the brush, or outside the level, or a brush whose map lists pieces throws none.
