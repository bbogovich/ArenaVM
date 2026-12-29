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
