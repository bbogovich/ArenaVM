---
id: M-GEN-002
title: Settings and key bindings
status: active
version: 0.3.2
rev: 0
page: HOME
slot: model
order: 20
hash: 20b4d2429420
reverse_engineered: true
---

F1: setting name: text · key — a game's `cvar` name, lower case
F2: setting value: text
F3: command: text · key — one of the game's commands, such as `+forward`
F4: primary: text · optional — a key or mouse button
F5: alternate: text · optional — a second key
F6: controller: text · optional — a controller button
I1: Settings MUST be kept as tab-separated `name value` lines in `<home>/<game>/settings.cfg`.
I2: Bindings MUST be kept as tab-separated `command primary alternate controller` lines in
  `<home>/<game>/bindings.cfg`.
I3: A key MUST belong to one command at a time among keys, and a controller button among buttons.
