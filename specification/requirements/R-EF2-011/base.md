---
id: R-EF2-011
title: What breaks apart bursts where it is seen
status: active
version: 0.11.11
rev: 0
page: HOME
slot: requirements
order: 111
source: [F-EF2-1]
requires: [R-EF2-002]
hash: 8014e16c8b96
---

C1: The effect a breakable brush gives when it breaks MUST play at the middle of the brush where it then stands, with or
  without an origin of its own, moved or not.
V1: The effect plays away from the brush, or outside the level.
<!-- file: TC-1.md -->
---
id: TC-1
title: A brush with an origin breaks
verifies: [C1]
---

`a_brush_breaks_where_it_is_drawn` in `src/arena/script/world.rs`: the effect plays at the brush's middle, and at the moved middle
once the brush has moved.
<!-- file: prose.md -->
**Requirement.** A wall or door that is blown apart bursts where the player sees it.

**Rationale.** A brush's bounds are given in the level's own coordinates. The engine took them as measured from the brush's origin and
added the origin again, so the burst played at about twice the distance from the level's zero point, often outside the level (issue
#95). All 127 breakable brushes of the game's maps have an origin.

**Example.** A brush with its middle at (1032, 0, 48) and its origin at (1000, 0, 0) burst at (2032, 0, 48).

**Verification.** A unit test breaks a brush with an origin where the map has it and again after it moved.
