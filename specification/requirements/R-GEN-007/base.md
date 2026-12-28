---
id: R-GEN-007
title: Setup covers every game
status: active
version: 0.4.0
rev: 0
page: HOME
slot: requirements
order: 38
hash: 4b903d251e62
source: [F-GEN-5]
requires: [R-GEN-005]
constrained_by: [A-GEN-001, A-GEN-009]
design: [SCR-GEN-04]
---

C1: Setup MUST list every game that has a package in `src/games/`, from what that package declares: its label, how much of
  it is playable, and its shop page or the words that say it isn't on sale.
C2: The shop pages of Elite Force and Elite Force II MUST be their GOG pages, opened in the default browser over HTTPS and
  only when the player asks for it.
C3: The Internet Archive offer MUST stay with Alice alone and MUST keep its question about being entitled to a copy, with
  No as its default.
C4: Setup MUST recognise the chosen folder's game as R-GEN-005.C4 does, and MUST turn down a folder with no supported
  game, saying why and remembering nothing.
C5: An app with no game inside MUST open setup in place of the folder chooser alone; an app with a game inside MUST NOT.
V1: A supported game is missing from the list, or named without where to get it.
V2: A folder without a game is remembered, or a page or a download opens unasked.
<!-- file: TC-1.md -->
---
id: TC-1
title: Every package says where to get its game
verifies: [C1, C2, C3]
---

A unit test goes through the games: each has a label and either an `https://www.gog.com/` page or words for not being on sale. The set-up command prints the same list, and only Alice's entry has a download.
<!-- file: TC-2.md -->
---
id: TC-2
title: A folder is recognised or turned down
verifies: [C4]
---

Unit tests with small made-up archives: each map format gives its game; a folder with no archive, or with none of the games, gives a reason, and no path is saved.
<!-- file: TC-3.md -->
---
id: TC-3
title: What opens first
verifies: [C5]
---

A unit test of the choice between setup and game, for an app with and without a game inside and with a remembered folder; the window itself is looked at once by hand.
<!-- file: prose.md -->
**Requirement.** One setup for all games, fed by what each game's package declares.

**Rationale.** Setup named only Alice, so a new player of either Elite Force game had no lead at all (F-GEN-5).

**Verification.** Unit tests on what the packages declare and on the folder check; the window is tried by hand.
