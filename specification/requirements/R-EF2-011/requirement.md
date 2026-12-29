---
id: R-EF2-011
title: What breaks apart bursts where it is seen
status: active
version: pending
rev: 1
page: HOME
slot: requirements
order: 111
source: [F-EF2-1]
requires: [R-EF2-002]
hash: f3c6acf1df78
---

C1: The effect a breakable brush gives when it breaks MUST play at the middle of the brush where it then stands, with or
  without an origin of its own, moved or not.
C2: A breakable brush whose map lists pieces for it (`debrismodel`) MUST throw them from within it as it breaks, and they
  MUST be gone a few seconds later.
V1: The effect plays away from the brush, or outside the level, or a brush whose map lists pieces throws none.
