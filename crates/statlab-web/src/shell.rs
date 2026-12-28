#![cfg_attr(not(feature = "ui"), allow(dead_code))]
//! The interface shell's logic without the DOM, so it is tested natively: walking the menu tree
//! by index paths, the keys that move through it, and keyboard shortcuts. Translated from v1's
//! `src/app/MenuBar.tsx` (its helper functions, above the component) and `src/app/shortcuts.ts`.
//! The components that use them are in `ui/`.
//!
//! Where it differs from v1: type-ahead folds a typed letter by dropping the combining marks
//! U+0300 to U+036F after NFD, where v1 drops every character of Unicode's Diacritic property;
//! the two agree on every letter with an accent, tilde, diaeresis or cedilla.

use statlab_report::examples::menus::{MenuEntry, MenuNode, Shortcut, Submenu};

/// Index path into the menu tree: [top menu, item, sub-item, ...].
pub type Path = Vec<usize>;

pub fn path_key(path: &[usize]) -> String {
    path.iter().map(usize::to_string).collect::<Vec<_>>().join("-")
}

pub fn starts_with(path: &[usize], prefix: &[usize]) -> bool {
    prefix.len() <= path.len() && prefix.iter().zip(path).all(|(a, b)| a == b)
}

/// The top menus as entries, as v1's `menus` array of submenus is one.
pub fn top_entries(menus: &[Submenu]) -> Vec<MenuEntry> {
    menus.iter().map(|menu| MenuEntry::Submenu(*menu)).collect()
}

/// Entries of the menu opened by the node at `path`. The empty path gives the top menus.
pub fn entries_at(menus: &[Submenu], path: &[usize]) -> Vec<MenuEntry> {
    let mut entries = top_entries(menus);
    for &index in path {
        match entries.get(index) {
            Some(MenuEntry::Submenu(node)) => entries = node.children.to_vec(),
            _ => return Vec::new(),
        }
    }
    entries
}

pub fn as_node(entry: Option<&MenuEntry>) -> Option<MenuNode> {
    match entry {
        Some(MenuEntry::Leaf(leaf)) => Some(MenuNode::Leaf(*leaf)),
        Some(MenuEntry::Submenu(submenu)) => Some(MenuNode::Submenu(*submenu)),
        _ => None,
    }
}

pub fn node_at(menus: &[Submenu], path: &[usize]) -> Option<MenuNode> {
    let (last, parent) = path.split_last()?;
    as_node(entries_at(menus, parent).get(*last))
}

pub fn is_submenu(menus: &[Submenu], path: &[usize]) -> bool {
    matches!(node_at(menus, path), Some(MenuNode::Submenu(_)))
}

/// The next item after `from` in direction `step`, wrapping and skipping separators; None if
/// none. `from` may be one before the first (-1) or one past the last.
pub fn next_focusable(entries: &[MenuEntry], from: isize, step: isize) -> Option<usize> {
    let n = entries.len() as isize;
    (1..=n).map(|k| (((from + step * k) % n) + n) % n).find(|&i| !matches!(entries[i as usize], MenuEntry::Separator)).map(|i| i as usize)
}

pub fn first_focusable(entries: &[MenuEntry]) -> Option<usize> {
    next_focusable(entries, -1, 1)
}

pub fn last_focusable(entries: &[MenuEntry]) -> Option<usize> {
    next_focusable(entries, entries.len() as isize, -1)
}

/// Unicode's canonical decomposition (NFD). The page uses the browser's (`String.normalize`, as v1
/// does), so the WebAssembly carries no tables of its own; the native tests use statlab-report's.
#[cfg(feature = "ui")]
pub fn nfd(text: &str) -> String {
    String::from(js_sys::JsString::from(text).normalize("NFD"))
}

#[cfg(not(feature = "ui"))]
pub fn nfd(text: &str) -> String {
    statlab_report::writers::normalize::nfd(text)
}

/// Lowercase and strip accents, so typing "a" finds "Análisis".
pub fn fold(text: &str) -> String {
    nfd(text).chars().filter(|c| !('\u{300}'..='\u{36f}').contains(c)).collect::<String>().to_lowercase()
}

/// Whether a key press is a letter to find an item by: one character, not a space, no Ctrl, Cmd
/// or Alt. `key` is `KeyboardEvent.key`, whose length v1 counts in UTF-16 units.
pub fn is_type_ahead(key: &str, ctrl: bool, meta: bool, alt: bool) -> bool {
    key.encode_utf16().count() == 1 && key != " " && !ctrl && !meta && !alt
}

/// The next item after `from` whose label starts with `typed`, wrapping; None if none.
pub fn match_first_char(entries: &[MenuEntry], from: usize, typed: &str, label_of: impl Fn(&MenuNode) -> String) -> Option<usize> {
    let target = fold(typed);
    let n = entries.len();
    (1..=n).map(|k| (from + k) % n).find(|&i| as_node(entries.get(i)).is_some_and(|node| fold(&label_of(&node)).starts_with(&target)))
}

/// The ids along `path`, top menu first, joined with dots: a command's id.
pub fn dotted_id(menus: &[Submenu], path: &[usize]) -> String {
    (1..=path.len()).filter_map(|depth| node_at(menus, &path[..depth])).map(|node| node.id()).collect::<Vec<_>>().join(".")
}

/// The working commands that have a keyboard shortcut, from the menu data, with their dotted ids.
pub fn shortcuts(menus: &[MenuEntry]) -> Vec<(String, Shortcut)> {
    fn walk(entries: &[MenuEntry], prefix: &str, out: &mut Vec<(String, Shortcut)>) {
        for entry in entries {
            match entry {
                MenuEntry::Leaf(leaf) => {
                    if let (Some(shortcut), None) = (leaf.shortcut, leaf.phase) {
                        out.push((format!("{prefix}{}", leaf.id), shortcut));
                    }
                }
                MenuEntry::Submenu(submenu) => walk(submenu.children, &format!("{prefix}{}.", submenu.id), out),
                MenuEntry::Separator => {}
            }
        }
    }
    let mut out = Vec::new();
    walk(menus, "", &mut out);
    out
}

/// As shown in a menu: "Ctrl+Shift+S", or "⇧⌘S" on a Mac.
pub fn format_shortcut(shortcut: Shortcut, mac: bool) -> String {
    let key = shortcut.key.to_uppercase();
    if mac {
        format!("{}⌘{key}", if shortcut.shift { "⇧" } else { "" })
    } else {
        format!("Ctrl+{}{key}", if shortcut.shift { "Shift+" } else { "" })
    }
}

/// As announced through aria-keyshortcuts: "Control+Shift+S" or "Meta+Shift+S".
pub fn aria_shortcut(shortcut: Shortcut, mac: bool) -> String {
    format!("{}+{}{}", if mac { "Meta" } else { "Control" }, if shortcut.shift { "Shift+" } else { "" }, shortcut.key.to_uppercase())
}

/// The modifier keys and key of a key press.
#[derive(Clone, Copy, Debug, Default)]
pub struct Keys<'a> {
    pub key: &'a str,
    pub ctrl: bool,
    pub meta: bool,
    pub alt: bool,
    pub shift: bool,
}

pub fn matches_shortcut(keys: Keys, shortcut: Shortcut, mac: bool) -> bool {
    (if mac { keys.meta && !keys.ctrl } else { keys.ctrl && !keys.meta })
        && !keys.alt
        && keys.shift == shortcut.shift
        && keys.key.to_lowercase() == shortcut.key.to_lowercase()
}

/// Ctrl+Z, Ctrl+Y or Ctrl+Shift+Z (⌘ on a Mac).
pub fn is_undo_redo(keys: Keys) -> bool {
    (keys.ctrl || keys.meta) && !keys.alt && ["z", "y"].contains(&keys.key.to_lowercase().as_str())
}

/// Whether a user agent is a Mac's, iPhone's or iPad's, whose shortcuts use ⌘.
pub fn is_mac(user_agent: &str) -> bool {
    ["Mac", "iPhone", "iPad"].iter().any(|name| user_agent.contains(name))
}

#[cfg(test)]
mod tests {
    use super::*;
    use statlab_report::examples::menus::{MENUS, MenuLeaf};
    use statlab_report::i18n::Localized;

    fn top() -> Vec<Submenu> {
        MENUS.iter().filter_map(|entry| if let MenuEntry::Submenu(menu) = entry { Some(*menu) } else { None }).collect()
    }

    const fn item(id: &'static str) -> MenuEntry {
        MenuEntry::Leaf(MenuLeaf { id, label: Localized { en: id, es: id }, phase: None, shortcut: None })
    }

    #[test]
    fn walks_the_tree_by_index_paths() {
        let menus = top();
        assert_eq!(entries_at(&menus, &[]).len(), 8, "File, Data, Calc, Stat, Graph, Assistant, Project and Help");
        assert_eq!(node_at(&menus, &[0]).unwrap().id(), "file");
        assert_eq!(node_at(&menus, &[0, 0]).unwrap().id(), "new");
        assert!(node_at(&menus, &[0, 1]).is_none(), "a separator is no node");
        assert!(entries_at(&menus, &[0, 0]).is_empty(), "a command opens nothing");
        let export =
            entries_at(&menus, &[0]).iter().position(|entry| matches!(entry, MenuEntry::Submenu(menu) if menu.id == "export")).unwrap();
        assert!(is_submenu(&menus, &[0, export]));
        assert_eq!(dotted_id(&menus, &[0, export, 1]), "file.export.xlsx");
    }

    #[test]
    fn moves_between_items_skipping_separators_and_wrapping() {
        let entries = [MenuEntry::Separator, item("a"), MenuEntry::Separator, item("b"), MenuEntry::Separator];
        assert_eq!(first_focusable(&entries), Some(1));
        assert_eq!(last_focusable(&entries), Some(3));
        assert_eq!(next_focusable(&entries, 1, 1), Some(3));
        assert_eq!(next_focusable(&entries, 3, 1), Some(1));
        assert_eq!(next_focusable(&entries, 1, -1), Some(3));
        assert_eq!(first_focusable(&[MenuEntry::Separator]), None);
        assert_eq!(first_focusable(&[]), None);
    }

    #[test]
    fn finds_items_by_their_first_letter_without_accents() {
        let entries = [item("Análisis"), item("Gráfica"), item("archivo"), MenuEntry::Separator];
        let label = |node: &MenuNode| node.label().en.to_owned();
        assert_eq!(match_first_char(&entries, 0, "a", label), Some(2));
        assert_eq!(match_first_char(&entries, 2, "A", label), Some(0));
        assert_eq!(match_first_char(&entries, 0, "g", label), Some(1));
        assert_eq!(match_first_char(&entries, 0, "á", label), Some(2));
        assert_eq!(match_first_char(&entries, 0, "z", label), None);
        assert_eq!(fold("Ñandú Ç"), "nandu c");
        assert!(is_type_ahead("a", false, false, false));
        assert!(!is_type_ahead(" ", false, false, false));
        assert!(!is_type_ahead("a", true, false, false));
        assert!(!is_type_ahead("Enter", false, false, false));
        assert!(is_type_ahead("é", false, false, false));
        assert!(!is_type_ahead("😀", false, false, false), "two UTF-16 units, as v1 counts them");
    }

    #[test]
    fn formats_and_matches_shortcuts_as_v1() {
        let save_as = Shortcut { key: "s", shift: true };
        assert_eq!(format_shortcut(save_as, false), "Ctrl+Shift+S");
        assert_eq!(format_shortcut(save_as, true), "⇧⌘S");
        assert_eq!(aria_shortcut(save_as, false), "Control+Shift+S");
        assert_eq!(aria_shortcut(Shortcut { key: "o", shift: false }, true), "Meta+O");
        let keys = Keys { key: "S", ctrl: true, shift: true, ..Keys::default() };
        assert!(matches_shortcut(keys, save_as, false));
        assert!(!matches_shortcut(keys, save_as, true));
        assert!(!matches_shortcut(Keys { alt: true, ..keys }, save_as, false));
        assert!(!matches_shortcut(Keys { shift: false, ..keys }, save_as, false));
        assert!(!matches_shortcut(Keys { meta: true, ..keys }, save_as, false));
        assert!(is_undo_redo(Keys { key: "Z", meta: true, ..Keys::default() }));
        assert!(!is_undo_redo(Keys { key: "z", ctrl: true, alt: true, ..Keys::default() }));
        assert!(is_mac("Mozilla/5.0 (iPhone; CPU iPhone OS 18_0 like Mac OS X)"));
        assert!(!is_mac("Mozilla/5.0 (Windows NT 10.0; Win64; x64)"));
    }

    #[test]
    fn lists_the_menus_shortcuts() {
        let ids: Vec<String> = shortcuts(MENUS).into_iter().map(|(id, _)| id).collect();
        assert_eq!(ids, ["file.open", "file.save", "file.save-as", "calc.super"]);
    }
}
