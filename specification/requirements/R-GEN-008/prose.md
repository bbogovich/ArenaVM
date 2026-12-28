**Requirement.** One place, `src/background.rs`, decides whether a run may touch the pointer, and every hold, hide or
show goes through it.

**Rationale.** A hold disconnects the mouse from its pointer for the whole Mac even when the window is not shown
(F-GEN-6).

**Verification.** Unit tests on the decision and on the source files; the window and a drive are tried by hand.
