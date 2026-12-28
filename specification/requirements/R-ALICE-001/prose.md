**Requirement.**

- With Alice's data, the engine MUST run Looking Glass's game loop from her package, except to extract.
- When run with `--validate-all`, the engine MUST read every map, build its collision, read every image and material, and end with `PASS`, or fail.
- The player's ledge catching and hanging MUST apply to Alice and to no other game.
- Alice's saves MUST be written in format 12 and MUST be read from formats 1 to 12 (M-ALICE-001).

**Rationale.** It serves F-ALICE-1: Alice stays as Looking Glass made her while the engine grows into other games.

**Verification.** It fails when:

- Alice's data opens in the shared loop, or `--validate-all` passes a map that can't be read.
- Another game's player hangs from a ledge, or a save Looking Glass made no longer loads.
