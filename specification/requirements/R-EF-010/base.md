---
id: R-EF-010
title: Elite Force's turrets aim and fire
status: active
version: 0.11.0
rev: 0
page: HOME
slot: requirements
order: 130
source: [F-EF-2]
requires: [R-EF-003, R-EF-008]
hash: f1d188585c52
---

C1: A turret that is on MUST turn its arm and head toward an enemy within its reach that it has a clear line to.
C2: A turret facing its enemy MUST fire on it, and what it fires MUST harm as other shots do.
C3: A turret that its map starts switched off MUST NOT fire until it is switched on, and use MUST switch it on and off.
C4: A turret that has taken its health in harm MUST break: it loses its arm and head, keeps its base, bursts, sets off
  its targets and fires no more.
C5: A saved game MUST keep a turret broken, on or off, and where it was turned.
V1: A turret stands idle before the player, or a switched off or broken one fires.
V2: A turret's shots pass through the player or the walls, or it can't be broken.
<!-- file: TC-1.md -->
---
id: TC-1
title: Turrets turn and fire
verifies: [C1, C2]
---

Unit tests put the player before a made-up turret, out of its reach, unseen and on its side, and see it turn at its
speed, no further than its swing, and fire after its delay; the drive `turret-shoots.drive` is played and its capture
looked at.
<!-- file: TC-2.md -->
---
id: TC-2
title: Switched off turrets
verifies: [C3]
---

A unit test starts a turret switched off, uses it twice and counts its shots.
<!-- file: TC-3.md -->
---
id: TC-3
title: Broken turrets
verifies: [C4]
---

A unit test harms a turret to its health and sees its arm and head gone and no shot after; the drive
`turret-breaks.drive` is played and its capture looked at.
<!-- file: TC-4.md -->
---
id: TC-4
title: Saved turrets
verifies: [C5]
---

A unit test saves a level with a broken turret and finds it broken in the level loaded from it.
<!-- file: prose.md -->
**Requirement.** Elite Force's turrets guard what the maps put them to guard.

**Rationale.** Six of the campaign's maps have them (#66, left from #50).

**Verification.** It fails when: a turret stands idle before the player; a switched off or broken one fires; its shots
pass through the player or the walls; or it can't be broken.

**As built.** A turret turns at its map's speed, 30 degrees a second without one, its arm no further than 60 degrees to
either side of where the map turns its base and its head no further than 90 up or down. It reaches 512 units unless the
map says otherwise. It waits a second before its first shot, and returns to rest five seconds after losing its enemy.
The two makes differ: the Dreadnought's fires two barrels in turn, the Forge's one shot with a small burst. They were
read from the game's program without running it. Assumed: that a turret aims only at the player and characters, how much
a Forge shot harms (3), where the muzzle is, and that harm to the base counts as harm to the head. There is no
explosion picture, barrel animation or sound of the turret moving.
