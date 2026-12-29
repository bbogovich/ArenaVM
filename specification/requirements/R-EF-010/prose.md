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
