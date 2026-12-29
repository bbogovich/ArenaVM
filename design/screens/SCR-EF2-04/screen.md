---
id: SCR-EF2-04
title: ArenaVM's marks over the game in play
status: active
version: pending
rev: 4
maturity: draft
area: EF2
serves: [F-EF2-1, F-EF2-2]
reverse_engineered: true
hash: 08d4020e44b1
pins: [definition@0.6.1]
---

E1: notice | the last thing to report | one line in gold, top left, for a few seconds: controller connected or disconnected, "Game saved", "Can't save during a scene or a puzzle", "Save failed: <reason>", "No saved game to load", "Objectives updated  (Tab)" where the game has no objective screens of its own, or where a debug dump went
E2: objectives | the level's shown objectives | while Tab is held: the view darkened, "Objectives", a row each, "[done]" in green or "[failed]" in red before those that are
E3: caption | the spoken line's text from the game's dialogue files | centred above the status panels, wrapped to most of the width, while the line plays; not where the game's own speaker screens show it (E11)
E4: identification frame | the player looks at a thing the game's database shows one for | the game's frame stretched round the thing, in its kind's colour, fading in and out; its description beside it, typed out, longer while the tricorder's fire is held
E5: hold bar | progress of a puzzle solved by holding | a blue bar below the centre
E6: crosshair | a weapon is out and no menu is open | four short white lines at the centre
E7: hit flash | the player is hurt | the view tinted red for a moment
E8: radar | playing | the game's own radar screen, top right: the full one with its frame and the chosen thing's name while the tricorder is in hand, else the plain one from above, with enemies only
E9: item taken | a thing is taken | the game's item screen at the left: its picture and "Picked up …", for two seconds
E10: objectives sign | a script gives an objective to show | the game's sign until the objectives are looked at, its words for two seconds
E11: speaker | someone speaks, as the dialog text setting says | the game's screens: the speaker's head top left, the words in their frame at the top, a part at a time if too long for it
E12: weapon bar | the player changes weapon | the game's selection bar at the bottom for two seconds: the groups' numbers in a row, the weapon in hand in its frame and, above it, the others of its group
S1: nothing to report: only the game's own HUD is over the view
S2: scene: the marks of play (crosshair, flash) the game's screens E9 to E11 and the weapon bar (E12) are not drawn
S3: between maps of one level: the game's within-level loading screen
I1: entry: playing a level
I2: Tab or Back held → E2; released → gone
