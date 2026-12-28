**Requirement.**

- When run with `--extract map` or `--extract model`, a name or `all`, and `--out <folder>`, the engine MUST write binary glTF files of the maps, or of the models with their animations, in the folder.
- When run with `--extract files`, the engine MUST write images as PNG and copy sounds and music.
- Every export folder MUST hold `NOTICE.txt` and a `manifest.json` naming each file, its source and the source's SHA-256.
- The engine MUST export at 0.0254 metres a unit unless `--scale` says otherwise, with Z up turned to glTF's Y up.
- An export of `all` MUST report each item that fails and carry on; an export of one named item that fails MUST end in error.
- When F6 is pressed in the shared loop, the engine MUST export the current map and show where it went or why not.

**Rationale.** It serves F-GEN-4: places and characters can be used outside the game, with their origin recorded.

**Verification.** It fails when:

- An exported file doesn't open, is laid on its side, or has no notice or source recorded.
