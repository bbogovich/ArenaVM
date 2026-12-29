**Requirement.** A character who is sent somewhere stands there when it arrives, as the level's maker placed it.

**Rationale.** A walk used to be over as soon as the character was within one frame's step of its goal, where it then stood. At a
run and a slow frame that is 10 units and more. In `m6-deck8_redalert` Tuvok runs to a node beside a hatch and opens it, and
the script makes him impossible to push. More than 8 units short, he and the open leaf left less room than the player's 44
units, and the way on was closed for good (issue #92).

**Example.** Tuvok's node is at x -13544. In a game saved with him at -13532.8 the player could not pass in 14 plays of 14; with him at
-13541.9 always.

**Verification.** Unit tests walk a character to a place at four frame rates and load an old save; the red alert level is played
from both saved games and over its whole route.
