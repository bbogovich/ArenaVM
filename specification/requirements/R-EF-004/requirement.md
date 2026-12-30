---
id: R-EF-004
title: Elite Force's level scripts run
status: active
version: 0.11.24
rev: 19
page: HOME
slot: requirements
order: 70
hash: 4ba7b966ef31
source: [F-EF-2]
requires: [R-EF-001]
---

C1: Compiled ICARUS scripts (`.ibi`) MUST be read, and every command in the data identified.
C2: A level's start, use and trigger scripts MUST run in their order, with waits, tasks and signals.
C3: Doors, movers, sounds and cameras MUST follow the scripts; a command not yet done MUST be reported once and skipped.
C4: What a script asks of a character MUST NOT hold the script up while the character can't do it.
C5: A level saved in the middle of a script MUST go on from there when loaded.
C6: A scene's camera MUST go along the track, keep the distance and fly the recorded flight its script names, and a thing given a recorded flight MUST move and turn as recorded.
C7: A map's doors, sounds, triggers and usable brushes MUST do what their entity keys say: a team's doors move together with their sound set, sound sets and groups play, a one-way trigger answers only from its side, and a usable brush the map gives to the hand or to hits answers them.
C8: Objectives, tactical notes and mission text MUST show as the scripts set them, and objectives MUST be kept in a saved game and between levels.
C9: The music, a script set for later and the slowing of time MUST follow the scripts.
C10: What a map's entity flags leave out on the skill being played MUST be absent, a script asking for the skill MUST be told it, and a level change or a saved game MUST keep it, a save without one meaning medium.
C11: A door that nothing else opens (none of its team named or shot open, and none left to the player's Use) MUST open for the player or a character who walks up to it, through one volume round the whole team, and a locked one MUST stay shut.
C12: A door's speed, wait, damage and flags, one that starts open among them, MUST be this game's.
C13: A door opened on approach that shuts on someone MUST harm them by its damage and open again, unless its flags make it a crusher.
C14: A door a script turns MUST turn about its own point, solid where it is drawn.
C15: A door MUST fire its `target` as it starts to open from shut, its `opentarget` as it gets open and its `closetarget` as it gets shut; only the first door of a team has a `target` that counts.
C16: A trigger with a `target2` MUST fire it once nobody has touched it for `speed` seconds, 1 if unset, and do nothing more until then.
C17: A door with a `delay` MUST wait that many whole seconds, the team's first door's, after it is last called before it opens from shut.
C18: Skipping a scene shown by a script's camera MUST run it fast and unheard until the camera is given back, leaving the player, characters, movers, objectives and any level change as the unskipped scene would.
C19: A door MUST slide by the size of its model's bounds as the engine holds them, a unit wider each way, along its direction,
  less its `lip`, whatever of it is solid; less than nothing takes it the other way.
C20: A door, lift or thing a script moves MUST take along the player and the characters, living or dead, who stand on it.
C21: A character who can't be taken along MUST stay where they were, not put into a wall or floor, and a door or lift that
  goes by itself and would go into a living one MUST go back.
C22: A film a script plays MUST be shown whole, with its sound, while the game stands still, and the script MUST go on after it; one that can't be read MUST be passed over with a word in the log, never stop the game.
C23: A film a script gives a fade MUST take a second from black on its first picture, or a second to black on its last, and lose nothing of it.
C24: The key that skips a scene MUST end a film, but not in its first 1.2 seconds.
C25: The film the game shows as it starts MUST be shown once, when a player starts it, before its menu or list of maps, and a run
  sent to a map or a saved game, or counted in frames, MUST NOT show it unless asked.
C26: The fades a script last asked of a film MUST hold over a change of level and in a saved game, a save without them meaning none.
C27: A stasis door MUST fade away over a second when set off, let people, sight and sound through while open, and fade back,
  solid at once, when nobody is near it; one nothing names MUST open for whoever comes up to it.
C28: A stasis door that names another as its second target MUST keep it away, and once opened MUST go for good and leave the
  opening to it.
C29: A platform MUST start down, go up when stepped on or used and come down a second after it is left, or stay where a use
  puts it if its flag says so, and MUST turn back from and harm whoever is in its way.
C30: A train MUST go from corner to corner at the speeds, with the waits and the targets the corners name, and stop at one that
  names no next.
C31: A timer MUST fire its targets at its wait, give or take its random part, and be turned on and off by a use.
C32: Bobbing, turning and swinging brushes MUST move by their keys, and take along whoever stands on them.
C33: A saved game MUST keep where each of these is in what it does, and a script that moves one MUST have it to itself.
C34: Where the data's button texts have the cadet's choice, the choice of skill MUST offer it first: the first skill with the
  player's health and armour limit at 200 instead of 100, held through level changes and saved games, a save without a limit
  meaning 100.
C35: A script that sets an animation in a task and waits for the task MUST go on when the clip has gone once through, or its
  hold has run out, and MUST NOT be held up by one who lacks the clip, dies, is removed or plays something else, unless its own scripts end with it.
C36: The character a trigger is for (`NPC_targetname`) MUST NOT be taken for the trigger's own name: a script that names that
  character means the character.
C37: A name MUST mean the same one of several after a load as before it, and one who waits to come until the player isn't looking
  MUST come once.
C38: A trigger MUST go off for whoever comes into it, the player or a living character, walking or standing, unless it says whom it is
  for: the player (flag 1), characters (flag 16), one side (`team`) or, without flag 1, the one it names (`NPC_targetname`, letter
  case ignored). For anyone else it MUST NOT go off.
C39: A character that dies MUST run the script it has for dying, or, killed by the player's side, the one it has for that; with neither,
  all its scripts MUST end, and those of a character who is taken away MUST end always.
C40: A character MUST hold the head, lean, be as wide, and keep silent when used, as a script says; one gets wider only where there is room,
  and the script MUST wait for it.
C41: A character's face MUST blink and frown by itself where its head has the looks for it, hold those a script asks for as long as it says,
  and show the dead's when dead.
C42: A teleporter's glow, a crew member's beam and a hidden gun of the maps MUST start, stop, show and shoot as their keys and whatever
  uses them say, also after a load.
C43: A placed model MUST go through its frames from the start to the end a script gives, stop there or go round, and the script MUST wait
  until the end is first reached.
C44: What a script tells a character in the same moment as it has the character come MUST be done by that character once there, after what
  its own script does at once.
V1: A script of the game's data can't be read, or the cadet's choice isn't offered, or gives no higher limit, or loses it over a level change or a saved game, or a scripted door or scene doesn't happen, or a scene is shown from elsewhere than its script says, or a script stops for good at a wait or after a load, or a door, sound, trigger or usable brush of a map ignores its keys, or an objective a script sets isn't listed or is lost over a save or a level change, or a script's turn leaves a door as it was, or a door or a trigger doesn't fire what its keys name as it opens, shuts or is left alone, or a delayed door opens at once, or a door meant to open on approach doesn't, or a locked door or one a trigger, button or script opens opens by itself, or a skipped scene ends otherwise than the unskipped one, or a door or lift goes another distance than its model's size asks, or a lift leaves behind whoever stands on it, or puts a character it can't take into a wall or floor, or goes on into a living one, or a film isn't shown to its end or holds its script up for good, or a damaged one stops the game, or the start film holds up a run that didn't ask for it or is shown twice in one, or a fade is lost over a level change or a save, or a stasis door, platform, train, timer, or bobbing, turning or swinging brush stays still or does other than its keys say, or is elsewhere after a load, or a script goes on before an animation it waits for is over, or waits for ever for one that can't end, or what a script asks of a character goes to a trigger, or to another of the name after a load, or one who waited unseen comes twice after a load, or a trigger goes off for one it isn't for, or not for one it is for. It fails too if the dead or the gone go on with a script the game ends, a face, a lean or a width a script asks for doesn't show, or a teleporter's glow, a beam, a hidden gun or a model's frames don't do as they are told.
