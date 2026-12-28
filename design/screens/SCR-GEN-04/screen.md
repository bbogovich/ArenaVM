---
id: SCR-GEN-04
title: Setup
status: active
version: pending
rev: 1
maturity: draft
area: GEN
hash: 9da472be6508
serves: [F-GEN-5, F-GEN-3 (E6 E7 S2 S3)]
pins: [definition@0.6.1]
refs: [DLG-GEN-01]
---

E1: heading | fixed | "Choose your game"
E2: explanation | fixed | ArenaVM plays games from your own copy; it holds none itself
E3: game row | one for each supported game | the game's name, how much of it can be played, and where to get it
E4: shop button | the game's shop page | "Buy at GOG…", on the games that are on sale
E5: not on sale | fixed | Alice's row: she isn't sold on its own today; "Download…" opens the question about being entitled to a copy
E6: folder button | macOS's folder chooser | "Choose Folder…", for a game already on this Mac (DLG-GEN-01)
E7: message | the last choice's result | which game was found and where, or why the folder can't be used
E8: buttons | fixed | "Quit" and "Play"; Play is off until a usable game is chosen
E9: language | the chosen data's languages | a picker and "Apply Language", only for Alice data holding more than one language
E10: progress | a download or import under way | what is being done, how far along, and "Cancel"
S1: nothing chosen: no message, Play off
S2: game found: its name and folder, Play on
S3: no supported game in the folder: the reason in red, nothing remembered, Play off
I1: entry: opening an app with no game inside that remembers no folder that exists, or with Option held
I2: E4 → the shop's page opens in the browser; the window stays
I3: E6, or a folder dropped on the window → S2 or S3; an archive chosen or dropped is imported by Alice's set-up first (E10)
I6: E5 "Download…" → a macOS alert with Alice's question; "Don't Download" (the default) and "I'm Entitled, Download"
I7: E9 "Apply Language" → the language is changed, as a copy when the data is outside the app's folder
I4: E8 Play → the folder is remembered and the game starts
I5: E8 Quit → the app ends
A1: every control has a name for VoiceOver and is reached by keyboard; Return is Play, Escape is Quit
