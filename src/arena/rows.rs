//! Which row of a list of saves is chosen, and which rows show. It knows nothing of the window, so
//! it can be tested without one; `viewer/saves.rs` draws it and reads the controls for it.

/// Rows that fit on the screen at once.
pub const SHOWN: usize = 12;
/// Where the first row is on the 640x480 page, and how far apart rows are.
pub const LEFT: f32 = 60.;
pub const TOP: f32 = 110.;
pub const PITCH: f32 = 22.;
const RIGHT: f32 = 500.;
const HEIGHT: f32 = 20.;

/// What the player did this frame.
#[derive(Clone, Copy, Default)]
pub struct Moves {
    pub up: bool,
    pub down: bool,
    /// Enter, or the controller's A.
    pub pick: bool,
    /// Above zero scrolls towards the top.
    pub wheel: f32,
    /// The mouse, on the page.
    pub pointer: (f32, f32),
    pub click: bool,
}

/// One row is current, whichever of the keyboard, the mouse and the controller chose it last.
#[derive(Default)]
pub struct Rows {
    at: usize,
    /// The first row showing.
    first: usize,
    /// Where the mouse was. A mouse left lying over the list doesn't take the row from the keys.
    pointer: Option<(f32, f32)>,
    /// What went wrong with the last pick, shown under the list.
    pub said: Option<String>,
}

impl Rows {
    pub fn at(&self) -> usize {
        self.at
    }

    /// The rows that show, of so many.
    pub fn showing(&self, count: usize) -> std::ops::Range<usize> {
        self.first.min(count)..(self.first + SHOWN).min(count)
    }

    /// Move, scroll and pick. Returns the row picked.
    pub fn update(&mut self, count: usize, moves: &Moves) -> Option<usize> {
        let moved = self.pointer.replace(moves.pointer).is_some_and(|was| was != moves.pointer);
        if count == 0 {
            (self.at, self.first) = (0, 0);
            return None;
        }
        self.at = self.at.min(count - 1);
        if moves.down {
            self.at = (self.at + 1) % count;
        }
        if moves.up {
            self.at = (self.at + count - 1) % count;
        }
        self.first = self.first.clamp((self.at + 1).saturating_sub(SHOWN), self.at);
        let last_first = count.saturating_sub(SHOWN);
        if moves.wheel > 0. {
            self.first = self.first.saturating_sub(1);
        } else if moves.wheel < 0. {
            self.first += 1;
        }
        self.first = self.first.min(last_first);
        let showing = self.showing(count);
        self.at = self.at.clamp(showing.start, showing.end - 1);
        let under = row_under(moves.pointer).map(|row| self.first + row).filter(|row| *row < count);
        if let Some(row) = under.filter(|_| moved || moves.click || moves.wheel != 0.) {
            self.at = row;
        }
        (moves.pick || moves.click && under.is_some()).then_some(self.at)
    }
}

/// The row of those showing that a point on the page is on.
fn row_under((x, y): (f32, f32)) -> Option<usize> {
    let row = ((y - TOP) / PITCH).floor();
    let inside = x > LEFT && x < RIGHT && row >= 0. && row < SHOWN as f32 && y - TOP - row * PITCH < HEIGHT;
    inside.then_some(row as usize)
}

#[cfg(test)]
mod tests {
    use super::*;

    const UP: Moves = Moves { up: true, down: false, pick: false, wheel: 0., pointer: (0., 0.), click: false };
    const DOWN: Moves = Moves { up: false, down: true, ..UP };
    const PICK: Moves = Moves { up: false, pick: true, ..UP };

    fn over(row: usize) -> Moves {
        Moves { pointer: (100., TOP + row as f32 * PITCH + 5.), ..Default::default() }
    }

    #[test]
    fn up_and_down_move_the_row_and_a_pick_returns_it() {
        let mut rows = Rows::default();
        assert_eq!(rows.update(3, &DOWN), None);
        assert_eq!(rows.at(), 1);
        assert_eq!(rows.update(3, &PICK), Some(1));
        rows.update(3, &UP);
        rows.update(3, &UP);
        assert_eq!(rows.at(), 2, "up from the first row goes to the last");
        rows.update(3, &DOWN);
        assert_eq!(rows.at(), 0, "and down from the last to the first");
    }

    #[test]
    fn a_long_list_scrolls_to_keep_the_row_showing() {
        let mut rows = Rows::default();
        assert_eq!(rows.showing(20), 0..12);
        for _ in 0..12 {
            rows.update(20, &DOWN);
        }
        assert_eq!((rows.at(), rows.showing(20)), (12, 1..13));
        for _ in 0..12 {
            rows.update(20, &UP);
        }
        assert_eq!((rows.at(), rows.showing(20)), (0, 0..12));
        rows.update(20, &UP);
        assert_eq!((rows.at(), rows.showing(20)), (19, 8..20));
        assert_eq!(rows.update(20, &PICK), Some(19));
    }

    #[test]
    fn the_wheel_scrolls_and_stops_at_the_ends() {
        let mut rows = Rows::default();
        let wheel = |wheel| Moves { wheel, ..Default::default() };
        rows.update(14, &wheel(1.));
        assert_eq!(rows.showing(14), 0..12);
        for _ in 0..5 {
            rows.update(14, &wheel(-0.3));
        }
        assert_eq!((rows.at(), rows.showing(14)), (2, 2..14), "the row stays among those showing");
        rows.update(3, &wheel(-1.));
        assert_eq!(rows.showing(3), 0..3, "a short list doesn't scroll");
    }

    #[test]
    fn the_mouse_takes_the_row_only_when_it_moves() {
        let mut rows = Rows::default();
        rows.update(5, &over(3));
        assert_eq!(rows.at(), 0, "a mouse already there when the list opens leaves the row");
        rows.update(5, &over(2));
        assert_eq!(rows.at(), 2);
        rows.update(5, &Moves { down: true, ..over(2) });
        assert_eq!(rows.at(), 3, "the keys move on from where the mouse was");
        rows.update(5, &over(2));
        assert_eq!(rows.at(), 3, "and a still mouse doesn't take it back");
    }

    #[test]
    fn a_click_picks_the_row_under_the_mouse_and_nowhere_else() {
        let mut rows = Rows::default();
        for _ in 0..13 {
            rows.update(20, &DOWN);
        }
        let click = |row| Moves { click: true, ..over(row) };
        assert_eq!(rows.update(20, &click(4)), Some(6), "the list is scrolled by two");
        assert_eq!(rows.update(3, &click(4)), None, "below the last row");
        assert_eq!(rows.update(3, &Moves { pointer: (550., 115.), click: true, ..Default::default() }), None);
        assert_eq!(rows.update(3, &Moves { pointer: (100., TOP + 21.), click: true, ..Default::default() }), None, "between rows");
    }

    #[test]
    fn an_empty_or_shrunken_list_is_safe() {
        let mut rows = Rows::default();
        assert_eq!(rows.update(0, &Moves { down: true, pick: true, click: true, ..over(0) }), None);
        assert_eq!(rows.showing(0), 0..0);
        rows.update(20, &UP);
        assert_eq!(rows.update(2, &PICK), Some(1));
        assert_eq!(rows.showing(2), 0..2);
    }
}
