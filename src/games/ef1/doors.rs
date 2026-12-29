//! What this game's doors have that the shared ones don't read for themselves: a `team`, which
//! opens and closes as one, and a `soundset`.
use super::sounds::Sets;
use crate::arena::movers::Movers;
use crate::assets::Assets;
use crate::bsp::Bsp;

/// `LevelScripts::movers`.
pub fn setup(map: &Bsp, movers: &mut Movers, assets: &mut Assets) {
    apply(map, movers, &Sets::load(assets));
}

fn apply(map: &Bsp, movers: &mut Movers, sets: &Sets) {
    for e in &map.entities {
        let key = |name: &str| e.iter().find(|(k, _)| k.eq_ignore_ascii_case(name)).map(|(_, v)| v.trim()).filter(|v| !v.is_empty());
        let model = key("model").and_then(|m| m.strip_prefix('*')).and_then(|m| m.parse::<usize>().ok());
        let Some(door) = model.filter(|_| key("classname") == Some("func_door")).and_then(|m| movers.door_mut(m)) else { continue };
        door.team = key("team").map(str::to_ascii_lowercase);
        if let Some([start, moving, stop]) = key("soundset").and_then(|n| sets.movers.get(&n.to_ascii_lowercase())).map(|s| s.waves.as_slice()) {
            door.sound_move = Some(start.clone());
            door.sound_loop = Some(moving.clone());
            door.sound_stop = Some(stop.clone());
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn door(model: &str, team: &str) -> std::collections::BTreeMap<String, String> {
        [("classname", "func_door"), ("model", model), ("team", team), ("soundset", "Doors")].map(|(k, v)| (k.to_owned(), v.to_owned())).into()
    }

    /// TC-2 (R-EF-004.C3): doors of a team move together though they don't touch, and sound by
    /// their set.
    #[test]
    fn doors_of_a_team_move_together_and_sound_by_their_set() {
        let mut map = Bsp::two_boxes();
        map.entities = vec![door("*0", "bay"), door("*1", "bay")];
        let mut movers = Movers::load(&map).unwrap();
        // Apart, so that nothing but the team joins them.
        movers.doors[1].min.x += 2000.;
        movers.doors[1].max.x += 2000.;
        let first = movers.doors[0].model;
        assert_eq!(movers.linked(first).len(), 1);
        apply(&map, &mut movers, &Sets::parse(super::super::sounds::tests::TEXT));
        assert_eq!(movers.linked(first).len(), 2);
        movers.open(first);
        assert!(movers.doors.iter().all(|d| d.requested));
        let d = &movers.doors[1];
        assert_eq!(d.sound_move.as_deref(), Some("sound/movers/doors/go.wav"));
        assert_eq!(d.sound_loop.as_deref(), Some("sound/movers/doors/move.wav"));
        assert_eq!(d.sound_stop.as_deref(), Some("sound/movers/doors/halt.wav"));
    }
}
