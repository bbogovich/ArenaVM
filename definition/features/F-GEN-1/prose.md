**Problem.** Alice's code is still called from about 20 shared files, and the shared game loop calls Elite Force II's
rules directly, so a third game would run with rules that aren't its own.

**Change.** Each game declares what differs; shared code asks the active game. The developer: "important to keep the
supported games safely separated so not optional" (SRC-2).
