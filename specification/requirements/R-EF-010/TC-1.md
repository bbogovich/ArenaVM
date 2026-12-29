---
id: TC-1
title: Turrets turn and fire
verifies: [C1, C2]
---

Unit tests put the player before a made-up turret, out of its reach, unseen and on its side, and see it turn at its
speed, no further than its swing, and fire after its delay; the drive `turret-shoots.drive` is played and its capture
looked at.
