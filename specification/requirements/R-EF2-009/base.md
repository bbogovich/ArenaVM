---
id: R-EF2-009
title: A climber isn't held by a curved wall
status: draft
page: HOME
slot: requirements
order: 100
source: [F-EF2-1]
requires: [R-GEN-003]
---

C1: A player on a ladder who keeps pushing the same way MUST go on up or down past a curved wall behind it, wherever they
  took hold and whatever the frame rate.
C2: When a move meets two faces that nearly agree, the engine MUST turn it along both, in every game.
C3: The change MUST NOT let a player into a wall, and routes recorded before it MUST still play to their end.
V1: A player on a ladder stays in mid-air with nothing under them while pushing.
V2: A recorded route or one of Alice's checks that passed before fails.
<!-- file: TC-1.md -->
---
id: TC-1
title: Down a curved wall from any height
verifies: [C1, C2, C3]
---

`a_climber_isnt_held_where_two_faces_nearly_agree` in `src/movement/ladder_tests.rs`: 60 heights, three ways of pushing
and four frame rates; every fifth of a second the climber is lower and clear of the wall.
<!-- file: TC-2.md -->
---
id: TC-2
title: The training level's ladder and the recorded routes
verifies: [C1, C3]
---

`scripts/drives/ef2/ent-training1.drive` gets down the ladder at the end of the crawl every time it is played, and every
recorded route with a `climb` step, and Alice's checks, still finish.
<!-- file: prose.md -->
**Requirement.** Whoever looks down a ladder and pushes gets down it, and up it likewise.

**Rationale.** The movement keeps a list of the faces a move has met, and leaves out one that repeats a face already on
it. Two neighbouring faces of a curve can agree to within half a degree: the second was taken for a repeat, though the
move still went into it, and the body stopped. As the next move began at the same place with the same push, it stopped
for good. The ladder down in `ent-training1` held about one player in six this way (issue #85), depending on where within a
unit or so they took hold.

**Example.** On that ladder a player pushing straight at the wall used to be able to hang at some thirty places; pushing another
way freed them.

**Verification.** A unit test climbs down a curved wall from many heights at several frame rates; the stretch of the
training level is played over and over; the recorded routes with ladders and Alice's checks still pass.
