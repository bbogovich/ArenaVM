---
id: R-EF2-004
title: A round player is held by a curve only where they touch it
status: active
version: 0.7.0
rev: 0
page: HOME
slot: requirements
order: 95
source: [F-EF2-1]
hash: 5a9af6861646
---

C1: The engine MUST stop a round body at the corner or edge of a curve's piece, as seen from above, only where the body
  reaches it: its half width from the nearest point, not where the piece's planes moved out by that width meet.
C2: Passing a corner MUST NOT let the body into the piece: every bound the engine adds is one the piece lies behind.
C3: A body that is a box MUST be stopped as before, in every game, and so MUST a round body at a brush.
C4: Whoever is behind a one-sided curve MUST still come out past its edges as through its back.
V1: A player stops, or can't slide on, beside a curve that is not within their half width of them.
V2: A player is let into a wall, a step or a pipe.
V3: One of Alice's or the first Elite Force's moves differs, or a drop past a brush's ledges ends on one.
