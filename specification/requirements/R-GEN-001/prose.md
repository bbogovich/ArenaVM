**Requirement.** Source files outside `src/games/` MUST NOT name anything inside a game's package, except the entry point that starts a game.

**Rationale.** It serves F-GEN-1.

**Verification.** It fails when: a search of the shared files for a game's package finds nothing but the entry point.
