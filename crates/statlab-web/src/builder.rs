//! The Graph builder's pure logic (P10), tested natively: which column plays which role, which kinds
//! of picture fit them and why the others do not, the kind drawn until the user picks one, the
//! settings that keep the picture, and the dedicated graphs that draw the same one. Its panel is
//! `ui/graph_builder.rs`.

use serde_json::{Value, json};
use statlab_data::settings::MOST_BUILDER_COLUMNS;
use statlab_data::worksheet::ColumnType;
use statlab_report::i18n::{Localized, builder as words};
use statlab_report::scripts::graph_builder::{Filter, GraphBuilderSettings};

/// The kinds of picture, in the gallery's order.
pub(crate) const KINDS: [(&str, Localized); 10] = [
    ("histogram", words::bldHistogram),
    ("dotplot", words::bldDotplot),
    ("boxplot", words::bldBoxplot),
    ("individual", words::bldIndividual),
    ("interval", words::bldInterval),
    ("bar", words::bldBar),
    ("means", words::bldMeans),
    ("scatter", words::bldScatter),
    ("series", words::bldSeries),
    ("map", words::bldMap),
];

/// The most levels along an axis, colors of a filled mark and of points, and values drawn one by
/// one, as the engine's.
const MOST_ACROSS: usize = 50;
const MOST_FILLED: usize = 7;
const MOST_COLORS: usize = 28;
const MOST_POINTS: usize = 5000;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Role {
    Y,
    X,
    Color,
    Panel,
    Size,
}

pub(crate) const ROLES: [(Role, Localized, Localized); 5] = [
    (Role::Y, words::bldY, words::bldYHint),
    (Role::X, words::bldX, words::bldXHint),
    (Role::Color, words::bldColor, words::bldColorHint),
    (Role::Panel, words::bldPanel, words::bldPanelHint),
    (Role::Size, words::bldSize, words::bldSizeHint),
];

impl Role {
    pub fn words(self) -> Localized {
        ROLES.iter().find(|(role, ..)| *role == self).map_or(words::bldY, |(_, name, _)| *name)
    }
}

/// What the builder needs to know of a column.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Facts {
    pub kind: ColumnType,
    /// How many different values it holds.
    pub levels: usize,
    /// How many values it holds.
    pub values: usize,
}

/// Why a kind of picture does not fit the roles, with the numbers its words need.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum Why {
    NeedsY,
    NoX,
    NeedsX,
    NeedsNumbersInX,
    NeedsXAndColor,
    ManyAcross(usize),
    ManyColors(usize, usize),
    ManyValues(usize),
}

/// Why a column cannot take a role.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum Refused {
    NotNumbers,
    Full,
}

/// The picture as it stands: its settings, with the kind the user picked if any.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Draft {
    pub settings: GraphBuilderSettings,
    /// The kind the user picked, which stays while it fits; without one the roles choose.
    pub picked: Option<&'static str>,
}

impl Default for Draft {
    fn default() -> Draft {
        Draft {
            settings: GraphBuilderSettings {
                kind: "histogram".to_owned(),
                ys: Vec::new(),
                x: None,
                color: None,
                panel: None,
                size: None,
                statistic: "mean".to_owned(),
                overlay: false,
                connect: false,
                means: false,
                fit: false,
                shared: true,
                filter: None,
                title: String::new(),
            },
            picked: None,
        }
    }
}

/// Whether a kind shows one statistic of each group, so that it can count rows with no Y.
pub(crate) fn summarizes(kind: &str) -> bool {
    matches!(kind, "bar" | "means" | "map")
}

impl Draft {
    /// The columns in a role.
    pub fn columns(&self, role: Role) -> Vec<usize> {
        let s = &self.settings;
        match role {
            Role::Y => s.ys.clone(),
            Role::X => s.x.into_iter().collect(),
            Role::Color => s.color.into_iter().collect(),
            Role::Panel => s.panel.into_iter().collect(),
            Role::Size => s.size.into_iter().collect(),
        }
    }

    /// The role a column plays.
    pub fn role_of(&self, column: usize) -> Option<Role> {
        ROLES.iter().map(|(role, ..)| *role).find(|role| self.columns(*role).contains(&column))
    }

    fn take_out(&mut self, column: usize) {
        let s = &mut self.settings;
        s.ys.retain(|y| *y != column);
        for slot in [&mut s.x, &mut s.color, &mut s.panel, &mut s.size] {
            if *slot == Some(column) {
                *slot = None;
            }
        }
    }

    /// Why a column cannot go in a role, if it cannot.
    pub fn refuses(&self, column: usize, role: Role, kind: ColumnType) -> Option<Refused> {
        if matches!(role, Role::Y | Role::Size) && kind != ColumnType::Numeric {
            return Some(Refused::NotNumbers);
        }
        let full = role == Role::Y && self.settings.ys.len() >= MOST_BUILDER_COLUMNS && !self.settings.ys.contains(&column);
        full.then_some(Refused::Full)
    }

    /// With a column in a role: added to Y's, or in place of another role's; a column has one role.
    pub fn with(&self, column: usize, role: Role) -> Draft {
        let mut next = self.clone();
        if role == Role::Y && self.settings.ys.contains(&column) {
            return next;
        }
        next.take_out(column);
        let s = &mut next.settings;
        match role {
            Role::Y => s.ys.push(column),
            Role::X => s.x = Some(column),
            Role::Color => s.color = Some(column),
            Role::Panel => s.panel = Some(column),
            Role::Size => s.size = Some(column),
        }
        next
    }

    /// Without a column.
    pub fn without(&self, column: usize) -> Draft {
        let mut next = self.clone();
        next.take_out(column);
        next
    }

    /// With a role empty.
    pub fn cleared(&self, role: Role) -> Draft {
        self.columns(role).into_iter().fold(self.clone(), |draft, column| draft.without(column))
    }

    /// Why a kind does not fit the roles, or None when it does.
    pub fn why_not(&self, kind: &str, facts: &dyn Fn(usize) -> Facts) -> Option<Why> {
        let s = &self.settings;
        let summary = summarizes(kind);
        if s.ys.is_empty() && !summary {
            return Some(Why::NeedsY);
        }
        match kind {
            "histogram" if s.x.is_some() => return Some(Why::NoX),
            "scatter" if s.x.is_none_or(|x| facts(x).kind == ColumnType::Text) => return Some(Why::NeedsNumbersInX),
            "map" if s.x.is_none() || s.color.is_none() => return Some(Why::NeedsXAndColor),
            "bar" | "means" if s.x.is_none() => return Some(Why::NeedsX),
            _ => {}
        }
        if let Some(x) = s.x.filter(|_| !matches!(kind, "scatter" | "series")) {
            let levels = facts(x).levels;
            if levels > MOST_ACROSS {
                return Some(Why::ManyAcross(levels));
            }
        }
        if let Some(color) = s.color {
            let levels = facts(color).levels;
            let most = match kind {
                "map" => MOST_ACROSS,
                "scatter" | "series" | "means" => MOST_COLORS,
                _ => MOST_FILLED,
            };
            if levels > most {
                return Some(Why::ManyColors(levels, most));
            }
        }
        // With a filter the engine counts what is left, and says so if it is still too many.
        if kind == "individual" && s.filter.is_none() && s.ys.iter().map(|y| facts(*y).values).sum::<usize>() > MOST_POINTS {
            return Some(Why::ManyValues(MOST_POINTS));
        }
        None
    }

    /// The kind to draw: the one picked while it fits, else the plainest for these roles.
    pub fn kind(&self, facts: &dyn Fn(usize) -> Facts) -> Option<&'static str> {
        let fits = |kind: &str| self.why_not(kind, facts).is_none();
        if let Some(kind) = self.picked.filter(|kind| fits(kind)) {
            return Some(kind);
        }
        let s = &self.settings;
        let first: &[&'static str] = match s.x.map(facts) {
            None if s.color.is_some() => &["boxplot", "histogram"],
            None => &["histogram"],
            Some(x) if x.kind == ColumnType::Date => &["series"],
            Some(x) if x.kind == ColumnType::Numeric && x.levels > 10 => &["scatter"],
            Some(_) if s.ys.is_empty() => &["bar"],
            Some(_) => &["boxplot"],
        };
        first.iter().copied().chain(KINDS.iter().map(|(kind, _)| *kind)).find(|kind| fits(kind))
    }

    /// Several Y columns that can share axes, a color each.
    pub fn can_overlay(&self, kind: &str) -> bool {
        self.settings.ys.len() > 1 && self.settings.color.is_none() && kind != "map"
    }

    /// The settings for the kind drawn, without what that kind does not use: the picture's own.
    pub fn settings_for(&self, kind: &str) -> GraphBuilderSettings {
        let s = &self.settings;
        let counted = s.ys.is_empty();
        GraphBuilderSettings {
            kind: kind.to_owned(),
            size: s.size.filter(|_| kind == "scatter"),
            statistic: if !summarizes(kind) {
                "mean".to_owned()
            } else if counted {
                "count".to_owned()
            } else {
                s.statistic.clone()
            },
            overlay: s.overlay && self.can_overlay(kind),
            connect: s.connect && connects(kind, s),
            means: s.means && marks_means(kind),
            fit: s.fit && kind == "scatter",
            ..s.clone()
        }
    }
}

/// Whether joining the groups (or a scatterplot's points) with lines means something.
pub(crate) fn connects(kind: &str, settings: &GraphBuilderSettings) -> bool {
    matches!(kind, "scatter") || (matches!(kind, "dotplot" | "boxplot" | "individual" | "interval" | "means") && settings.x.is_some())
}

pub(crate) fn marks_means(kind: &str) -> bool {
    matches!(kind, "dotplot" | "boxplot" | "individual")
}

/// The settings as a recipe keeps them.
pub(crate) fn settings_json(s: &GraphBuilderSettings) -> Value {
    let column = |column: Option<usize>| column.map_or(-1, |column| column as i64);
    json!({
        "type": s.kind,
        "ys": s.ys,
        "x": column(s.x),
        "color": column(s.color),
        "panel": column(s.panel),
        "size": column(s.size),
        "statistic": s.statistic,
        "overlay": s.overlay,
        "connect": s.connect,
        "means": s.means,
        "fit": s.fit,
        "shared": s.shared,
        "filter": s.filter.as_ref().map(filter_json),
        "title": s.title.trim(),
    })
}

fn filter_json(filter: &Filter) -> Value {
    json!({ "column": filter.column, "levels": filter.levels, "low": filter.low, "high": filter.high })
}

/// The dedicated graphs that draw this very picture, with their settings: none for panels, a filter,
/// or marks the dedicated graph does not have.
pub(crate) fn open_in(s: &GraphBuilderSettings, facts: &dyn Fn(usize) -> Facts) -> Vec<(&'static str, Value)> {
    if s.panel.is_some() || s.filter.is_some() {
        return Vec::new();
    }
    let or_none = |column: Option<usize>| column.map_or(-1, |column| column as i64);
    let one = |what: bool, id: &'static str, settings: Value| if what { vec![(id, settings)] } else { Vec::new() };
    // One factor, along the axis or as the color; the other place empty.
    let group = or_none(s.x.or(s.color));
    let one_factor = s.x.is_none() || s.color.is_none();
    let plain = !s.overlay && !s.connect;
    let averages = s.statistic == "mean" && !s.ys.is_empty() && !s.overlay;
    match s.kind.as_str() {
        "histogram" => one(plain && s.color.is_none(), "graph.histogram", json!({ "columns": s.ys, "fit": false })),
        "dotplot" => one(plain && one_factor && !s.means, "graph.dotplot", json!({ "columns": s.ys, "group": group })),
        "boxplot" => one(plain && one_factor, "graph.boxplot", json!({ "columns": s.ys, "group": group, "showMean": s.means })),
        "individual" => one(plain && one_factor, "graph.individual-value", json!({ "columns": s.ys, "group": group, "showMean": s.means })),
        "interval" => one(
            plain && one_factor,
            "graph.interval",
            json!({ "columns": s.ys, "group": group, "bars": "ci", "level": 95, "pooled": false, "showData": false }),
        ),
        "scatter" => match s.size {
            Some(size) => one(
                plain && !s.fit && s.ys.len() == 1 && s.color.is_none_or(|color| facts(color).levels <= 4),
                "graph.bubble",
                json!({ "y": s.ys.first(), "x": or_none(s.x), "size": size, "group": or_none(s.color), "label": -1 }),
            ),
            None => one(
                !s.overlay && !(s.fit && s.connect) && s.color.is_none_or(|color| facts(color).levels <= 16),
                "graph.scatterplot",
                json!({
                    "ys": s.ys, "x": or_none(s.x), "group": or_none(s.color),
                    "line": if s.fit { "linear" } else if s.connect { "connect" } else { "none" },
                }),
            ),
        },
        "series" => one(s.color.is_none(), "graph.time-series", json!({ "columns": s.ys, "stamp": or_none(s.x), "overlay": s.overlay })),
        "bar" => {
            let counted = s.ys.is_empty();
            let categories: Vec<usize> = s.x.into_iter().chain(s.color).collect();
            let mut found = one(
                !s.overlay && s.ys.len() <= 1,
                "graph.bar",
                json!({
                    "bars": if counted { "counts" } else { "function" }, "ys": s.ys, "stat": s.statistic, "categories": categories,
                    "layout": "cluster", "percent": "none", "order": "alphabetical", "labels": false,
                }),
            );
            if counted && let (Some(x), Some(color)) = (s.x, s.color) {
                found.push((
                    "stat.tables.cross-tabulation",
                    json!({
                        "rowVariable": color, "columnVariable": x, "frequencies": -1, "percents": "none", "expected": false,
                        "contributions": false, "residuals": false,
                    }),
                ));
            }
            found
        }
        "means" => match (s.x, s.color) {
            (Some(x), None) => one(averages, "stat.anova.main-effects", json!({ "columns": s.ys, "factors": [x] })),
            (Some(x), Some(color)) => {
                one(averages, "stat.anova.interaction", json!({ "columns": s.ys, "factors": [x, color], "full": false }))
            }
            _ => Vec::new(),
        },
        "map" => one(
            s.ys.len() <= 1,
            "graph.advanced.heatmap",
            json!({
                "rowVariable": or_none(s.color), "columnVariable": or_none(s.x), "value": or_none(s.ys.first().copied()),
                "statistic": s.statistic, "rowOrder": "natural", "columnOrder": "natural", "scale": "sequential", "center": null,
                "low": null, "high": null, "show": true,
            }),
        ),
        _ => Vec::new(),
    }
}

/// The builder's steps, for its own Undo: the states and which one shows.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Steps {
    states: Vec<Draft>,
    at: usize,
}

const MOST_STEPS: usize = 200;

impl Steps {
    pub fn new(first: Draft) -> Steps {
        Steps { states: vec![first], at: 0 }
    }

    pub fn now(&self) -> &Draft {
        &self.states[self.at]
    }

    /// A new state after this one; false when nothing changes.
    pub fn go(&mut self, next: Draft) -> bool {
        if next == *self.now() {
            return false;
        }
        self.states.truncate(self.at + 1);
        self.states.push(next);
        if self.states.len() > MOST_STEPS {
            self.states.remove(0);
        }
        self.at = self.states.len() - 1;
        true
    }

    pub fn can_undo(&self) -> bool {
        self.at > 0
    }

    pub fn can_redo(&self) -> bool {
        self.at + 1 < self.states.len()
    }

    pub fn undo(&mut self) -> bool {
        let can = self.can_undo();
        self.at -= usize::from(can);
        can
    }

    pub fn redo(&mut self) -> bool {
        let can = self.can_redo();
        self.at += usize::from(can);
        can
    }
}

#[cfg(test)]
mod tests {
    use statlab_data::json::{self, Js};
    use statlab_data::settings::{Reading, read_settings, write_settings};
    use statlab_data::worksheet::{Column, Worksheet};

    use super::*;

    /// Whether a recipe step with these settings runs on the six columns, the dialog's rules kept.
    fn runs(id: &str, settings: &Js) -> bool {
        let names = ["Thickness", "Line", "Shift", "Oven", "Day", "Part"];
        let columns =
            names.iter().enumerate().map(|(at, name)| Column { name: (*name).to_owned(), kind: facts(at).kind, ..Column::default() });
        let worksheet = Worksheet { columns: columns.collect() };
        let Some((written, _)) = write_settings(id, settings, &worksheet) else { return false };
        matches!(read_settings(id, &written, &worksheet), Reading::Settings(_))
    }

    /// 0 Thickness, 1 Line (2 levels), 2 Shift (3), 3 Oven (20 numbers), 4 Day (dates), 5 Part (60 names).
    fn facts(column: usize) -> Facts {
        let (kind, levels) = [
            (ColumnType::Numeric, 24),
            (ColumnType::Text, 2),
            (ColumnType::Numeric, 3),
            (ColumnType::Numeric, 20),
            (ColumnType::Date, 24),
            (ColumnType::Text, 60),
        ][column];
        Facts { kind, levels, values: 24 }
    }

    fn draft(roles: &[(usize, Role)]) -> Draft {
        roles.iter().fold(Draft::default(), |draft, (column, role)| draft.with(*column, *role))
    }

    #[test]
    fn each_role_has_a_name_of_its_own() {
        for lang in [statlab_report::i18n::Lang::En, statlab_report::i18n::Lang::Es] {
            let names: std::collections::HashSet<&str> = ROLES.iter().map(|(role, ..)| role.words().get(lang)).collect();
            assert_eq!(names.len(), ROLES.len(), "{names:?}");
        }
    }

    #[test]
    fn a_column_plays_one_role_and_y_takes_several() {
        let both = draft(&[(0, Role::Y), (3, Role::Y), (1, Role::X)]);
        assert_eq!((both.columns(Role::Y), both.role_of(1)), (vec![0, 3], Some(Role::X)));
        // To another role: out of the first. Another column in X: in place of the one there.
        let moved = both.with(1, Role::Color).with(3, Role::X).with(2, Role::X);
        assert_eq!((moved.role_of(1), moved.role_of(2), moved.role_of(3)), (Some(Role::Color), Some(Role::X), None));
        assert_eq!(moved.cleared(Role::Y).columns(Role::Y), Vec::<usize>::new());
        assert_eq!(both.with(0, Role::Y), both);
        assert_eq!(both.refuses(1, Role::Y, ColumnType::Text), Some(Refused::NotNumbers));
        assert_eq!(both.refuses(1, Role::Panel, ColumnType::Text), None);
        let full = (10..22).fold(Draft::default(), |draft, column| draft.with(column, Role::Y));
        assert_eq!(full.refuses(5, Role::Y, ColumnType::Numeric), Some(Refused::Full));
    }

    #[test]
    fn the_roles_choose_the_kind_until_the_user_does() {
        let kind = |roles: &[(usize, Role)]| draft(roles).kind(&facts);
        assert_eq!(kind(&[]), None);
        assert_eq!(kind(&[(0, Role::Y)]), Some("histogram"));
        assert_eq!(kind(&[(0, Role::Y), (1, Role::Color)]), Some("boxplot"));
        assert_eq!(kind(&[(0, Role::Y), (1, Role::X)]), Some("boxplot"));
        assert_eq!(kind(&[(0, Role::Y), (2, Role::X)]), Some("boxplot"));
        assert_eq!(kind(&[(0, Role::Y), (3, Role::X)]), Some("scatter"));
        assert_eq!(kind(&[(0, Role::Y), (4, Role::X)]), Some("series"));
        assert_eq!(kind(&[(1, Role::X)]), Some("bar"));
        // Too many names for an axis: only the kinds that do not band X.
        assert_eq!(kind(&[(0, Role::Y), (5, Role::X)]), Some("series"));
        // A pick stays while it fits, and comes back once it fits again.
        let picked = Draft { picked: Some("interval"), ..draft(&[(0, Role::Y), (1, Role::X)]) };
        assert_eq!(picked.kind(&facts), Some("interval"));
        assert_eq!(picked.without(0).kind(&facts), Some("bar"));
        assert_eq!(picked.without(0).with(0, Role::Y).kind(&facts), Some("interval"));
    }

    #[test]
    fn says_why_a_kind_does_not_fit() {
        let why = |roles: &[(usize, Role)], kind: &str| draft(roles).why_not(kind, &facts);
        assert_eq!(why(&[(1, Role::X)], "boxplot"), Some(Why::NeedsY));
        assert_eq!(why(&[(0, Role::Y), (1, Role::X)], "histogram"), Some(Why::NoX));
        assert_eq!(why(&[(0, Role::Y), (1, Role::X)], "scatter"), Some(Why::NeedsNumbersInX));
        assert_eq!(why(&[(0, Role::Y)], "bar"), Some(Why::NeedsX));
        assert_eq!(why(&[(0, Role::Y), (1, Role::X)], "map"), Some(Why::NeedsXAndColor));
        assert_eq!(why(&[(0, Role::Y), (5, Role::X)], "boxplot"), Some(Why::ManyAcross(60)));
        assert_eq!(why(&[(0, Role::Y), (3, Role::Color)], "boxplot"), Some(Why::ManyColors(20, 7)));
        assert_eq!(why(&[(0, Role::Y), (3, Role::Color)], "series"), None);
        let many = |_: usize| Facts { kind: ColumnType::Numeric, levels: 9000, values: 9000 };
        assert_eq!(draft(&[(0, Role::Y)]).why_not("individual", &many), Some(Why::ManyValues(5000)));
    }

    #[test]
    fn keeps_only_what_the_kind_uses() {
        let mut draft = draft(&[(0, Role::Y), (3, Role::X), (1, Role::Size)]);
        draft.settings.fit = true;
        draft.settings.means = true;
        draft.settings.statistic = "median".to_owned();
        let scatter = draft.settings_for("scatter");
        assert_eq!((scatter.size, scatter.fit, scatter.means, scatter.statistic.as_str()), (Some(1), true, false, "mean"));
        let bars = draft.without(0).settings_for("bar");
        assert_eq!((bars.size, bars.fit, bars.statistic.as_str()), (None, false, "count"));
    }

    fn js(value: &Value) -> Js {
        json::parse(&value.to_string()).unwrap()
    }

    #[test]
    fn every_dedicated_graph_takes_the_settings_it_is_given() {
        let sets: [&[(usize, Role)]; 7] = [
            &[(0, Role::Y)],
            &[(0, Role::Y), (1, Role::X)],
            &[(0, Role::Y), (3, Role::X)],
            &[(0, Role::Y), (3, Role::X), (1, Role::Color)],
            &[(0, Role::Y), (2, Role::X), (1, Role::Color)],
            &[(2, Role::X), (1, Role::Color)],
            &[(1, Role::X)],
        ];
        let mut opened = Vec::new();
        for roles in sets {
            for (kind, _) in KINDS {
                let draft = draft(roles);
                if draft.why_not(kind, &facts).is_some() {
                    continue;
                }
                let settings = draft.settings_for(kind);
                let own = js(&settings_json(&settings));
                assert!(runs("graph.builder", &own), "{own:?}");
                for (id, settings) in open_in(&settings, &facts) {
                    let settings = js(&settings);
                    assert!(runs(id, &settings), "{id} {settings:?}");
                    opened.push(id);
                }
                // Panels and filters have no dedicated graph.
                let panels = GraphBuilderSettings { panel: Some(5), ..settings };
                assert!(open_in(&panels, &facts).is_empty());
            }
        }
        opened.sort_unstable();
        opened.dedup();
        assert_eq!(
            opened,
            [
                "graph.advanced.heatmap",
                "graph.bar",
                "graph.boxplot",
                "graph.dotplot",
                "graph.histogram",
                "graph.individual-value",
                "graph.interval",
                "graph.scatterplot",
                "graph.time-series",
                "stat.anova.interaction",
                "stat.anova.main-effects",
                "stat.tables.cross-tabulation",
            ]
        );
        let sized = draft(&[(0, Role::Y), (3, Role::X), (2, Role::Size)]).settings_for("scatter");
        assert_eq!(open_in(&sized, &facts)[0].0, "graph.bubble");
    }

    #[test]
    fn undoes_and_does_again() {
        let mut steps = Steps::new(Draft::default());
        let one = Draft::default().with(0, Role::Y);
        assert!(steps.go(one.clone()) && !steps.go(one.clone()));
        assert!(steps.go(one.with(1, Role::X)));
        assert!(steps.undo() && *steps.now() == one && steps.can_redo());
        assert!(steps.redo() && !steps.redo());
        assert!(steps.undo() && steps.undo() && !steps.undo());
        // A new step after an undo drops what was undone.
        assert!(steps.go(one) && !steps.can_redo());
    }
}
