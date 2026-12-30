**Requirement.** The campaign runs from its first level to its last.

**Rationale.** The user would like the campaign enabled (SRC-5). It is built level by level, first the opening mission, then the rest in order.

**Verification.** It fails when a level can't be finished.

C7 to C9 were found missing by playing the first levels, and are written as built. That a squad member
stops following when told to do something else, and the health of a brush that names none (10), are assumed.

**As built, from voy1 on (#98).** A ladder is climbed only while the middle of the body is in it (C7), so one can
crawl off its side. A `ref_tag` with a target faces it, which is how most cameras of the scenes are aimed. A character sent
to a place at once waits while someone stands there. Read from the game's program without running it, except that a companion
steps out of the player's way, and how, which is assumed.

A dropped weapon (C14) is thrown a little ahead and up, as the game's program does it; that it stops where it first
lands, without a bounce, is assumed. A character asked to drop one that has no weapon drops nothing.

Any trigger with flag 128 sleeps until a `target_activate` wakes it, one that hurts, pushes or teleports as well as one that
sets things off; read from the game's program.
