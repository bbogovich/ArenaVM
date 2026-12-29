# Flows

### FL-EF2-01 Changing ArenaVM's settings { #fl-ef2-01 }

Use case [UC-EF2-01](use-cases.md#uc-ef2-01) · screens [SCR-EF2-01](screens.md#scr-ef2-01), [SCR-EF2-02](screens.md#scr-ef2-02)

**Flow chart.**

```mermaid
flowchart TD
  N1(["open a menu"])
  N2["invert look, rebind Debug Dump"]
  N3["overlay and puzzle boxes"]
  N4(["kept for the next run"]):::done
  N1 -- "Controls" --> N2
  N1 -- "Game Options" --> N3
  N2 --> N4
  N3 --> N4
  classDef gate fill:#1d1d1f,color:#fff,stroke:#1d1d1f
  classDef agent fill:#fff3d6,stroke:#f0c46b,color:#7a4b00
  classDef done fill:#ddf3e4,stroke:#1a7f37,color:#1a7f37
```

**Sequence.** _To draw, if the task crosses the app boundary._

**Notes.** _Timing, concurrency, what happens when the app is closed mid-task._

### FL-EF2-02 Saving and loading { #fl-ef2-02 }

Use case [UC-EF2-02](use-cases.md#uc-ef2-02) · screens [SCR-EF2-03](screens.md#scr-ef2-03), [DLG-EF2-01](screens.md#dlg-ef2-01), [SCR-EF2-04](screens.md#scr-ef2-04)

**Flow chart.**

```mermaid
flowchart TD
  N1(["playing"])
  N2{"allowed now, and readable?"}
  N3["pick a save"]
  N4(["saved or loaded"]):::done
  N5(["told why"]):::done
  N6(["main menu"])
  N1 -- "F5 or F9" --> N2
  N1 -- "game menu" --> N3
  N2 -- "yes" --> N4
  N2 -- "no" --> N5
  N3 --> N2
  N6 --> N3
  classDef gate fill:#1d1d1f,color:#fff,stroke:#1d1d1f
  classDef agent fill:#fff3d6,stroke:#f0c46b,color:#7a4b00
  classDef done fill:#ddf3e4,stroke:#1a7f37,color:#1a7f37
```

**Sequence.** _To draw, if the task crosses the app boundary._

**Notes.** _Timing, concurrency, what happens when the app is closed mid-task._

### FL-EF2-03 Following a level { #fl-ef2-03 }

Use case [UC-EF2-03](use-cases.md#uc-ef2-03) · screens [SCR-EF2-04](screens.md#scr-ef2-04)

**Flow chart.**

```mermaid
flowchart TD
  N1(["playing"])
  N2{"what happened?"}
  N3["hold Tab to read"]
  N4["caption shown"]
  N5["bar fills, or the game's puzzle screen"]
  N1 --> N2
  N2 -- "objective changed" --> N3
  N2 -- "someone speaks" --> N4
  N2 -- "Use or scan held on a puzzle" --> N5
  N3 --> N1
  N4 --> N1
  N5 --> N1
  classDef gate fill:#1d1d1f,color:#fff,stroke:#1d1d1f
  classDef agent fill:#fff3d6,stroke:#f0c46b,color:#7a4b00
  classDef done fill:#ddf3e4,stroke:#1a7f37,color:#1a7f37
```

**Sequence.** _To draw, if the task crosses the app boundary._

**Notes.** _Timing, concurrency, what happens when the app is closed mid-task._

### FL-GEN-01 Starting a packaged app { #fl-gen-01 }

Use case [UC-GEN-01](use-cases.md#uc-gen-01) · screens [SCR-GEN-04](screens.md#scr-gen-04), [DLG-GEN-01](screens.md#dlg-gen-01)

**Flow chart.**

```mermaid
flowchart TD
  N1(["open the app"])
  N2{"game inside, or a remembered folder?"}
  N3["choose the game folder"]
  N4(["the game starts"]):::done
  N5{"maps found?"}
  N6(["the app ends"]):::done
  N7(["ends: no maps"]):::done
  N8(["Alice's start-up"]):::done
  N1 --> N2
  N2 -- "yes" --> N4
  N2 -- "no" --> N3
  N3 -- "chosen" --> N5
  N3 -- "cancelled" --> N6
  N5 -- "yes" --> N4
  N5 -- "archives without maps" --> N7
  N5 -- "no archives" --> N8
  classDef gate fill:#1d1d1f,color:#fff,stroke:#1d1d1f
  classDef agent fill:#fff3d6,stroke:#f0c46b,color:#7a4b00
  classDef done fill:#ddf3e4,stroke:#1a7f37,color:#1a7f37
```

**Sequence.** _To draw, if the task crosses the app boundary._

**Notes.** _Timing, concurrency, what happens when the app is closed mid-task._

### FL-GEN-02 Opening a map { #fl-gen-02 }

Use case [UC-GEN-02](use-cases.md#uc-gen-02) · screens [SCR-GEN-01](screens.md#scr-gen-01), [SCR-EF-02](screens.md#scr-ef-02), [SCR-GEN-02](screens.md#scr-gen-02)

**Flow chart.**

```mermaid
flowchart TD
  N1(["start with no map named"])
  N2["type to filter, pick a map"]
  N3(["in the map"]):::done
  N1 --> N2
  N2 --> N3
  classDef gate fill:#1d1d1f,color:#fff,stroke:#1d1d1f
  classDef agent fill:#fff3d6,stroke:#f0c46b,color:#7a4b00
  classDef done fill:#ddf3e4,stroke:#1a7f37,color:#1a7f37
```

**Sequence.** _To draw, if the task crosses the app boundary._

**Notes.** _Timing, concurrency, what happens when the app is closed mid-task._

### FL-GEN-03 Exploring a map { #fl-gen-03 }

Use case [UC-GEN-03](use-cases.md#uc-gen-03) · screens [SCR-GEN-02](screens.md#scr-gen-02), [SCR-GEN-03](screens.md#scr-gen-03), [SCR-GEN-01](screens.md#scr-gen-01)

**Flow chart.**

```mermaid
flowchart TD
  N1(["a map is open"])
  N2["walk or fly"]
  N3["read the state of play"]
  N4["dump written"]
  N5["pick another map"]
  N1 --> N2
  N2 -- "Caps Lock" --> N3
  N2 -- "F8" --> N4
  N2 -- "backquote, developer mode" --> N5
  N3 --> N2
  N4 --> N2
  N5 --> N2
  classDef gate fill:#1d1d1f,color:#fff,stroke:#1d1d1f
  classDef agent fill:#fff3d6,stroke:#f0c46b,color:#7a4b00
  classDef done fill:#ddf3e4,stroke:#1a7f37,color:#1a7f37
```

**Sequence.** _To draw, if the task crosses the app boundary._

**Notes.** _Timing, concurrency, what happens when the app is closed mid-task._

### FL-GEN-04 Exporting and checking { #fl-gen-04 }

Use case [UC-GEN-04](use-cases.md#uc-gen-04) · screens —

**Flow chart.**

```mermaid
flowchart TD
  N1(["run a command"])
  N2{"read and written without failure?"}
  N3(["results printed"]):::done
  N4(["the failure is named"]):::done
  N1 --> N2
  N2 -- "yes" --> N3
  N2 -- "no" --> N4
  classDef gate fill:#1d1d1f,color:#fff,stroke:#1d1d1f
  classDef agent fill:#fff3d6,stroke:#f0c46b,color:#7a4b00
  classDef done fill:#ddf3e4,stroke:#1a7f37,color:#1a7f37
```

**Sequence.** _To draw, if the task crosses the app boundary._

**Notes.** _Timing, concurrency, what happens when the app is closed mid-task._

### FL-GEN-05 Setting up a first game { #fl-gen-05 }

Use case [UC-GEN-05](use-cases.md#uc-gen-05) · screens [SCR-GEN-04](screens.md#scr-gen-04), [DLG-GEN-01](screens.md#dlg-gen-01)

**Flow chart.**

```mermaid
flowchart TD
  N1(["open an app with no game inside"])
  N2["see the games"]
  N3["buy it at the shop and install it"]
  N4["choose its folder"]
  N5{"a supported game in it?"}
  N6(["Play: the game starts"]):::done
  N7(["the app ends"]):::done
  N1 --> N2
  N2 -- "no copy yet" --> N3
  N2 -- "has a copy" --> N4
  N2 -- "quit" --> N7
  N3 --> N4
  N4 --> N5
  N5 -- "yes" --> N6
  N5 -- "no: say why" --> N2
  classDef gate fill:#1d1d1f,color:#fff,stroke:#1d1d1f
  classDef agent fill:#fff3d6,stroke:#f0c46b,color:#7a4b00
  classDef done fill:#ddf3e4,stroke:#1a7f37,color:#1a7f37
```

**Sequence.** _To draw, if the task crosses the app boundary._

**Notes.** The way from having no game to playing one.
