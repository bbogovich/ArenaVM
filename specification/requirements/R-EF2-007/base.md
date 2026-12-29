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
<!-- file: TC-1.md -->
---
id: TC-1
title: Where blips fall
verifies: [C1, C2, C3, C4]
---

`blips_lie_where_things_are_and_only_kinds_that_show_do`, `an_objective_shows_however_far` and
`a_living_character_shows_by_its_models_entry` in `src/arena/script/display.rs`;
`a_radar_from_above_has_ahead_up_and_left_left`, `the_radar_tilts_as_its_setting_says` and `a_radar_reads_its_own_keys` in
`src/arena/radar.rs`.
<!-- file: TC-2.md -->
---
id: TC-2
title: Who gets an identification frame, and its words
verifies: [C5, C6]
---

`a_frame_goes_round_what_is_looked_at_with_a_scanner_or_always_by_kind`, `a_wall_hides_what_is_behind_it` and
`a_scan_tells_more_the_longer_it_is_held` in `src/arena/script/display.rs`; `a_frame_covers_the_box_and_stays_on_the_page` in
`src/arena/radar.rs`.
<!-- file: prose.md -->
**Requirement.** The Tactical Eye Display has its radar and its identification overlay, as the training levels describe them.

**Rationale.** The second and third training levels tell the player to look for them, and neither was drawn (issue #47). What
shows, in which colour and with which words comes from the game's database; the distances and times from static reading of
the original program.

**Verification.** Unit tests hold where blips fall and who gets a frame; captures of the two training levels show both.
