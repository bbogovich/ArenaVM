---
id: R-EF-003
title: Elite Force's models draw
status: active
version: 0.2.0
rev: 0
page: HOME
slot: requirements
order: 60
hash: a3b471de6bca
source: [F-EF-2]
requires: [R-EF-001]
---

C1: MD3 models placed in a map MUST draw with their skins, at the frame the map asks for.
C2: MDR models MUST load and animate.
C3: A character's head, upper and lower parts MUST be joined at their tags.
V1: A placed model is missing, untextured or apart from where the map puts it.
<!-- file: TC-1.md -->
---
id: TC-1
title: Every model loads
verifies: [C1, C2]
---

A census loads all MD3 and MDR files in the data and reports each failure; unit tests parse small made-up files of both formats.
<!-- file: TC-2.md -->
---
id: TC-2
title: Joined parts
verifies: [C3]
---

A unit test places three parts by their tags; captures of placed characters are looked at.
<!-- file: prose.md -->
**Requirement.** MD3 models placed in a map MUST draw with their skins, at the frame the map asks for.

**Rationale.** It serves F-EF-2.

**Verification.** It fails when: a placed model is missing, untextured or apart from where the map puts it.
