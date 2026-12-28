**Requirement.** A character the player keeps from its place finishes the walk when the player has moved off.

**Rationale.** A character's walk stops 40 units from the player, and one whose goal is where the player stands has
arrived. For a node that left the character short of it for good. In m6-deck8 Tuvok is sent to a panel beside a door.
With the player waiting there he stopped 16 to 24 units short, before the door's opening; he can't be pushed, and what was
left of the opening is narrower than the player (issue #39). How the original settles this isn't known, so the behaviour
is assumed; a walk to a node there is a walk to the node.

**Verification.** Unit tests keep a character off a node and then move the player. The recorded route of m6-deck8 passes
the door with the player where they kept Tuvok off his panel.
