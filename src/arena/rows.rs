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
/// Two clicks on a row within so many seconds pick it.
const DOUBLE: f64 = 0.5;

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
    /// Seconds, to tell a second click from a new one.
    pub time: f64,
}

/// One row is current, whichever of the keyboard, the mouse and the controller chose it last.
#[derive(Default)]
pub struct Rows {
    at: usize,
    /// The first row showing.
    first: usize,
    /// The row last clicked, and when.
    clicked: Option<(usize, f64)>,
    /// What went wrong with the last pick or deletion, shown under the list.
    pub said: Option<String>,
    /// Whether the keys work the list this frame, not the screen's buttons.
    pub keys: bool,
    /// The screen's own button for the current row was pressed.
    pub pressed: bool,
    /// How many rows there are, once they have been listed.
    count: Option<usize>,
    /// The save on the current row. A new one isn't there yet, so it has none.
    chosen: Option<String>,
    /// The save the player is being asked about, and one they have said to delete.
    asking: Option<String>,
    doomed: Option<String>,
}

impl Rows {
    pub fn at(&self) -> usize {
        self.at
    }

    /// The rows that show, of so many.
    pub fn showing(&self, count: usize) -> std::ops::Range<usize> {
        self.first.min(count)..(self.first + SHOWN).min(count)
    }

    /// Move, scroll and pick. Returns the row picked: by the keys, a double click or the screen's
    /// own button. The mouse makes a row current with a click, not by passing over it, as it has to
    /// cross other rows to reach the buttons.
    pub fn update(&mut self, count: usize, moves: &Moves) -> Option<usize> {
        let pressed = std::mem::take(&mut self.pressed);
        if count == 0 {
            (self.at, self.first, self.clicked) = (0, 0, None);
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
        let mut again = false;
        if moves.click {
            let under = row_under(moves.pointer).map(|row| self.first + row).filter(|row| *row < count);
            again = under.is_some() && self.clicked.is_some_and(|(row, then)| Some(row) == under && moves.time - then <= DOUBLE);
            self.at = under.unwrap_or(self.at);
            self.clicked = under.filter(|_| !again).map(|row| (row, moves.time));
        }
        (moves.pick || pressed || again).then_some(self.at)
    }

    /// What the list holds now, and the save on the current row.
    pub fn listed(&mut self, count: usize, chosen: Option<String>) {
        (self.count, self.chosen) = (Some(count), chosen);
    }

    /// Whether the list is known to have no row to pick, or no save to delete.
    pub fn empty(&self) -> bool {
        self.count == Some(0)
    }

    pub fn nothing_to_delete(&self) -> bool {
        self.count.is_some() && self.chosen.is_none()
    }

    /// Ask about deleting the save on the current row. False when there is none.
    pub fn ask(&mut self) -> bool {
        self.asking.clone_from(&self.chosen);
        self.asking.is_some()
    }

    pub fn asking(&self) -> Option<&str> {
        self.asking.as_deref()
    }

    /// The player said yes, or left the question.
    pub fn agree(&mut self) {
        self.doomed = self.asking.take();
    }

    pub fn dismiss(&mut self) {
        self.asking = None;
    }

    /// The save to delete now. It is given once.
    pub fn doomed(&mut self) -> Option<String> {
        self.doomed.take()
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

    const UP: Moves = Moves { up: true, down: false, pick: false, wheel: 0., pointer: (0., 0.), click: false, time: 0. };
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
    fn a_click_takes_the_row_and_passing_over_others_leaves_it() {
        let mut rows = Rows::default();
        let click = |row, time| Moves { click: true, time, ..over(row) };
        assert_eq!(rows.update(5, &click(1, 1.)), None, "one click only chooses");
        assert_eq!(rows.at(), 1);
        for row in 2..5 {
            rows.update(5, &over(row));
        }
        assert_eq!(rows.at(), 1, "the mouse crosses rows on its way to the buttons");
        rows.update(5, &Moves { down: true, ..over(4) });
        assert_eq!(rows.at(), 2, "the keys move on from the row clicked");
    }

    #[test]
    fn a_double_click_picks_the_row_under_the_mouse_and_nowhere_else() {
        let mut rows = Rows::default();
        for _ in 0..13 {
            rows.update(20, &DOWN);
        }
        let click = |row, time| Moves { click: true, time, ..over(row) };
        assert_eq!(rows.update(20, &click(4, 1.)), None);
        assert_eq!(rows.update(20, &click(4, 1.2)), Some(6), "the list is scrolled by two");
        assert_eq!(rows.update(20, &click(4, 1.3)), None, "a third click starts again");
        assert_eq!(rows.update(20, &click(4, 3.)), None, "too late for a double click");
        assert_eq!(rows.update(20, &click(5, 3.1)), None, "another row");
        for (pointer, why) in [((100., TOP + 4. * PITCH + 5.), "below the last row"), ((550., 115.), "beside the list"), ((100., TOP + 21.), "between rows")] {
            let mut rows = Rows::default();
            let click = Moves { click: true, pointer, ..Default::default() };
            assert_eq!((rows.update(3, &click), rows.update(3, &click), rows.at()), (None, None, 0), "{why}");
        }
    }

    #[test]
    fn the_screens_button_picks_the_current_row_once() {
        let mut rows = Rows::default();
        rows.update(3, &DOWN);
        rows.pressed = true;
        assert_eq!(rows.update(3, &Moves::default()), Some(1));
        assert_eq!(rows.update(3, &Moves::default()), None);
        rows.pressed = true;
        assert_eq!(rows.update(0, &Moves::default()), None);
        assert_eq!(rows.update(3, &Moves::default()), None, "a press on an empty list isn't kept");
    }

    #[test]
    fn a_save_is_deleted_only_once_agreed_to() {
        let mut rows = Rows::default();
        rows.listed(2, None);
        assert!(!rows.ask() && rows.nothing_to_delete(), "a new save isn't there to delete");
        rows.agree();
        assert_eq!(rows.doomed(), None);
        rows.listed(2, Some("one".into()));
        assert!(rows.ask() && rows.asking() == Some("one"));
        rows.dismiss();
        rows.agree();
        assert_eq!(rows.doomed(), None, "the question was left");
        rows.ask();
        rows.listed(2, Some("two".into()));
        rows.agree();
        assert_eq!(rows.doomed().as_deref(), Some("one"), "the save asked about");
        assert_eq!(rows.doomed(), None);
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
