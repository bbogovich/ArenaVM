# Klingon base: the bar (`m9l1a-klingon_base`)

| | |
|---|---|
| Part of | Mission 9 (Klingon base), level 1 of 3. See [Mission 9](mission-09.md) |
| Reached from | [`ent-deck7b`](ent-deck7b.md) during the sixth Enterprise visit: `maps/igm6/ent-deck7b-mission6.scr` (`cinematicDepartForMissionIGM6End`) changes level here and sets `game.globalMissionEnterprise` to 7 |
| Leads to | [`m9l1b-klingon_base`](m9l1b-klingon_base.md), through the map's `trigger_changelevel` at (1376, 2848, 352) with spawn spot `m9l1a-to-m9l1b` |
| Script | `maps/m9l1a-klingon_base.scr`, with `maps/m9/m9l1a_dialog.scr` and global scripts |
| ArenaVM status | Plays through from start to exit by the recorded route `scripts/drives/ef2/m9l1a-klingon_base.drive`, by way of the consoles behind the ring's door. A player who can die finished 7 of 10 plays (26 December 2026); the others were stopped by the melee fighters at the ring's door, or by the warehouse door (`kdoor5`) shutting before them: it closes by itself, so fight on the near side, then open it again. |

## What happens

The base is a mercenary starbase (the level definitions call its environment `k7_starbase`).

1. **Arrival.** The player starts hidden, with weapons put away and disabled. The armature
   cinematic `m9l1a_k7intro` shows Munro, Gonzales, Sydney and Krindo arriving in the shuttle bay.
   Afterwards Krindo and Gonzales follow the player as AI actors. Objectives `TakeKrindo` and
   `FindOmag` are shown.
2. **Corridors.** Several overheard conversations run from triggers (`shuttlebayConversation1/2`,
   `hallwayConversation1/2`); each is cut short if the player moves on to the next.
3. **The bar.** Entering the bar (`bar_entrance` at (-32, -880, 40)) sends a Klingon mercenary boss
   (`boss`, `char/klingon_merc-boss.tik`) through the VIP door, which then locks. A trigger inside
   (`dialogInBar1`) completes `TakeKrindo`. Bar conversations (`barRomulanAleConversation`,
   `barMusicianConversation`, and `barStarWarsConversation`, whose speakers the script names
   `HanSolo`, `LukeSkywalker` and `ObiWanKenobi`) play from triggers.
4. **Cage match.** `enableBartender` sends the bartender to the counter and enables a use trigger
   (`bartenderTrigger`). Using it runs `cinematic_CageMatch`: the conversations stop, a cage drops
   around the floor, and the player is given a bat'leth with weapon switching disabled. The
   Nausicaan `bonesaw` (300 health) attacks. The crowd cheers when he lands a hit (`npcCheer`)
   and his state machine runs `npcBoo` when he is hurt. His state machine
   (`ai/NasM9/.../P_NasM9_Merc_Knife_Combat.st`) moves to `END` at a health threshold and runs
   `endBarFightSequence`: the bat'leth is taken back, the cage rises, and the VIP door unlocks.
5. **Omag.** Entering the VIP room (`cinematicArm_MeetOmag_Start` at (460, 304, 112)) completes
   `FindOmag` and plays the Ferengi Omag's scene in three armature cinematics (`m9l1_intro`,
   `m9l1_omaga`, `m9l1_omagb`, `m9l1_omagc`). It contains two branching dialogues
   (`branchMeetOmag_DialogChoice1` and `2`, in `loc/eng/dialog/m9l1a-klingon_base.blg`), each with
   two answers. In each, one answer moves the scene on and the other replays the same question; no
   answer fails the mission.
6. **Following Omag.** The end thread unlocks the bar's exit door, shows `FollowOmag` and autosaves.
   Omag runs ahead along paths (`omagFollowPath01..03`) while hostile mercenaries attack in the
   corridors (`hallway_seq01..06`, including catwalk ambushes). A trigger (`barrelPuzzle`) tips two
   barrels and blows a wall panel. The level ends at the `trigger_exit` (1376, 2304, 352) and the
   `trigger_changelevel` (1376, 2848, 352).

## Characters

| Character | TIKI | Role |
|---|---|---|
| Krindo, Gonzales, Sydney | `char/krindo-noweapon.tik`, `char/hazardteam_gonzales.tik`, `char/hazardteam_sydney.tik` | Krindo and Gonzales follow the player; Sydney is in the intro |
| Omag | `char/ferengi_oolpax.tik` (`omag`) | Ferengi contact; guide for the rest of the mission |
| Bonesaw | `char/nausicaan-m9-merc-knife-m1.tik` (`bonesaw`) | Cage-match opponent; friendly again after the fight |
| Klingon boss | `char/klingon_merc-boss.tik` (`boss`) | Walks through the bar at the start; removed. The boss of [`m9l2`](m9l2-klingon_base.md) uses the same model |
| Bartender, dancer, patrons | `char/klingon-m9-merc-batleth-f1-neutral.tik`, `char/dancer-m9-f1-neutral.tik`, neutral human, Andorian and Klingon mercs | Bar crowd |
| Hostile mercenaries | `char/klingon-m9-merc-disruptor-*.tik`, `char/andorian-m9-merc-*.tik`, `char/klingon-m9-merc-batleth-m2.tik` | Enemies after the Omag scene |

## Exits, gates and secrets

| What | Where | Notes |
|---|---|---|
| Start | `info_player_start` (-1880, -272, 0) | |
| Exit | `trigger_changelevel` at (1376, 2848, 352) | To `m9l1b-klingon_base`, spawn spot `m9l1a-to-m9l1b` (an `info_player_start` there has that name) |
| Gate | VIP door (`innerBarDoor`) | Locked until the cage match ends |
| Secrets | `trigger_secret` at (-2688, 1128, 80), (80, 2208, 160), (-528, -1760, 140), (-2016, -1784, 64) | Four secret areas |
| Collectibles | Golden starships: Excelsior (-2688, 1152, 64), Centaur (-256, 2208, 144), Constitution (-360, -1760, 120), Akira (-2024, -1948, 48) | |

## ArenaVM status

- Played through (December 2026). The doors open by themselves for characters only; the player uses the panel
  beside each, which shuts the door if it is open. The cage match ends as it should, in under 40 s. Omag's first
  question moves on with its second answer and his second question with its first (`ARENAVM_CHOICE=2,1`). The
  warehouse is left by the ladder at (822, 2739) and the catwalk above.
- `--arena-visit-check m9l1a-klingon_base` (staged: the player is moved from trigger to trigger;
  not a play-through): both opening objectives shown; 49 triggers visited, including the
  conversations, `omagFollowPath02`, `barrelPuzzle` and the hallway fights. At 50 s it reached
  `cinematicArm_MeetOmag_Start` and `FindOmag` was completed, then it stopped at 95 s with 63
  triggers left. The staged check reached the VIP room without the cage match, because the cage
  match starts from a use trigger. That was before branching dialogue worked.
- `--arena-script-check` with `ARENAVM_TRACE`: the intro cinematic plays from 2 s; 93 characters
  and props, 62 with state machines. Commands not yet implemented here include
  `setactivationdelay`, `noise` (the locked-door sound), `followcombatrange`, `attachmodel` (the
  bartender's bottle) and `putawayweapon`/`disableuseweapon`.

## Sources

Read from the player's own data: the level script and `maps/m9/m9l1a_dialog.scr`, the map's entity
lump, the branch dialogue file (answer and thread names only), the Nausicaan state machine, the
cinematic definitions under `cins/`, `global/leveldefs.txt` and the objective list. No dialogue or
script bodies are copied here.
