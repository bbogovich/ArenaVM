---
id: R-EF-003
title: Elite Force's models draw
status: active
version: 0.10.10
rev: 2
page: HOME
slot: requirements
order: 60
hash: 94b3415462ea
source: [F-EF-2]
requires: [R-EF-001]
---

C1: MD3 models placed in a map MUST draw with their skins, at their first frame, or going round
  their frames where the map marks them as animated.
C2: MDR models MUST load and animate.
C3: A character's head, upper and lower parts MUST be joined at their tags.
C4: A placed model that its map gives a box to stand in the way MUST stop the player and shots.
C5: A placed model that is used or broken MUST show the version the data has for that, and MUST set
  off what the map ties to it.
C6: A saved game MUST keep which placed models are used or broken.
C7: A turret and a cargo barrel, which name no model, MUST draw with the game's own.
V1: A placed model is missing, untextured or apart from where the map puts it.
V2: The player or a shot goes through a model that should be solid, or a broken one looks whole.
