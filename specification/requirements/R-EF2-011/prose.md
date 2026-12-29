**Requirement.** A wall or door that is blown apart bursts where the player sees it.

**Rationale.** A brush's bounds are given in the level's own coordinates. The engine took them as measured from the brush's origin and
added the origin again, so a brush with an origin burst at twice the distance from the level's zero point (issue #95). Most
breakable brushes have no origin, and those were right.

**Example.** A brush with its middle at (1032, 0, 48) and its origin at (1000, 0, 0) burst at (2032, 0, 48).

**Verification.** A unit test breaks a brush with an origin where the map has it and again after it moved.
