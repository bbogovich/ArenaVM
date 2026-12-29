**Requirement.** A wall or door that is blown apart bursts where the player sees it.

**Rationale.** A brush's bounds are given in the level's own coordinates. The engine took them as measured from the brush's origin and
added the origin again, so the burst played at about twice the distance from the level's zero point, often outside the level (issue
#95). All 127 breakable brushes of the game's maps have an origin.

**Example.** A brush with its middle at (1032, 0, 48) and its origin at (1000, 0, 0) burst at (2032, 0, 48).

**Verification.** A unit test breaks a brush with an origin where the map has it and again after it moved.

**Pieces.** A map's breaking brush can list piece models in `debrismodel`; the flags add metal or rock pieces, `amount` says how
many of each and `severity` how hard they are thrown. Nothing was thrown before (issue #102). How long a piece lies, how fast it
falls and how it bounces are **assumed**.
