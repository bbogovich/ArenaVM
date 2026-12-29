---
id: R-EF-001
title: An Elite Force app opens on its maps
status: active
version: 0.2.0
rev: 0
page: HOME
slot: requirements
order: 40
hash: 2b39186b15dc
source: [F-EF-1]
requires: [R-GEN-001]
pins: [specification@0.3.2]
---

C1: With Elite Force's data the app MUST open on a list of its maps and start the one chosen.
C2: The packaging tool MUST build an app for Elite Force from the player's own copy, named `ef`.
C3: The game MUST have its own profile, so that its saves and settings are its own.
V1: The app opens a map unasked, or shares a folder with another game.
<!-- file: TC-1.md -->
---
id: TC-1
title: Packaging and profile
verifies: [C2, C3]
---

`tools/build_bundle.py --game ef` builds and signs; a unit test tells Elite Force's data from other `IBSP` data and gives it slug `ef`.
<!-- file: TC-2.md -->
---
id: TC-2
title: First screen
verifies: [C1]
---

Launch unseen with no map named: it stays on the chooser and loads no level.
<!-- file: prose.md -->
**Requirement.** With Elite Force's data the app MUST open on a list of its maps and start the one chosen.

**Rationale.** It serves F-EF-1.

**Verification.** It fails when: the app opens a map unasked, or shares a folder with another game.
