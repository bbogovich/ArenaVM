**Requirement.** A level restored from a save MUST be as it was when it was saved, and the save check MUST fail when it isn't.

**Rationale.** It serves F-GEN-2. The check had counted 11 differing levels in every gate without failing it, and compared
only places and thread counts, so real losses in other levels went unseen (issue 14).

Some things start afresh on purpose: an upper-body clip, the blend between two clips, a character's drift, a weapon's
grown spread, and a character's state machine, which starts again from its first state. Held weapons and attached models are
made again on the next step. Nothing is saved during a scene, so a running scene camera is not covered.

The check sees what a save holds, what is drawn and what is solid. A kind of state that no save holds is not noticed by it.

**Verification.** It fails when: something in a level is moved, resized, stopped or lost by a load, or a loss leaves the check passing.
