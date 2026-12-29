---
id: R-EF-003
title: Elite Force's models draw
status: active
version: pending
rev: 6
page: HOME
slot: requirements
order: 60
hash: d536d32786c0
source: [F-EF-2]
requires: [R-EF-001]
---

C1: MD3 models placed in a map MUST draw with their skins, at their first frame, or going round
  their frames where the map marks them as animated.
C2: MDR models MUST load and animate.
C3: A character's head, upper and lower parts MUST be joined at their tags.
C4: A placed model that its map gives a box to stand in the way MUST stop the player and shots.
C5: A placed model that is used or broken MUST show the version the data has for that, and MUST set
  off what the map ties to it; a switch does so once.
C6: A saved game MUST keep which placed models are used or broken.
C7: A turret and a cargo barrel, which name no model, MUST draw with the game's own.
C8: A placed model, station, barrel or turret that breaks MUST show an explosion, unless its map
  quiets it, and MUST throw the pieces its material or its model names, if any; the pieces MUST NOT
  stop the player or shots, and MUST go away again.
C9: A breakable brush MUST break when its health is spent or something sets it off, MUST set off its targets, and
  MUST throw the pieces of its material and size.
C10: A turret's shot MUST be drawn from the images the game's data names for that weapon.
C11: A broken placed model that its map lets be mended MUST be whole again once the map's menders have been at it, and
  MUST then set off what the map ties to its mending.
V1: A placed model is missing, untextured or apart from where the map puts it.
V2: The player or a shot goes through a model that should be solid, or a broken one looks whole.
V3: A thing breaks with nothing shown, or its pieces stay, or stand in the way.
V4: A breakable brush stays whole, or goes without setting off its targets or throwing anything.
V5: A turret's shot is drawn as a plain disc.
