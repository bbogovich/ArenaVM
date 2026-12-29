---
id: R-EF-006.CR-4
target: R-EF-006
kind: revision
version: 0.11.18
date: 2026-12-29
issue: "#105"
summary: "as built (#105): the player's line to a usable character, the transporter's glow, scripts' events, the eye's beam and the crouched height"
from: 774fba7a8de8
to: d41cfffa75e5
---

## Clauses

@ C11 insert after C10
+ A usable character of the player's side MUST be told a line by him first, and its use script run half a second later or once he has done talking; one of another side, or one who is talking, MUST be run at once.
@ C12 insert after C11
+ A character that comes by the Federation's transporter MUST glow for 4 seconds and be seen itself for the last 2 of them; one a script beams down MUST glow as long, be seen for the first 2, and then be gone.
@ C13 insert after C12
+ Each event a script sets off on a character or thing (`SET_EVENT`) MUST be shown where that is, or reported once by name if it isn't known.
@ C14 insert after C13
+ A character MUST give off the beam of its eye from when a script gives it that (`SET_BEAM`) until a script takes it, as far as the first solid thing in its way.
@ C15 insert after C14
+ A character MUST be as high while crouched as a script says (`SET_CROUCHHEIGHT`).

## Files

```diff
--- /dev/null
+++ b/TC-4.md
@@ -0,0 +1,7 @@
+---
+id: TC-4
+title: Beams, arrivals and the player's line
+verifies: [C8, C11, C12, C13, C14, C15]
+---
+
+Unit tests run made-up commands on characters in a made-up level: one is beamed down, is unseen after two seconds and gone after four, also when saved in between; one arrives out of the glow; each side arrives in its own way; every event a script can set off shows something and takes nobody else away; an eye's beam comes and goes, as long as nothing is in its way; a script's crouch height is kept. The player presses Use: his line comes first and suits the character, the script half a second later, and another side's, a talking one's and a script's own use at once. Captures of an arrival or departure and of an eye's beam are looked at.
```
