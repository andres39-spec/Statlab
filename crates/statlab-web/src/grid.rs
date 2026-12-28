//! The worksheet grid's logic, without the browser: the sizes, the current cell and the selection,
//! which rows and columns are drawn, and what each key does. Translated from v1's
//! `src/worksheet/WorksheetGrid.tsx` (its helpers and the bodies of its handlers) and, for the
//! cells in view, from what that file asked of TanStack Virtual; the grid that draws it is
//! `ui/grid.rs`.

pub const ROW_HEIGHT: f64 = 24.0;
pub const COL_WIDTH: f64 = 104.0;
pub const ROW_HEADER_WIDTH: f64 = 52.0;
/// Column labels (C1, C2...) plus column names.
pub const HEADER_HEIGHT: f64 = 2.0 * ROW_HEIGHT;
pub const MAX_ROWS: i64 = 1_000_000;
pub const MAX_COLS: i64 = 4_000;
/// Rows and columns drawn beyond those in view, so scrolling shows no gap.
pub const ROW_OVERSCAN: usize = 8;
pub const COL_OVERSCAN: usize = 3;

/// A cell. Row -1 is the column-name row; in a click, row -2 is a column label and column -1 a
/// row number.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Cell {
    pub row: i64,
    pub col: i64,
}

/// Inclusive range of cells, as v1's `Range`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Range {
    pub top: i64,
    pub bottom: i64,
    pub left: i64,
    pub right: i64,
}

impl Range {
    /// The cells between the anchor and the current cell.
    pub fn between(anchor: Cell, active: Cell) -> Range {
        Range {
            top: anchor.row.min(active.row),
            bottom: anchor.row.max(active.row),
            left: anchor.col.min(active.col),
            right: anchor.col.max(active.col),
        }
    }

    pub fn contains(&self, row: i64, col: i64) -> bool {
        row >= self.top && row <= self.bottom && col >= self.left && col <= self.right
    }
}

pub fn clamp(cell: Cell) -> Cell {
    Cell { row: cell.row.clamp(-1, MAX_ROWS - 1), col: cell.col.clamp(0, MAX_COLS - 1) }
}

/// Rows drawn: the data, then room to type below it, and always past the current cell.
pub fn rows_shown(data_rows: usize, active_row: i64) -> usize {
    (data_rows as i64 + 100).max(200).max(active_row + 50).min(MAX_ROWS) as usize
}

/// Columns drawn, likewise.
pub fn cols_shown(columns: usize, active_col: i64) -> usize {
    (columns as i64 + 10).max(26).max(active_col + 5).min(MAX_COLS) as usize
}

/// The items of a list of `count` equal items, each `size` long and the first starting at
/// `margin`, that a viewport `viewport` long scrolled to `offset` shows, with `overscan` more on
/// each side: the first and last index, as TanStack Virtual's range. None for an empty list.
pub fn visible_range(count: usize, size: f64, margin: f64, offset: f64, viewport: f64, overscan: usize) -> Option<(usize, usize)> {
    if count == 0 {
        return None;
    }
    let last = count - 1;
    // The first item that ends after the top of the view, and the last that starts before its end.
    let first = (((offset - margin) / size).floor().max(0.0) as usize).min(last);
    let end = offset + viewport.max(0.0);
    let mut stop = first;
    while stop < last && margin + (stop as f64 + 1.0) * size < end {
        stop += 1;
    }
    Some((first.saturating_sub(overscan), (stop + overscan).min(last)))
}

/// The scroll position that keeps `active` in view below the sticky headers and right of the row
/// numbers: the new (top, left), or the old where it already shows.
pub fn scroll_into_view(active: Cell, scroll_top: f64, scroll_left: f64, client_height: f64, client_width: f64) -> (f64, f64) {
    let mut top = scroll_top;
    if active.row >= 0 {
        let row_top = HEADER_HEIGHT + active.row as f64 * ROW_HEIGHT;
        if row_top < scroll_top + HEADER_HEIGHT {
            top = row_top - HEADER_HEIGHT;
        } else if row_top + ROW_HEIGHT > scroll_top + client_height {
            top = row_top + ROW_HEIGHT - client_height;
        }
    }
    let mut left = scroll_left;
    let col_left = ROW_HEADER_WIDTH + active.col as f64 * COL_WIDTH;
    if col_left < scroll_left + ROW_HEADER_WIDTH {
        left = col_left - ROW_HEADER_WIDTH;
    } else if col_left + COL_WIDTH > scroll_left + client_width {
        left = col_left + COL_WIDTH - client_width;
    }
    (top, left)
}

/// A key and its modifiers.
#[derive(Clone, Copy, Debug)]
pub struct Keys<'a> {
    pub key: &'a str,
    pub ctrl: bool,
    pub meta: bool,
    pub alt: bool,
    /// `getModifierState("AltGraph")`: AltGr, which Windows also reports as Ctrl+Alt.
    pub alt_graph: bool,
    pub shift: bool,
}

/// A key that types a character: plain, Shift, Option (Mac) and AltGr count; Ctrl or Cmd
/// shortcuts do not, nor Ctrl+Alt without AltGr (VoiceOver's keys on a Mac).
pub fn is_printable(keys: Keys) -> bool {
    keys.key.encode_utf16().count() == 1 && !keys.meta && (!keys.ctrl || keys.alt_graph)
}

/// What the grid knows about the worksheet when a key comes.
#[derive(Clone, Copy, Debug)]
pub struct Place {
    pub active: Cell,
    /// The last row with data in any column, and the last column (0 when there are none).
    pub last_row: i64,
    pub last_col: i64,
    /// The last row of the current cell's column.
    pub column_end: i64,
    /// Rows a Page Up or Down moves.
    pub page: i64,
}

/// What a key in the grid does.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum KeyAction {
    /// Not the grid's: the browser or the page handles it.
    Pass,
    /// Move to a cell, extending the selection or not.
    Select {
        cell: Cell,
        extend: bool,
    },
    /// Select every cell with data.
    SelectAll,
    Undo,
    Redo,
    /// Edit the current cell in place (F2).
    Edit,
    /// Start typing over the current cell with this character.
    Type(String),
    /// Clear the selected cells.
    Clear,
    /// Keep only the current cell selected.
    Collapse,
}

/// The rows a Page Up or Down moves in a grid `client_height` tall.
pub fn page_rows(client_height: f64) -> i64 {
    ((client_height / ROW_HEIGHT).floor() as i64 - 3).max(1)
}

/// `onKeyDown` of v1's grid, for a key pressed on the grid itself (not in the cell editor).
pub fn grid_key(keys: Keys, place: Place) -> KeyAction {
    let modifier = keys.ctrl || keys.meta;
    let extend = keys.shift;
    let Cell { row, col } = place.active;
    if modifier && !keys.alt {
        let key = keys.key.to_lowercase();
        match key.as_str() {
            "a" => return KeyAction::SelectAll,
            "y" => return KeyAction::Redo,
            "z" => return if keys.shift { KeyAction::Redo } else { KeyAction::Undo },
            _ => {}
        }
        // Ctrl/Cmd with arrows, Home or End jumps (below); other shortcuts such as copy and paste
        // pass through.
        if !keys.key.starts_with("Arrow") && keys.key != "Home" && keys.key != "End" {
            return KeyAction::Pass;
        }
    }
    let select = |row: i64, col: i64| KeyAction::Select { cell: Cell { row, col }, extend };
    match keys.key {
        "ArrowDown" => select(if modifier { place.column_end } else { row + 1 }, col),
        "ArrowUp" => select(if modifier { 0 } else { row - 1 }, col),
        "ArrowRight" => select(row, if modifier { place.last_col } else { col + 1 }),
        "ArrowLeft" => select(row, if modifier { 0 } else { col - 1 }),
        "Home" => select(if modifier { 0 } else { row }, 0),
        "End" => select(if modifier { place.last_row } else { row }, place.last_col),
        "PageDown" => select(row + place.page, col),
        "PageUp" => select(row - place.page, col),
        "Enter" => KeyAction::Select { cell: Cell { row: row + if keys.shift { -1 } else { 1 }, col }, extend: false },
        "F2" => KeyAction::Edit,
        "Delete" | "Backspace" => KeyAction::Clear,
        "Escape" => KeyAction::Collapse,
        // v1 also passed every key with Ctrl here, which left out AltGr (Ctrl+Alt on Windows), so a
        // Spanish keyboard's @ did not start typing.
        _ if !is_printable(keys) => KeyAction::Pass,
        _ => KeyAction::Type(keys.key.to_owned()),
    }
}

/// How typing over a cell ("replace") and editing it in place ("edit", F2 or a double click)
/// differ: arrow keys commit and move after the first, as in Excel, and move the caret after the
/// second.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EditMode {
    Replace,
    Edit,
}

/// What a key in the cell editor does: commit and move by (rows, cols), commit and stay, cancel,
/// or leave it to the editor.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EditorKey {
    Commit { rows: i64, cols: i64 },
    Cancel,
    Pass,
}

pub fn editor_key(keys: Keys, mode: EditMode) -> EditorKey {
    let arrow = match keys.key {
        "ArrowUp" => Some((-1, 0)),
        "ArrowDown" => Some((1, 0)),
        "ArrowLeft" => Some((0, -1)),
        "ArrowRight" => Some((0, 1)),
        _ => None,
    };
    match keys.key {
        "Enter" => EditorKey::Commit { rows: if keys.shift { -1 } else { 1 }, cols: 0 },
        "Tab" => EditorKey::Commit { rows: 0, cols: if keys.shift { -1 } else { 1 } },
        "Escape" => EditorKey::Cancel,
        _ => match arrow {
            Some((rows, cols)) if mode == EditMode::Replace => EditorKey::Commit { rows, cols },
            _ => EditorKey::Pass,
        },
    }
}

/// A click on a column label selects the whole column (Shift extends across columns), on a row
/// number the whole row: the new (anchor, active). None for an ordinary cell.
pub fn header_click(hit: Cell, anchor: Cell, shift: bool, last_row: i64, last_col: i64) -> Option<(Cell, Cell)> {
    if hit.row == -2 {
        Some((Cell { row: last_row, col: if shift { anchor.col } else { hit.col } }, Cell { row: 0, col: hit.col }))
    } else if hit.col == -1 {
        Some((Cell { row: if shift { anchor.row } else { hit.row }, col: last_col }, Cell { row: hit.row, col: 0 }))
    } else {
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn keys(key: &str) -> Keys<'_> {
        Keys { key, ctrl: false, meta: false, alt: false, alt_graph: false, shift: false }
    }

    const PLACE: Place = Place { active: Cell { row: 5, col: 2 }, last_row: 40, last_col: 6, column_end: 12, page: 10 };

    fn to(row: i64, col: i64, extend: bool) -> KeyAction {
        KeyAction::Select { cell: Cell { row, col }, extend }
    }

    #[test]
    fn moves_with_arrows_pages_home_and_end() {
        assert_eq!(grid_key(keys("ArrowDown"), PLACE), to(6, 2, false));
        assert_eq!(grid_key(keys("ArrowUp"), PLACE), to(4, 2, false));
        assert_eq!(grid_key(keys("ArrowRight"), PLACE), to(5, 3, false));
        assert_eq!(grid_key(keys("ArrowLeft"), PLACE), to(5, 1, false));
        assert_eq!(grid_key(keys("Home"), PLACE), to(5, 0, false));
        assert_eq!(grid_key(keys("End"), PLACE), to(5, 6, false));
        assert_eq!(grid_key(keys("PageDown"), PLACE), to(15, 2, false));
        assert_eq!(grid_key(keys("PageUp"), PLACE), to(-5, 2, false));
        assert_eq!(grid_key(Keys { shift: true, ..keys("ArrowDown") }, PLACE), to(6, 2, true));
        assert_eq!(grid_key(Keys { shift: true, ..keys("Enter") }, PLACE), to(4, 2, false));
        assert_eq!(grid_key(keys("Enter"), PLACE), to(6, 2, false));
    }

    #[test]
    fn jumps_with_ctrl_or_cmd() {
        let ctrl = |key| Keys { ctrl: true, ..keys(key) };
        assert_eq!(grid_key(ctrl("ArrowDown"), PLACE), to(12, 2, false));
        assert_eq!(grid_key(ctrl("ArrowUp"), PLACE), to(0, 2, false));
        assert_eq!(grid_key(ctrl("ArrowRight"), PLACE), to(5, 6, false));
        assert_eq!(grid_key(Keys { meta: true, ..keys("ArrowLeft") }, PLACE), to(5, 0, false));
        assert_eq!(grid_key(ctrl("Home"), PLACE), to(0, 0, false));
        assert_eq!(grid_key(Keys { shift: true, ..ctrl("End") }, PLACE), to(40, 6, true));
        assert_eq!(grid_key(ctrl("a"), PLACE), KeyAction::SelectAll);
        assert_eq!(grid_key(ctrl("z"), PLACE), KeyAction::Undo);
        assert_eq!(grid_key(Keys { shift: true, ..ctrl("Z") }, PLACE), KeyAction::Redo);
        assert_eq!(grid_key(ctrl("y"), PLACE), KeyAction::Redo);
        // Copy, paste and the page's own shortcuts pass through.
        assert_eq!(grid_key(ctrl("c"), PLACE), KeyAction::Pass);
        assert_eq!(grid_key(ctrl("s"), PLACE), KeyAction::Pass);
        assert_eq!(grid_key(ctrl("PageDown"), PLACE), KeyAction::Pass);
    }

    #[test]
    fn types_edits_clears_and_collapses() {
        assert_eq!(grid_key(keys("7"), PLACE), KeyAction::Type("7".to_owned()));
        assert_eq!(grid_key(Keys { shift: true, ..keys("A") }, PLACE), KeyAction::Type("A".to_owned()));
        assert_eq!(grid_key(keys("é"), PLACE), KeyAction::Type("é".to_owned()));
        // AltGr is Ctrl+Alt on Windows: it types (a Spanish keyboard's @).
        assert_eq!(grid_key(Keys { ctrl: true, alt: true, alt_graph: true, ..keys("@") }, PLACE), KeyAction::Type("@".to_owned()));
        // Ctrl+Alt without AltGr is a shortcut (VoiceOver's, on a Mac), not typing.
        assert_eq!(grid_key(Keys { ctrl: true, alt: true, ..keys("z") }, PLACE), KeyAction::Pass);
        // Option on a Mac types (Option+2 is ™).
        assert_eq!(grid_key(Keys { alt: true, ..keys("™") }, PLACE), KeyAction::Type("™".to_owned()));
        assert_eq!(grid_key(Keys { meta: true, ..keys("x") }, PLACE), KeyAction::Pass);
        assert_eq!(grid_key(keys("F2"), PLACE), KeyAction::Edit);
        assert_eq!(grid_key(keys("Delete"), PLACE), KeyAction::Clear);
        assert_eq!(grid_key(keys("Backspace"), PLACE), KeyAction::Clear);
        assert_eq!(grid_key(keys("Escape"), PLACE), KeyAction::Collapse);
        assert_eq!(grid_key(keys("Tab"), PLACE), KeyAction::Pass);
        assert_eq!(grid_key(keys("F5"), PLACE), KeyAction::Pass);
        assert_eq!(grid_key(keys("Dead"), PLACE), KeyAction::Pass);
    }

    #[test]
    fn printable_keys_are_one_utf16_unit_as_in_javascript() {
        assert!(is_printable(keys("x")));
        // An emoji is two UTF-16 units, so `event.key.length === 1` is false in v1.
        assert!(!is_printable(keys("😀")));
        assert!(!is_printable(keys("Enter")));
    }

    #[test]
    fn editor_keys_depend_on_the_mode() {
        let replace = EditMode::Replace;
        assert_eq!(editor_key(keys("Enter"), replace), EditorKey::Commit { rows: 1, cols: 0 });
        assert_eq!(editor_key(Keys { shift: true, ..keys("Enter") }, EditMode::Edit), EditorKey::Commit { rows: -1, cols: 0 });
        assert_eq!(editor_key(keys("Tab"), EditMode::Edit), EditorKey::Commit { rows: 0, cols: 1 });
        assert_eq!(editor_key(Keys { shift: true, ..keys("Tab") }, replace), EditorKey::Commit { rows: 0, cols: -1 });
        assert_eq!(editor_key(keys("Escape"), replace), EditorKey::Cancel);
        assert_eq!(editor_key(keys("ArrowLeft"), replace), EditorKey::Commit { rows: 0, cols: -1 });
        assert_eq!(editor_key(keys("ArrowUp"), replace), EditorKey::Commit { rows: -1, cols: 0 });
        assert_eq!(editor_key(keys("ArrowLeft"), EditMode::Edit), EditorKey::Pass);
        assert_eq!(editor_key(keys("a"), replace), EditorKey::Pass);
    }

    #[test]
    fn pages_by_the_rows_in_view_less_three() {
        assert_eq!(page_rows(400.0), 13);
        assert_eq!(page_rows(100.0), 1);
        assert_eq!(page_rows(0.0), 1);
    }

    #[test]
    fn clamps_to_the_sheet() {
        assert_eq!(clamp(Cell { row: -7, col: -1 }), Cell { row: -1, col: 0 });
        assert_eq!(clamp(Cell { row: MAX_ROWS + 5, col: MAX_COLS }), Cell { row: MAX_ROWS - 1, col: MAX_COLS - 1 });
    }

    #[test]
    fn draws_room_past_the_data_and_the_current_cell() {
        assert_eq!(rows_shown(0, 0), 200);
        assert_eq!(rows_shown(150, 0), 250);
        assert_eq!(rows_shown(10, 400), 450);
        assert_eq!(rows_shown(5_000_000, 0), MAX_ROWS as usize);
        assert_eq!(cols_shown(0, 0), 26);
        assert_eq!(cols_shown(30, 0), 40);
        assert_eq!(cols_shown(3, 60), 65);
    }

    #[test]
    fn finds_the_items_in_view_with_overscan() {
        // A 400-pixel grid at the top: rows 0 to 14 show under the 48-pixel headers, 8 more drawn.
        assert_eq!(visible_range(200, ROW_HEIGHT, HEADER_HEIGHT, 0.0, 400.0, ROW_OVERSCAN), Some((0, 22)));
        // Scrolled to row 100's top edge.
        assert_eq!(visible_range(200, ROW_HEIGHT, HEADER_HEIGHT, HEADER_HEIGHT + 2400.0, 400.0, 8), Some((92, 124)));
        // Near the end, and past it.
        assert_eq!(visible_range(200, ROW_HEIGHT, HEADER_HEIGHT, 1e9, 400.0, 8), Some((191, 199)));
        // Columns: 26 at 104 pixels after the 52-pixel row numbers, in a 900-pixel grid.
        assert_eq!(visible_range(26, COL_WIDTH, ROW_HEADER_WIDTH, 0.0, 900.0, COL_OVERSCAN), Some((0, 11)));
        // No layout yet: only the first item and its overscan.
        assert_eq!(visible_range(200, ROW_HEIGHT, HEADER_HEIGHT, 0.0, 0.0, 8), Some((0, 8)));
        assert_eq!(visible_range(0, ROW_HEIGHT, HEADER_HEIGHT, 0.0, 400.0, 8), None);
    }

    #[test]
    fn scrolls_the_current_cell_into_view() {
        // Already in view.
        assert_eq!(scroll_into_view(Cell { row: 3, col: 2 }, 0.0, 0.0, 400.0, 900.0), (0.0, 0.0));
        // Below the bottom: its bottom edge meets the grid's.
        assert_eq!(scroll_into_view(Cell { row: 20, col: 0 }, 0.0, 0.0, 400.0, 900.0), (48.0 + 21.0 * 24.0 - 400.0, 0.0));
        // Above the top, under the sticky headers.
        assert_eq!(scroll_into_view(Cell { row: 2, col: 0 }, 500.0, 0.0, 400.0, 900.0), (48.0, 0.0));
        // The name row keeps the vertical scroll; a column off to the right scrolls across.
        assert_eq!(scroll_into_view(Cell { row: -1, col: 12 }, 500.0, 0.0, 400.0, 900.0), (500.0, 52.0 + 13.0 * 104.0 - 900.0));
        assert_eq!(scroll_into_view(Cell { row: 0, col: 1 }, 0.0, 600.0, 400.0, 900.0), (0.0, 104.0));
    }

    #[test]
    fn header_clicks_select_whole_columns_and_rows() {
        let anchor = Cell { row: 3, col: 1 };
        assert_eq!(header_click(Cell { row: -2, col: 4 }, anchor, false, 9, 5), Some((Cell { row: 9, col: 4 }, Cell { row: 0, col: 4 })));
        assert_eq!(header_click(Cell { row: -2, col: 4 }, anchor, true, 9, 5), Some((Cell { row: 9, col: 1 }, Cell { row: 0, col: 4 })));
        assert_eq!(header_click(Cell { row: 7, col: -1 }, anchor, false, 9, 5), Some((Cell { row: 7, col: 5 }, Cell { row: 7, col: 0 })));
        assert_eq!(header_click(Cell { row: 7, col: -1 }, anchor, true, 9, 5), Some((Cell { row: 3, col: 5 }, Cell { row: 7, col: 0 })));
        assert_eq!(header_click(Cell { row: 7, col: 2 }, anchor, false, 9, 5), None);
    }

    #[test]
    fn ranges_order_their_corners() {
        let range = Range::between(Cell { row: 8, col: 1 }, Cell { row: 2, col: 4 });
        assert_eq!(range, Range { top: 2, bottom: 8, left: 1, right: 4 });
        assert!(range.contains(2, 4) && range.contains(8, 1));
        assert!(!range.contains(1, 2) && !range.contains(5, 5));
    }
}
