**Requirement.** The Dock and the menu bar stay away in full screen.

**Rationale.** The user saw the Dock appear in Elite Force II on moving the mouse down.

**As built.** Ordinary full screen leaves the Dock and the menu bar on auto-hide, so a push at their edge brings
them in. While a game holds the pointer they are hidden outright; in a menu, where the pointer is free, they behave as
in any full-screen app. Cmd+Tab works in both.

**Verification.** It fails when either slides in while the player looks around.
