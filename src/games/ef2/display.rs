//! The Tactical Eye Display's numbers and names, worked out from cgamex86.dll and EF2.exe without
//! running them; which things show, and how, is in the game's `global/gameplay.gdb`.
use crate::arena::script::display::Display;

pub const DISPLAY: Display = Display {
    sight: 3000.,
    range: 1200.,
    study: (600., 1.5),
    fade: 0.25,
    typing: 0.6,
    frame: "hud/identification",
    objective: "MissionObjective",
    radar: "radarhud",
    radar_on: "ui_radarmode",
    radar_view: "ui_radarviewmode",
};
