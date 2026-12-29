# Elite Force II: menus

ArenaVM draws the game's own menu screens, the `.urc` files under `loc/Eng/ui/` (and `ui/` for
HUD screens). They are laid out on a 640 by 480 page, scaled to the window, with the game's
bitmap fonts and string table. Text is read as Windows-1252. Mouse, keyboard arrows and the
controller's stick or d-pad all move between widgets; Enter, A or a click chooses, B or Esc goes back.
Hover and click sounds play, on the main menu as well as during play.

## Screens

| Screen | File | In ArenaVM |
|---|---|---|
| Main menu | `menu_main.urc` | Works. Shown at start-up with no level behind it |
| New game | `menu_newgame.urc` | Works; starts `ent-training1`. The chosen skill level scales the harm the player takes |
| Game menu during play | `menu_ingame_singleplayer.urc` | Works; Esc or Start opens it and pauses the game |
| Load, save, overwrite, delete | `menu_loadgame.urc`, `menu_savegame.urc` and the prompts | The first two and the question about deleting work, but list saves in ArenaVM's own simple way; saving over a save doesn't ask. See [SAVES.md](SAVES.md) |
| Controls | `menu_controls.urc` | Works: every command can be rebound. See [CONTROLS.md](CONTROLS.md) |
| Game options | `menu_gameoption.urc` (the screen calls itself `gameoptions`) | Works. Checkboxes and the sensitivity slider change the game's settings, saved to `settings.cfg`; sensitivity, Invert Mouse and Always Run take effect. ArenaVM adds a box for the developer overlay. The choices (dialog text, the radar's way of turning, crosshair, data rate) show the one in force; a click takes the next, where the original also opens a list. The radar's way of turning acts on the full radar only (the tricorder in hand). With the keys or a controller the choices are reached by going right from the row above |
| Video, advanced video, audio | `menu_video.urc`, `menu_advancedvideo.urc`, `menu_audio.urc` | Show, but their settings do nothing |
| Mission failure | `menu_missionfailure.urc` | Shown two seconds after death or a scripted mission failure; offers reload |
| Credits | The `credits` level, whose script shows `credits-*.urc` pages one after another | The pages run while the level plays (screens a script opens don't pause the game). The Main Menu button runs the level's own `exitRoutine` (`ServerThreadToRun`). Not hand-tested yet |
| Secrets, training | `menu_secrets.urc`, `menu_training.urc` | The main menu shows Secrets once `g_secretCount` is at least 1; each secret map's button is greyed out below its count (10, 20, 35, 45, 60, 70), all from the files' `cvarvisibility` and `cvarcheckdisable`. In order the buttons load `secret1`, `secret2`, `ef2_minigame2`, `zoo1`, `secret3` and `testmorph`. Training not checked |
| Loading screens | `menu_loading-*.urc`, one per mission | Shown while a level loads. The screen is chosen by the map's name cut ever shorter (`loading-m5` for `m5l1a-drull_ruins1`), then `loading`; the game code holds the real choice, so the training levels get `loading-ent` and `m6-exterior` gets `loading-m6` rather than `loading-M6ext` |
| Multiplayer (Multimatch, Solomatch, servers, bots) | `menu_multimatch.urc` and others | Not supported |

## Screens over the view during play

| Screen | File in `ui/` | In ArenaVM |
|---|---|---|
| Health, weapon energy | `healthhud.urc`, `weaphud*.urc` | Shown, bottom left and bottom right |
| Radar | `radarhud.urc` | Shown top right: the full radar with the tricorder in hand, else the plain one with enemies only |
| Tricorder view modes, scope, boss | `a_*.urc`, `zoomhud.urc`, `bosshud.urc` | Shown |
| Timers and warnings scripts open | `m*.urc`, `codehud_*.urc`, `tri_*.urc` | Shown |
| Item picked up | `itemText.urc` | Shown at the left for two seconds: the thing's picture and "Picked up 10 Shielding" in the game's words, the newest thing only. The file draws the label behind them very faintly |
| Objectives changed | `loc/Eng/ui/objectivenotify.urc`, `objectivenotifytext.urc` | Shown when a script gives an objective to show (`setobjectiveshow`): the sign stays until the objectives are looked at (Tab), the words fade after two seconds. Elite Force 2 no longer gets ArenaVM's own line |
| A speaker's face and words | `headhud.urc`, `headtexthud.urc` | Shown while someone speaks, as `ui_dialogdisplaymode` says: 0 neither, 1 (the default) others, 2 the player too; otherwise the line is a caption. A line longer than the box is shown a page at a time, in step with the sound (assumed; how the original's console scrolls isn't known) |
| Loading within a level | `sublevelLoading.urc` | Shown instead of the mission's screen between maps of one level in `global/leveldefs.txt` (the condition is assumed). ArenaVM draws it over black |
| Power-up in use | `powerup.urc` | Not shown: it counts a power-up's time down, and only multiplayer maps place power-ups or holdable items |
| Inventory | `inventoryhud.urc` | Shown for two seconds after a change of weapon: the groups' numbers in a row, the weapon in hand in its frame at full size and, above it, the others of its group (see below) |
| Name of who is aimed at | `targetNameHud.urc` | Not shown: the original wants `cg_targetedPlayerName` (multiplayer) |
| Turret | `ent-turrethud.urc` | Not shown: no script, data file, model file or name in the original's programs was found that opens it |
| "Targeted" | `targeted.urc` | Shown while an enemy takes aim at the player (`SnipeEnemy`, from the start of the aim to the shot, or until it gives it up); `setenemytargeted` puts it up or takes it down |
| Text and printed lines | `texthud.urc`, `sp_console.urc` | Never shown; the original's program opens them by name |
| Multiplayer | `mp_*.urc`, `dm_scoreboard.urc` | Not supported |

These screens are hidden with the rest of the display during cutscenes and behind menus. No rule was
found that hides the display while the view fades, so it stays over a level's black opening, as the radar does (assumed).

The frame round a thing the player looks at (`hud/identification`) isn't a screen file: ArenaVM draws it, with the thing's
description from the game's database: longer while the tricorder's fire is held on it.

### The weapon selection bar

`ui/inventoryhud.urc` gives the sizes and `global/inventory.scr` the groups and weapons. The places and the
two seconds are from reading the original's program, not from seeing it run. ArenaVM differs on purpose or
by what is not known:

- Changing weapon stays immediate. In the original, next and previous only move the highlight and fire takes it.
- The column is drawn where the program puts it, a little right of the weapon below.
- Weapons the list marks `showonlyifvalid` are left out until owned; others not owned show as empty (assumed).
- The column is always drawn; the original has a condition on it that isn't understood (assumed).
- The slide in from the bottom (`direction from_bottom 0.1`) isn't done.

The "targeted" warning is one screen for all enemies: with two taking aim, it stays while either does (the
original takes it down when either has shot, as far as its program shows).

## Commands the screens send

The screens run console commands. ArenaVM handles the ones single player needs:

| Command | Effect |
|---|---|
| `pushmenu`, `showmenu`, `popmenu`, `transitionmenu` | Open and close screens |
| `ui_addhud`, `ui_removehud` | Show and hide HUD screens |
| `globalwidgetcommand <widget> enable/disable/title` | Tabs and labels, such as on the controls screen |
| `map <name>` | Start a level |
| `ui_save`, `ui_load`, `ui_loadlastsave`, `ui_savegame` | Saves |
| `exec global/defaultcontrols.cfg` | Reset the controls |
| `disconnect`, `quit` | Leave the level, quit |

| `set`, `seta` | Change a setting (kept in `settings.cfg`) |
| `serverthreadtorun <thread>` | Sent by a button with `ServerThreadToRun`: runs that level thread |

Other commands are accepted and ignored.

## How screens are drawn

- Screens are found by the name inside the file, not the file name, so `gameoptions` and `quit`
  (in `menu_exit.urc`) open.
- Tabs that stay pressed (`staypressed`, `widgetstate armed`) show their armed colours, so the
  chosen tab on the controls screen is lit. Hover colours and image tints (`hoverfgcolor`,
  `shadercolor` and the like) are used.
- Text breaks at `\n` and wraps inside its box; text shadows are drawn.
- Widgets that move (`mwc_moveto`) move, so the scrolling credits list scrolls.
- A full-screen menu covers the world with its fill colour, black unless it names one.
- Screens the player opens pause the game; screens a level's script opens don't.

## Limits

- `RenderModel` widgets draw their TIKI model with the widget's `rendermodel`, `rendermodeloffset`,
  `rendermodelangles`, `rendermodelrotateoffset`, `rendermodelanimation` and `rendermodelfov`
  (the starfield and ship behind the menus, the player on the controls screen). Each shader layer is
  drawn in turn and added layers blend by their brightness, so glows are approximate; models aren't
  lit. `visibilityProperty` isn't read, so the ship also shows behind the screens that include it.
- The skill level scales the harm the player takes (`SkillLevel-PlayerDamage`: Easy 0.5, Normal 1, Hard 3, Very Hard 6)
  and scripts can read it.

Source: `src/arena/ui.rs`, `src/arena/viewer.rs`, `src/arena/viewer/notices.rs`, `src/arena/viewer/weapon_bar.rs`,
`src/arena/script/weapon_bar.rs`, `src/arena/script/targeted.rs`, `src/games/ef2/display.rs`, `src/games/ef2/inventory.rs`.
