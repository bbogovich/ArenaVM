---
id: R-EF2-007
title: The player's display shows the radar and marks what the player looks at
status: draft
version: pending
rev: 0
page: HOME
slot: requirements
order: 98
source: [F-EF2-1]
requires: [R-GEN-003]
design: [SCR-EF2-04.E4, SCR-EF2-04.E8]
reverse_engineered: true
hash: e3e121668574
---

C1: During play the game's own radar screen MUST be shown. With a weapon in hand that has a radar (the tricorder) it MUST be
  the full radar with its frame and words; without one, the plain radar seen from above, with only the kinds the game's
  database shows there (enemies).
C2: The radar MUST show each thing in the level whose kind the database shows on a radar, in that kind's colour, up to 1200
  units away, where it lies as seen by the player: ahead up, left on the left. The dead are not shown (assumed).
C3: What a script marks as a mission objective MUST show whatever its distance: with the objective's mark in reach, as an
  arrow towards it beyond.
C4: What the player looks at MUST be marked as chosen on the radar and named under it by its radar description.
C5: The nearest thing with a database entry along the player's view, not behind a wall and at most 1200 units away, MUST get
  the game's identification frame in its kind's colour while a scanner is in hand, and without one only if the database
  shows that kind's frame always.
C6: With a scanner in hand, the frame's words MUST be the thing's first description; while the scanner's fire is held on it
  the second, and after 1.5 seconds the third as well, starting again on another thing or beyond 600 units.
V1: The tutorial speaks of a radar, a green beacon or an identification overlay and there is none on the screen.
V2: A blip lies on the wrong side of the player, or an enemy has a friend's colour.
V3: A frame goes round a thing behind a wall, or round a deposit with no tricorder in hand.
