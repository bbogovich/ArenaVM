**Requirement.** A player who starts a map MUST stand on its floor where play begins: where its opening scripts put them, else at a start the map provides, except on a map whose own cause is written down.

**Rationale.** It serves F-EF-1.

**Verification.** It fails when: `--arena-walk-check` lists, with no cause of its own written down, a map for lack of room at every start, for a player who ends away from where play begins, or for leaving the map.
