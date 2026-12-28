//! The check of a P2 test's result (`kind: "test"`): tables of typed cells and readings as
//! messages, which statlab-report's `views/test_result.rs` writes in words. Every table's columns
//! have a heading, a meaning (or null) and a format, and every row a cell for each column that its
//! format can write; a result may also carry decision charts (`is_chart`), plots of means (`is_plot`) and
//! power curves (`is_curve`), histograms of resampled statistics (`is_histogram`), clustered bars
//! (`is_bars`), Pre-Control charts (`is_zones`) and correlograms (`is_correlogram`). A decision chart may name its own key and its three lines (a control chart's). Whether a message's key names a text is the view's to check, since the texts
//! are statlab-report's.

use crate::json::{Js, array, every, get, is_bool, is_count, is_null, is_number, is_object, is_stat, is_text, number, text};

/// The formats a column or a message's value may have (`views/test_result.rs` says what each does).
fn is_format(format: &str) -> bool {
    let plain = |format: &str| {
        matches!(format, "count" | "number" | "typed" | "stat" | "data" | "p" | "df" | "percent")
            || ["fixed", "sig"].iter().any(|prefix| {
                format.strip_prefix(prefix).is_some_and(|digits| {
                    digits.len() == 1 && digits.as_bytes()[0].is_ascii_digit() && (*prefix == "fixed" || digits != "0")
                })
            })
    };
    format == "text" || plain(format) || format.strip_prefix("interval:").is_some_and(plain)
}

/// A message: `{ key, values }`, each value a text, a nested message or a formatted number. Nesting
/// stops at 64 levels: In plain words joins its sentences two at a time, so a long paragraph nests a
/// level for each sentence, and a list of pairs a level for each pair.
fn is_message(value: Option<&Js>, depth: usize) -> bool {
    let Some(Js::Object(_)) = value else { return false };
    let values = get(value, "values");
    is_text(get(value, "key"))
        && (values.is_none() || is_object(values))
        && match values {
            Some(Js::Object(entries)) => entries.iter().all(|(_, value)| is_value(Some(value), depth)),
            _ => true,
        }
}

/// How deep messages may nest.
const MAX_DEPTH: usize = 64;

/// A message's value.
fn is_value(value: Option<&Js>, depth: usize) -> bool {
    if is_text(value) {
        return true;
    }
    if is_object(value) && get(value, "key").is_some() {
        return depth < MAX_DEPTH && is_message(value, depth + 1);
    }
    let format = text(get(value, "f"));
    is_object(value) && format.is_some_and(is_format) && is_cell(format.unwrap_or_default(), get(value, "v"), depth)
}

/// A cell its format can write.
fn is_cell(format: &str, cell: Option<&Js>, depth: usize) -> bool {
    if format == "text" {
        return is_text(cell) || is_message(cell, depth + 1);
    }
    if format.starts_with("interval:") {
        return is_null(cell) || array(cell).is_some_and(|ends| ends.len() == 2 && ends.iter().all(|end| is_stat(Some(end))));
    }
    if format == "count" {
        return is_null(cell) || is_count(cell);
    }
    is_stat(cell)
}

fn is_table(table: Option<&Js>) -> bool {
    let formats: Vec<&str> = array(get(table, "formats")).unwrap_or_default().iter().filter_map(|format| text(Some(format))).collect();
    let width = formats.len();
    let sized = |key| array(get(table, key)).is_some_and(|items| items.len() == width);
    is_object(table)
        && width > 0
        && sized("formats")
        && formats.iter().all(|format| is_format(format))
        && is_message(get(table, "caption"), 0)
        && sized("head")
        && every(get(table, "head"), |head| is_message(head, 0))
        && sized("titles")
        && every(get(table, "titles"), |title| is_null(title) || is_message(title, 0))
        && every(get(table, "rows"), |row| {
            array(row).is_some_and(|cells| {
                cells.len() == width && cells.iter().zip(&formats).all(|(cell, format)| is_cell(format, Some(cell), 0))
            })
        })
}

/// A decision chart (the analysis of means): a point per label against a center line and limits
/// that may change from point to point, with its title and axes' titles as messages.
fn is_chart(chart: Option<&Js>) -> bool {
    let width = array(get(chart, "labels")).map_or(0, <[Js]>::len);
    let sized = |key| array(get(chart, key)).is_some_and(|items| items.len() == width);
    is_object(chart)
        && width > 0
        && every(get(chart, "labels"), is_text)
        && is_message(get(chart, "title"), 0)
        && is_message(get(chart, "xTitle"), 0)
        && is_message(get(chart, "yTitle"), 0)
        && is_number(get(chart, "center"))
        && ["points", "lower", "upper"].iter().all(|key| sized(key) && every(get(chart, key), is_stat))
        && (get(chart, "key").is_none() || is_message(get(chart, "key"), 0))
        && (get(chart, "lines").is_none()
            || array(get(chart, "lines")).is_some_and(|names| names.len() == 3 && names.iter().all(|name| is_message(Some(name), 0))))
}

/// A bar chart of clustered bars (the components of variation of a gage study): categories along
/// the bottom, and for each named series a value or a gap in each category, on one vertical axis.
fn is_bars(bars: Option<&Js>) -> bool {
    let width = array(get(bars, "categories")).map_or(0, <[Js]>::len);
    is_object(bars)
        && width > 0
        && is_message(get(bars, "title"), 0)
        && is_message(get(bars, "yTitle"), 0)
        && every(get(bars, "categories"), |category| is_message(category, 0))
        && array(get(bars, "series")).is_some_and(|series| !series.is_empty())
        && every(get(bars, "series"), |line| {
            is_object(line)
                && is_message(get(line, "name"), 0)
                && array(get(line, "values")).is_some_and(|values| values.len() == width)
                && every(get(line, "values"), is_stat)
        })
}

/// A plot of means (the main effects and interaction plots): panels that share one vertical axis,
/// each with its levels and a line or more of means across them (a mean may be missing), and a
/// reference line at the overall mean, if there is one.
fn is_plot(plot: Option<&Js>) -> bool {
    let is_panel = |panel: &Js| {
        let panel = Some(panel);
        let width = array(get(panel, "labels")).map_or(0, <[Js]>::len);
        is_object(panel)
            && width > 0
            && every(get(panel, "labels"), is_text)
            && is_message(get(panel, "title"), 0)
            && is_message(get(panel, "xTitle"), 0)
            && array(get(panel, "series")).is_some_and(|series| !series.is_empty())
            && every(get(panel, "series"), |line| {
                is_object(line)
                    && (is_null(get(line, "name")) || is_text(get(line, "name")))
                    && array(get(line, "values")).is_some_and(|values| values.len() == width)
                    && every(get(line, "values"), is_stat)
            })
    };
    is_object(plot)
        && is_message(get(plot, "title"), 0)
        && is_message(get(plot, "yTitle"), 0)
        && (is_null(get(plot, "reference")) || is_number(get(plot, "reference")))
        && array(get(plot, "panels")).is_some_and(|panels| !panels.is_empty() && panels.iter().all(is_panel))
}

/// A plot of curves on numeric axes (the power curves): lines of points, each x finite and each y
/// a number or missing, and the table's points marked on them; a plot of points alone (a
/// regression's residuals against its fits) has no lines.
fn is_curve(curve: Option<&Js>) -> bool {
    let is_line = |line: &Js| {
        let line = Some(line);
        let width = array(get(line, "xs")).map_or(0, <[Js]>::len);
        is_object(line)
            && (is_text(get(line, "name")) || is_message(get(line, "name"), 0))
            && width > 0
            && every(get(line, "xs"), is_number)
            && array(get(line, "ys")).is_some_and(|ys| ys.len() == width)
            && every(get(line, "ys"), is_stat)
            && (get(line, "dashed").is_none() || matches!(get(line, "dashed"), Some(Js::Bool(_))))
            && (get(line, "color").is_none() || number(get(line, "color")).is_some_and(|k| k >= 0.0 && k.fract() == 0.0 && k < 64.0))
    };
    let optional_message = |key| get(curve, key).is_none() || is_message(get(curve, key), 0);
    is_object(curve)
        && is_message(get(curve, "title"), 0)
        && is_message(get(curve, "xTitle"), 0)
        && is_message(get(curve, "yTitle"), 0)
        && array(get(curve, "series")).is_some_and(|series| series.iter().all(is_line))
        && (array(get(curve, "series")).is_some_and(|series| !series.is_empty())
            || array(get(curve, "marks")).is_some_and(|marks| !marks.is_empty()))
        && every(get(curve, "marks"), |mark| array(mark).is_some_and(|pair| pair.len() == 2 && pair.iter().all(|v| is_number(Some(v)))))
        && (get(curve, "fitY").is_none() || matches!(get(curve, "fitY"), Some(Js::Bool(_))))
        && (get(curve, "reference").is_none() || is_number(get(curve, "reference")))
        && optional_message("referenceName")
        && optional_message("key")
}

/// A Pre-Control chart (P5): each reading or a gap, with its zone (green, yellow or red on either
/// side, or none where the reading is missing), the specification limits and pre-control lines it
/// has, and the readings where production started and those that brought a signal.
fn is_zones(chart: Option<&Js>) -> bool {
    let width = array(get(chart, "values")).map_or(0, <[Js]>::len);
    let level = |key| is_null(get(chart, key)) || is_number(get(chart, key));
    let places = |key| every(get(chart, key), |i| is_count(i) && number(i).is_some_and(|i| i < width as f64));
    is_object(chart)
        && width > 0
        && is_message(get(chart, "title"), 0)
        && is_message(get(chart, "xTitle"), 0)
        && is_message(get(chart, "yTitle"), 0)
        && is_message(get(chart, "key"), 0)
        && array(get(chart, "names")).is_some_and(|names| names.len() == 3 && names.iter().all(|name| is_message(Some(name), 0)))
        && array(get(chart, "lines")).is_some_and(|names| names.len() == 4 && names.iter().all(|name| is_message(Some(name), 0)))
        && every(get(chart, "values"), is_stat)
        && array(get(chart, "zones")).is_some_and(|zones| zones.len() == width)
        && every(get(chart, "zones"), |zone| {
            is_null(zone) || matches!(text(zone), Some("green" | "yellowLow" | "yellowHigh" | "redLow" | "redHigh"))
        })
        && ["lsl", "usl", "lowerLine", "upperLine"].iter().all(|key| level(key))
        && (is_number(get(chart, "lsl")) || is_number(get(chart, "usl")))
        && places("qualified")
        && places("signals")
}

/// A correlogram (P9): the autocorrelation, partial autocorrelation or cross correlation at each
/// lag, whole numbers in rising order (negative ones for cross correlation), each value a number
/// or a gap, and each lag's limit, a number at least 0.
fn is_correlogram(chart: Option<&Js>) -> bool {
    let lags = array(get(chart, "lags")).unwrap_or_default();
    let width = lags.len();
    let sized = |key| array(get(chart, key)).is_some_and(|items| items.len() == width);
    is_object(chart)
        && width > 0
        && is_message(get(chart, "title"), 0)
        && is_message(get(chart, "xTitle"), 0)
        && is_message(get(chart, "yTitle"), 0)
        && is_message(get(chart, "key"), 0)
        && is_message(get(chart, "limitLine"), 0)
        && lags.iter().all(|lag| number(Some(lag)).is_some_and(|lag| lag.fract() == 0.0 && lag.abs() <= 1e6))
        && lags.windows(2).all(|pair| number(Some(&pair[0])) < number(Some(&pair[1])))
        && sized("values")
        && every(get(chart, "values"), is_stat)
        && sized("limits")
        && every(get(chart, "limits"), |limit| number(limit).is_some_and(|limit| limit >= 0.0 && limit.is_finite()))
}

/// A histogram of resampled statistics (bootstrapping and the randomization test): bars over
/// edges in rising order, one count fewer than edges, and vertical lines at named values (the
/// observed statistic, an interval's ends).
fn is_histogram(histogram: Option<&Js>) -> bool {
    let edges = array(get(histogram, "edges")).unwrap_or_default();
    is_object(histogram)
        && is_message(get(histogram, "title"), 0)
        && is_message(get(histogram, "xTitle"), 0)
        && is_message(get(histogram, "yTitle"), 0)
        && edges.len() >= 2
        && edges.iter().all(|edge| is_number(Some(edge)))
        && edges.windows(2).all(|pair| number(Some(&pair[0])) < number(Some(&pair[1])))
        && array(get(histogram, "counts")).is_some_and(|counts| counts.len() + 1 == edges.len())
        && every(get(histogram, "counts"), is_count)
        && every(get(histogram, "lines"), |line| is_object(line) && is_number(get(line, "at")) && is_message(get(line, "name"), 0))
        && (get(histogram, "key").is_none() || is_message(get(histogram, "key"), 0))
        && (get(histogram, "curve").is_none()
            || every(get(histogram, "curve"), |point| {
                array(point).is_some_and(|pair| pair.len() == 2 && pair.iter().all(|v| is_number(Some(v))))
            }))
}

/// An effects plot of a factorial design (P7): a Pareto chart of the effects' sizes, or the effects
/// against their normal or half-normal scores, each with its name and whether it is significant.
fn is_effects(plot: Option<&Js>) -> bool {
    let width = array(get(plot, "labels")).map_or(0, <[Js]>::len);
    let sized = |key| array(get(plot, key)).is_some_and(|items| items.len() == width);
    let kind = text(get(plot, "kind"));
    is_object(plot)
        && width > 0
        && matches!(kind, Some("pareto" | "normal" | "halfNormal"))
        && is_message(get(plot, "title"), 0)
        && is_message(get(plot, "xTitle"), 0)
        && is_message(get(plot, "yTitle"), 0)
        && is_message(get(plot, "key"), 0)
        && every(get(plot, "labels"), is_text)
        && sized("values")
        && every(get(plot, "values"), is_number)
        && sized("significant")
        && every(get(plot, "significant"), |flag| matches!(flag, Some(Js::Bool(_))))
        && if kind == Some("pareto") {
            get(plot, "scores").is_none() || array(get(plot, "scores")).is_some_and(<[Js]>::is_empty)
        } else {
            sized("scores") && every(get(plot, "scores"), is_number)
        }
        && (get(plot, "reference").is_none() || is_null(get(plot, "reference")) || is_number(get(plot, "reference")))
        && (get(plot, "referenceName").is_none() || is_null(get(plot, "referenceName")) || is_message(get(plot, "referenceName"), 0))
        && (get(plot, "scale").is_none() || is_null(get(plot, "scale")) || is_number(get(plot, "scale")))
}

/// A contour, 3D surface or 3D wireframe plot (P7): a grid of at least 2 × 2 finite values, at
/// most 101 a side, X and Y rising, the contour levels rising, and the rows it was spread from.
fn is_surface(plot: Option<&Js>) -> bool {
    let numbers = |key| array(get(plot, key)).map_or(Vec::new(), |items| items.iter().map(|v| number(Some(v))).collect::<Vec<_>>());
    let rising = |values: &[Option<f64>]| values.iter().all(|v| v.is_some_and(f64::is_finite)) && values.windows(2).all(|w| w[0] < w[1]);
    let (xs, ys, levels) = (numbers("xs"), numbers("ys"), numbers("levels"));
    let rows = array(get(plot, "z"));
    is_object(plot)
        && matches!(text(get(plot, "kind")), Some("contour" | "surface" | "wireframe"))
        && is_message(get(plot, "title"), 0)
        && is_message(get(plot, "xTitle"), 0)
        && is_message(get(plot, "yTitle"), 0)
        && is_message(get(plot, "zTitle"), 0)
        && is_message(get(plot, "key"), 0)
        && (2..=101).contains(&xs.len())
        && (2..=101).contains(&ys.len())
        && rising(&xs)
        && rising(&ys)
        && rows.is_some_and(|rows| {
            rows.len() == ys.len()
                && rows.iter().all(|row| {
                    array(Some(row))
                        .is_some_and(|row| row.len() == xs.len() && row.iter().all(|v| number(Some(v)).is_some_and(f64::is_finite)))
                })
        })
        && (get(plot, "levels").is_none() || (array(get(plot, "levels")).is_some() && levels.len() <= 6 && rising(&levels)))
        && (get(plot, "points").is_none()
            || every(get(plot, "points"), |p| {
                array(p).is_some_and(|p| p.len() == 3 && p.iter().all(|v| number(Some(v)).is_some_and(f64::is_finite)))
            }))
}

/// The concentration chart's map (P5): a grid of counts over cells, X across and Y up, the cells'
/// edges rising along each axis (one more edge than cells), every count 0 or more.
fn is_heatmap(plot: Option<&Js>) -> bool {
    let numbers = |key| array(get(plot, key)).map_or(Vec::new(), |items| items.iter().map(|v| number(Some(v))).collect::<Vec<_>>());
    let rising = |values: &[Option<f64>]| values.iter().all(|v| v.is_some_and(f64::is_finite)) && values.windows(2).all(|w| w[0] < w[1]);
    let (xs, ys) = (numbers("xEdges"), numbers("yEdges"));
    is_object(plot)
        && is_message(get(plot, "title"), 0)
        && is_message(get(plot, "xTitle"), 0)
        && is_message(get(plot, "yTitle"), 0)
        && is_message(get(plot, "keyTitle"), 0)
        && is_message(get(plot, "key"), 0)
        && (2..=101).contains(&xs.len())
        && (2..=101).contains(&ys.len())
        && rising(&xs)
        && rising(&ys)
        && array(get(plot, "counts")).is_some_and(|rows| {
            rows.len() + 1 == ys.len()
                && rows.iter().all(|row| {
                    array(Some(row)).is_some_and(|row| {
                        row.len() + 1 == xs.len() && row.iter().all(|v| number(Some(v)).is_some_and(|c| c.is_finite() && c >= 0.0))
                    })
                })
        })
}

/// A map of categories (P10's heatmap and correlogram): a value, or none, for each row and column
/// (at most 200 each), with how many rows of data each rests on, its p-value and its marks if given,
/// and the breaks between the bands of color, rising. The correlogram's kinds, "square" and
/// "triangle", take the same names both ways.
fn is_category_map(plot: Option<&Js>) -> bool {
    let kind = text(get(plot, "kind"));
    let size = |key| {
        let names = array(get(plot, key)).unwrap_or_default();
        names.iter().all(|name| is_text(Some(name))).then_some(names.len()).filter(|n| (1..=200).contains(n))
    };
    let (Some(rows), Some(columns)) = (size("rows"), size("columns")) else { return false };
    let grid = |key: &str, cell: &dyn Fn(Option<&Js>) -> bool| {
        array(get(plot, key)).is_some_and(|lines| {
            lines.len() == rows
                && lines
                    .iter()
                    .all(|line| array(Some(line)).is_some_and(|line| line.len() == columns && line.iter().all(|v| cell(Some(v)))))
        })
    };
    let maybe = |key: &str, cell: &dyn Fn(Option<&Js>) -> bool| get(plot, key).is_none_or(|v| is_null(Some(v))) || grid(key, cell);
    let finite = |v: Option<&Js>| is_null(v) || number(v).is_some_and(f64::is_finite);
    let breaks: Option<Vec<f64>> =
        array(get(plot, "breaks")).and_then(|items| items.iter().map(|v| number(Some(v)).filter(|b| b.is_finite())).collect());
    is_object(plot)
        && matches!(kind, Some("table" | "square" | "triangle"))
        && (kind == Some("table") || (rows == columns && rows >= 2))
        && ["title", "rowTitle", "columnTitle", "keyTitle", "key"].iter().all(|key| is_message(get(plot, key), 0))
        && grid("values", &finite)
        && maybe("counts", &is_count)
        && maybe("p", &finite)
        && maybe("bold", &is_bool)
        && maybe("dots", &is_bool)
        && text(get(plot, "format")).is_some_and(|format| is_format(format) && format != "text" && !format.starts_with("interval:"))
        && is_bool(get(plot, "show"))
        && is_bool(get(plot, "diverging"))
        && breaks.is_some_and(|breaks| breaks.len() <= 8 && breaks.windows(2).all(|w| w[0] < w[1]))
}

/// The Graph builder's picture (P10): one of ten kinds in at most 24 panels, each with its groups:
/// where each stands (a place among X's labels and among the colors), its count and the numbers its
/// marks need, every list a sensible length.
fn is_panels(plot: Option<&Js>) -> bool {
    let kind = text(get(plot, "kind")).unwrap_or_default();
    let names = |key: &str, most: usize| {
        let names = array(get(plot, key)).unwrap_or_default();
        names.iter().all(|name| is_text(Some(name))).then_some(names.len()).filter(|n| *n <= most)
    };
    let (Some(mut labels), Some(colors)) = (names("labels", 50), names("colors", 50)) else { return false };
    // P12: model comparison. X's labels may be messages instead, where StatLab names them itself.
    if let Some(named) = array(get(plot, "labelNames")) {
        if labels > 0 || named.len() > 50 || !named.iter().all(|name| is_message(Some(name), 0)) {
            return false;
        }
        labels = named.len();
    }
    let maybe =
        |of: Option<&Js>, key: &str, test: &dyn Fn(Option<&Js>) -> bool| get(of, key).is_none_or(|v| is_null(Some(v)) || test(Some(v)));
    let numbers = |most: usize| move |v: Option<&Js>| array(v).is_some_and(|v| v.len() <= most) && every(v, is_number);
    let place = |among: usize| move |v: Option<&Js>| is_count(v) && number(v).is_some_and(|at| at < among as f64);
    let line = |v: Option<&Js>| is_object(v) && ["intercept", "slope", "from", "to"].iter().all(|key| is_number(get(v, key)));
    let is_group = |group: Option<&Js>| {
        is_object(group)
            && is_count(get(group, "N"))
            && maybe(group, "x", &place(labels))
            && maybe(group, "color", &place(colors))
            && ["mean", "value", "median", "q1", "q3", "low", "high"].iter().all(|key| maybe(group, key, &is_number))
            && maybe(group, "values", &numbers(5000))
            && maybe(group, "centers", &numbers(5000))
            && maybe(group, "counts", &numbers(5000))
            && maybe(group, "line", &line)
            && maybe(group, "points", &|v| {
                let wide = |point: Option<&Js>| {
                    array(point).is_some_and(|p| (2..=3).contains(&p.len()) && is_number(p.first())) && every(point, is_stat)
                };
                array(v).is_some_and(|v| v.len() <= 20_000) && every(v, wide)
            })
    };
    let is_panel = |panel: Option<&Js>| {
        is_object(panel)
            && maybe(panel, "title", &|v| is_message(v, 0))
            && is_message(get(panel, "yTitle"), 0)
            && is_count(get(panel, "y"))
            && text(get(panel, "format")).is_some_and(is_format)
            && maybe(panel, "edges", &numbers(2000))
            && maybe(panel, "breaks", &numbers(8))
            && maybe(panel, "width", &is_number)
            && array(get(panel, "groups")).is_some_and(|groups| groups.len() <= 2500)
            && every(get(panel, "groups"), is_group)
    };
    is_object(plot)
        && crate::settings::BUILDER_KINDS.contains(&kind)
        && is_message(get(plot, "title"), 0)
        && is_message(get(plot, "key"), 0)
        && ["xTitle", "colorTitle"].iter().all(|key| maybe(plot, key, &|v| is_message(v, 0)))
        && ["shared", "connect", "means", "fit"].iter().all(|key| is_bool(get(plot, key)))
        && maybe(plot, "length", &is_count)
        && maybe(plot, "ticks", &|v| {
            array(v).is_some_and(|v| v.len() <= 50)
                && every(v, |tick| array(tick).is_some_and(|t| t.len() == 2 && is_number(t.first()) && is_text(t.get(1))))
        })
        && array(get(plot, "panels")).is_some_and(|panels| (1..=24).contains(&panels.len()))
        && every(get(plot, "panels"), is_panel)
}

/// A dendrogram (P9's cluster analyses): 2 to 2,000 items' names, one join fewer, each of two
/// nodes made before it (the items, then the joins in order) at a finite height, each node joined
/// once; each item's final cluster if given, and the cut's height.
fn is_dendrogram(plot: Option<&Js>) -> bool {
    let n = array(get(plot, "labels")).map_or(0, <[Js]>::len);
    let joins = array(get(plot, "joins")).map_or(&[][..], |j| j);
    let mut used = vec![false; (2 * n).saturating_sub(1)];
    let tree = (2..=2000).contains(&n)
        && joins.len() + 1 == n
        && joins.iter().enumerate().all(|(i, join)| {
            let Some([a, b, h]) = array(Some(join)).and_then(|j| <&[Js; 3]>::try_from(j).ok()) else { return false };
            let node = |v: &Js| number(Some(v)).filter(|x| x.fract() == 0.0 && *x >= 0.0 && *x < (n + i) as f64).map(|x| x as usize);
            match (node(a), node(b), number(Some(h))) {
                (Some(a), Some(b), Some(h)) if a != b && h.is_finite() && !used[a] && !used[b] => {
                    used[a] = true;
                    used[b] = true;
                    true
                }
                _ => false,
            }
        });
    is_object(plot)
        && is_message(get(plot, "title"), 0)
        && is_message(get(plot, "yTitle"), 0)
        && is_message(get(plot, "key"), 0)
        && every(get(plot, "labels"), is_text)
        && tree
        && (get(plot, "groups").is_none()
            || array(get(plot, "groups")).is_some_and(|g| {
                g.len() == n && g.iter().all(|v| number(Some(v)).is_some_and(|k| k.fract() == 0.0 && (0.0..2000.0).contains(&k)))
            }))
        && (get(plot, "cut").is_none() || is_null(get(plot, "cut")) || number(get(plot, "cut")).is_some_and(f64::is_finite))
}

/// Probability plots up to four to a graph (P11's distribution identification and Johnson
/// transformation): each with its values and their places on a distribution's scale, the line and
/// its limits at given places, and the percents marked.
fn is_fits(graph: Option<&Js>) -> bool {
    let list = |plot: &Js, key: &str| array(get(Some(plot), key)).map_or(&[][..], |items| items).to_vec();
    let finite = |v: &Js| number(Some(v)).is_some_and(f64::is_finite);
    let is_plot = |plot: Option<&Js>| {
        let Some(plot) = plot.filter(|plot| is_object(Some(plot))) else { return false };
        let at = |key| get(Some(plot), key);
        let (xs, scores, heights) = (list(plot, "xs"), list(plot, "scores"), list(plot, "heights"));
        let along = |key: &str| {
            let values = list(plot, key);
            values.len() == heights.len() && values.iter().all(|v| is_null(Some(v)) || finite(v))
        };
        is_message(at("title"), 0)
            && is_message(at("note"), 0)
            && is_message(at("xTitle"), 0)
            && matches!(at("log"), Some(Js::Bool(_)))
            && (2..=1000).contains(&xs.len())
            && xs.len() == scores.len()
            && xs.iter().chain(&scores).chain(&heights).all(finite)
            && along("line")
            && along("lower")
            && along("upper")
            && every(at("ticks"), |tick| array(tick).is_some_and(|tick| tick.len() == 2 && tick.iter().all(finite)))
    };
    is_object(graph)
        && ["title", "yTitle", "key"].iter().all(|key| is_message(get(graph, key), 0))
        && every(get(graph, "shares"), |share| share.is_some_and(finite))
        && array(get(graph, "plots")).is_some_and(|plots| (1..=4).contains(&plots.len()))
        && every(get(graph, "plots"), is_plot)
}

/// A chart of variation by nested or crossed factors (P5's multi-vari and variability charts):
/// 1 to 1,000 slots, rows of labels each spanning slots in order, each slot's values (or none),
/// lines at slots within the range, and an optional lower panel on the same slots.
fn is_variation(plot: Option<&Js>) -> bool {
    let slots = number(get(plot, "slots")).filter(|n| n.fract() == 0.0 && (1.0..=1000.0).contains(n)).unwrap_or(0.0);
    let is_line = |line: Option<&Js>| {
        let width = array(get(line, "xs")).map_or(0, <[Js]>::len);
        is_object(line)
            && (get(line, "name").is_none() || is_null(get(line, "name")) || is_message(get(line, "name"), 0))
            && width > 0
            && every(get(line, "xs"), |x| number(x).is_some_and(|x| x.is_finite() && x >= -0.5 && x <= slots - 0.5))
            && array(get(line, "ys")).is_some_and(|ys| ys.len() == width)
            && every(get(line, "ys"), is_stat)
            && ["dashed", "marks"].iter().all(|key| get(line, key).is_none() || matches!(get(line, key), Some(Js::Bool(_))))
            && (get(line, "color").is_none() || number(get(line, "color")).is_some_and(|k| k >= 0.0 && k.fract() == 0.0 && k < 64.0))
    };
    let is_row = |row: Option<&Js>| {
        is_object(row)
            && is_text(get(row, "name"))
            && every(get(row, "labels"), |span| {
                let end = |key| number(get(span, key)).filter(|v| v.fract() == 0.0 && *v >= 0.0 && *v < slots);
                is_object(span) && is_text(get(span, "text")) && end("from").zip(end("to")).is_some_and(|(a, b)| a <= b)
            })
    };
    let reference = |panel| {
        (get(panel, "reference").is_none() || is_null(get(panel, "reference")) || is_number(get(panel, "reference")))
            && (get(panel, "referenceName").is_none() || is_message(get(panel, "referenceName"), 0))
    };
    let lower = get(plot, "lower");
    slots > 0.0
        && is_object(plot)
        && is_message(get(plot, "title"), 0)
        && is_message(get(plot, "yTitle"), 0)
        && array(get(plot, "rows")).is_some_and(|rows| (1..=4).contains(&rows.len()) && rows.iter().all(|row| is_row(Some(row))))
        && (get(plot, "points").is_none()
            || array(get(plot, "points")).is_some_and(|points| {
                (points.is_empty() || points.len() as f64 == slots)
                    && points.iter().all(|values| array(Some(values)).is_some_and(|values| values.iter().all(|v| is_number(Some(v)))))
            }))
        && every(get(plot, "lines"), is_line)
        && reference(plot)
        && (lower.is_none()
            || is_null(lower)
            || (is_object(lower) && is_message(get(lower, "yTitle"), 0) && every(get(lower, "lines"), is_line) && reference(lower)))
}

/// A parallel coordinates plot (P10): 2 to 20 axes with their ends, up to 7 groups and the one on
/// top, and up to 2,000 lines, each a place from 0 to 1 (or none) on every axis.
fn is_parallel(plot: Option<&Js>) -> bool {
    let axes = array(get(plot, "axes")).map_or(0, <[Js]>::len);
    let groups = array(get(plot, "groups")).map_or(0, <[Js]>::len);
    let whole = |v: Option<&Js>, below: usize| number(v).is_some_and(|x| x.fract() == 0.0 && x >= 0.0 && x < below as f64);
    is_object(plot)
        && is_message(get(plot, "title"), 0)
        && is_message(get(plot, "key"), 0)
        && (2..=20).contains(&axes)
        && every(get(plot, "axes"), |axis| {
            is_object(axis) && is_text(get(axis, "name")) && is_number(get(axis, "bottom")) && is_number(get(axis, "top"))
        })
        && is_text(get(plot, "groupTitle"))
        && groups <= 7
        && every(get(plot, "groups"), is_text)
        && (get(plot, "top").is_none() || is_null(get(plot, "top")) || whole(get(plot, "top"), groups))
        && array(get(plot, "lines")).is_some_and(|lines| {
            lines.len() <= 2000
                && lines.iter().all(|line| {
                    let line = Some(line);
                    is_object(line)
                        && is_count(get(line, "row"))
                        && whole(get(line, "group"), groups.max(1))
                        && array(get(line, "at")).is_some_and(|at| {
                            at.len() == axes
                                && at.iter().all(|v| is_null(Some(v)) || number(Some(v)).is_some_and(|v| (0.0..=1.0).contains(&v)))
                        })
                })
        })
}

/// A binned scatterplot (P10): each bin's centre and count, the bins' widths, the least-squares
/// line and, if asked, each strip's mean with its standard error.
fn is_binned(plot: Option<&Js>) -> bool {
    let finite = |v: &Js| number(Some(v)).is_some_and(f64::is_finite);
    let width = |key| number(get(plot, key)).is_some_and(|w| w > 0.0 && w.is_finite());
    is_object(plot)
        && ["title", "xTitle", "yTitle", "keyTitle", "key"].iter().all(|key| is_message(get(plot, key), 0))
        && ["hexagons", "log"].iter().all(|key| matches!(get(plot, key), Some(Js::Bool(_))))
        && width("xWidth")
        && width("yWidth")
        && array(get(plot, "cells")).is_some_and(|cells| {
            (1..=10_500).contains(&cells.len())
                && cells.iter().all(|cell| {
                    array(Some(cell)).is_some_and(|c| c.len() == 3 && c.iter().all(finite) && number(Some(&c[2])).is_some_and(|c| c >= 1.0))
                })
        })
        && (is_null(get(plot, "line")) || array(get(plot, "line")).is_some_and(|line| line.len() == 2 && line.iter().all(finite)))
        && array(get(plot, "means")).is_some_and(|means| {
            means.len() <= 200
                && means.iter().all(|mean| {
                    array(Some(mean)).is_some_and(|c| c.len() == 3 && c[..2].iter().all(finite) && (is_null(Some(&c[2])) || finite(&c[2])))
                })
        })
}

/// A wafer plot (P10): the wafer's size, notch and edge exclusion, how it is colored, and 1 to 25
/// maps, each its sites (x, y, value, code and whether the edge leaves it out) and its shading, a
/// square mesh or none.
fn is_wafers(plot: Option<&Js>) -> bool {
    let finite = |v: Option<&Js>| number(v).is_some_and(f64::is_finite);
    let size = |key| number(get(plot, key)).filter(|v| v.is_finite());
    let kind = text(get(plot, "kind"));
    let codes = array(get(plot, "codes")).map_or(0, <[Js]>::len);
    let is_site = |site: &Js| {
        array(Some(site)).is_some_and(|s| {
            s.len() == 5
                && s[..3].iter().all(|v| finite(Some(v)))
                && (is_null(Some(&s[3])) || number(Some(&s[3])).is_some_and(|c| c.fract() == 0.0 && c >= 0.0 && c < codes as f64))
                && matches!(s[4], Js::Bool(_))
        })
    };
    let is_shading = |mesh: Option<&Js>| {
        array(mesh).is_some_and(|rows| {
            rows.is_empty()
                || ((2..=101).contains(&rows.len())
                    && rows
                        .iter()
                        .all(|row| array(Some(row)).is_some_and(|row| row.len() == rows.len() && row.iter().all(|v| finite(Some(v))))))
        })
    };
    is_object(plot)
        && ["title", "keyTitle", "key"].iter().all(|key| is_message(get(plot, key), 0))
        && size("diameter").is_some_and(|d| d > 0.0 && size("exclusion").is_some_and(|e| e >= 0.0 && e < d / 2.0))
        && text(get(plot, "notch")).is_some_and(|notch| ["bottom", "top", "left", "right"].contains(&notch))
        && kind.is_some_and(|kind| ["sequential", "diverging", "codes"].contains(&kind))
        && finite(get(plot, "low"))
        && finite(get(plot, "high"))
        && (finite(get(plot, "target")) || (kind != Some("diverging") && is_null(get(plot, "target"))))
        && every(get(plot, "codes"), is_text)
        && array(get(plot, "passes")).is_some_and(|passes| passes.len() == codes && passes.iter().all(|v| matches!(v, Js::Bool(_))))
        && text(get(plot, "format")).is_some_and(is_format)
        && array(get(plot, "maps")).is_some_and(|maps| {
            (1..=25).contains(&maps.len())
                && maps.iter().all(|map| {
                    let map = Some(map);
                    is_object(map)
                        && is_text(get(map, "name"))
                        && array(get(map, "sites")).is_some_and(|sites| (1..=5000).contains(&sites.len()) && sites.iter().all(is_site))
                        && is_shading(get(map, "shading"))
                })
        })
}

/// A map of points (P11): 1 to 100 sets of points, each with its points' names or rows if any.
fn is_point_map(map: Option<&Js>) -> bool {
    let finite = |v: &Js| number(Some(v)).is_some_and(f64::is_finite);
    is_object(map)
        && ["title", "xTitle", "yTitle", "key"].iter().all(|key| is_message(get(map, key), 0))
        && matches!(get(map, "square"), Some(Js::Bool(_)))
        && (get(map, "diagonal").is_none() || is_bool(get(map, "diagonal")))
        && array(get(map, "sets")).is_some_and(|sets| {
            (1..=100).contains(&sets.len())
                && sets.iter().all(|set| {
                    let set = Some(set);
                    let name = get(set, "name");
                    let absent = |key: &str| get(set, key).is_none_or(|own| is_null(Some(own)));
                    is_object(set)
                        && (is_text(name) || is_message(name, 0))
                        && array(get(set, "points")).is_some_and(|points| {
                            points.iter().all(|point| array(Some(point)).is_some_and(|point| point.len() == 2 && point.iter().all(finite)))
                                && (absent("names")
                                    || array(get(set, "names"))
                                        .is_some_and(|names| names.len() == points.len() && names.iter().all(|name| is_text(Some(name)))))
                                && (absent("rows")
                                    || array(get(set, "rows")).is_some_and(|rows| {
                                        rows.len() == points.len()
                                            && rows.iter().all(|row| number(Some(row)).is_some_and(|row| row >= 1.0 && row.fract() == 0.0))
                                    }))
                        })
                })
        })
}

/// A decision tree's outline (P12): each node after the one it hangs from, with its messages, whether
/// it is a leaf, and its classes' shares or its mean's place, from 0 to 1; at most 200 nodes.
fn is_outline(plot: Option<&Js>) -> bool {
    let share = |v: Option<&Js>| number(v).is_some_and(|v| (0.0..=1.0).contains(&v));
    let classes = array(get(plot, "classes")).unwrap_or_default();
    is_object(plot)
        && is_message(get(plot, "title"), 0)
        && is_message(get(plot, "key"), 0)
        && every(get(plot, "classes"), is_text)
        && array(get(plot, "nodes")).is_some_and(|nodes| {
            (1..=200).contains(&nodes.len())
                && nodes.iter().enumerate().all(|(i, node)| {
                    let node = Some(node);
                    let parent = get(node, "parent");
                    is_object(node)
                        && if i == 0 {
                            parent.is_none() || is_null(parent)
                        } else {
                            is_count(parent) && number(parent).is_some_and(|k| k < i as f64)
                        }
                        && is_message(get(node, "test"), 0)
                        && is_message(get(node, "says"), 0)
                        && get(node, "note").is_none_or(|note| is_message(Some(note), 0))
                        && is_bool(get(node, "leaf"))
                        && if classes.is_empty() {
                            share(get(node, "at"))
                        } else {
                            array(get(node, "shares"))
                                .is_some_and(|shares| shares.len() == classes.len() && shares.iter().all(|v| share(Some(v))))
                        }
                })
        })
}

/// A graph of life data (P11): panels, each with its scale (a distribution's own, percents or any
/// values) and a series for each sample or way to fail: its points and staircase as pairs of a time
/// and a percent, the times units still running came off, and its fitted line with limits.
fn is_life(plot: Option<&Js>) -> bool {
    let finite = |v: Option<&Js>| number(v).is_some_and(f64::is_finite);
    let pairs = |series: Option<&Js>, key: &str| {
        array(get(series, key)).is_some_and(|items| {
            items.iter().all(|pair| array(Some(pair)).is_some_and(|pair| pair.len() == 2 && pair.iter().all(|v| finite(Some(v)))))
        })
    };
    let is_line = |line: Option<&Js>| {
        let width = array(get(line, "at")).map_or(0, <[Js]>::len);
        width > 0
            && every(get(line, "at"), is_number)
            && ["value", "lower", "upper"]
                .iter()
                .all(|key| array(get(line, key)).is_some_and(|items| items.len() == width) && every(get(line, key), is_stat))
    };
    let is_series = |series: &Js| {
        let series = Some(series);
        is_object(series)
            && is_message(get(series, "name"), 0)
            && is_count(get(series, "color"))
            && number(get(series, "color")).is_some_and(|k| k < 64.0)
            && pairs(series, "points")
            && pairs(series, "steps")
            && every(get(series, "running"), is_number)
            && (is_null(get(series, "line")) || is_line(get(series, "line")))
    };
    let is_panel = |panel: &Js| {
        let panel = Some(panel);
        is_object(panel)
            && (is_null(get(panel, "title")) || is_message(get(panel, "title"), 0))
            && is_message(get(panel, "xTitle"), 0)
            && is_message(get(panel, "yTitle"), 0)
            && matches!(text(get(panel, "scale")), Some("smallest" | "largest" | "normal" | "logistic" | "percent" | "linear"))
            && is_bool(get(panel, "log"))
            && array(get(panel, "series")).is_some_and(|series| !series.is_empty() && series.iter().all(is_series))
    };
    is_object(plot)
        && is_message(get(plot, "title"), 0)
        && is_message(get(plot, "key"), 0)
        && array(get(plot, "panels")).is_some_and(|panels| (1..=24).contains(&panels.len()) && panels.iter().all(is_panel))
}

/// A stress plot (P11): 1 to 200 series of points, each a line or points with its y a number or
/// missing and its limits, if any, as long as itself, on axes named by their scale, with named
/// guides.
fn is_stress_plot(plot: Option<&Js>) -> bool {
    let is_series = |line: &Js| {
        let line = Some(line);
        let width = array(get(line, "xs")).map_or(0, <[Js]>::len);
        let limits = |key| {
            get(line, key).is_none()
                || array(get(line, key)).is_some_and(|items| items.is_empty() || items.len() == width) && every(get(line, key), is_stat)
        };
        is_object(line)
            && (is_text(get(line, "name")) || is_message(get(line, "name"), 0))
            && matches!(text(get(line, "mark")), Some("line" | "dashed" | "points" | "open"))
            && number(get(line, "color")).is_some_and(|k| (0.0..1e6).contains(&k) && k.fract() == 0.0)
            && width > 0
            && every(get(line, "xs"), is_number)
            && array(get(line, "ys")).is_some_and(|ys| ys.len() == width)
            && every(get(line, "ys"), is_stat)
            && limits("lower")
            && limits("upper")
    };
    is_object(plot)
        && ["title", "xTitle", "yTitle", "key"].iter().all(|key| is_message(get(plot, key), 0))
        && matches!(text(get(plot, "x")), Some("linear" | "log" | "inverse"))
        && matches!(text(get(plot, "y")), Some("linear" | "log" | "share" | "normal" | "logistic" | "smallest" | "largest"))
        && array(get(plot, "series")).is_some_and(|series| (1..=200).contains(&series.len()) && series.iter().all(is_series))
        && (get(plot, "guides").is_none()
            || every(get(plot, "guides"), |guide| is_object(guide) && is_number(get(guide, "at")) && is_message(get(guide, "name"), 0)))
}

/// Whether a value read from a project file is a complete result of a P2 test.
pub fn is_test_result(value: Option<&Js>) -> bool {
    if !is_object(value) || text(get(value, "kind")) != Some("test") {
        return false;
    }
    let v = |key| get(value, key);
    text(v("command")).is_some_and(|command| super::ANALYSIS_IDS.contains(&command))
        && is_number(v("decimals"))
        && number(v("decimals")).is_some_and(|decimals| (0.0..=20.0).contains(&decimals) && decimals.fract() == 0.0)
        && array(v("tables")).is_some_and(|tables| !tables.is_empty())
        && every(v("tables"), is_table)
        && every(v("readings"), |reading| is_message(reading, 0))
        && (v("plain").is_none() || every(v("plain"), |paragraph| is_message(paragraph, 0)))
        && (v("details").is_none() || every(v("details"), |paragraph| is_message(paragraph, 0)))
        && (v("charts").is_none() || every(v("charts"), is_chart))
        && (v("plots").is_none() || every(v("plots"), is_plot))
        && (v("curves").is_none() || every(v("curves"), is_curve))
        && (v("histograms").is_none() || every(v("histograms"), is_histogram))
        && (v("bars").is_none() || every(v("bars"), is_bars))
        && (v("effects").is_none() || every(v("effects"), is_effects))
        && (v("surfaces").is_none() || every(v("surfaces"), is_surface))
        && (v("heatmaps").is_none() || every(v("heatmaps"), is_heatmap))
        && (v("maps").is_none() || every(v("maps"), is_category_map))
        && (v("panels").is_none() || every(v("panels"), is_panels))
        && (v("zones").is_none() || every(v("zones"), is_zones))
        && (v("variation").is_none() || every(v("variation"), is_variation))
        && (v("dendrograms").is_none() || every(v("dendrograms"), is_dendrogram))
        && (v("fits").is_none() || every(v("fits"), is_fits))
        // P10: the parallel coordinates, binned scatter and wafer plots.
        && (v("parallels").is_none() || every(v("parallels"), is_parallel))
        && (v("binned").is_none() || every(v("binned"), is_binned))
        && (v("wafers").is_none() || every(v("wafers"), is_wafers))
        // P11: maps of points.
        && (v("pointMaps").is_none() || every(v("pointMaps"), is_point_map))
        // P12: decision trees.
        && (v("outlines").is_none() || every(v("outlines"), is_outline))
        && (v("correlograms").is_none() || every(v("correlograms"), is_correlogram))
        // P11: the graphs of life data.
        && (v("lives").is_none() || every(v("lives"), is_life))
        // P11: the stress plots of accelerated life tests, regressions of lives and probit analysis.
        && (v("stressPlots").is_none() || every(v("stressPlots"), is_stress_plot))
        && every(v("glossary"), |pair| array(pair).is_some_and(|pair| pair.len() == 2 && pair.iter().all(|part| is_message(Some(part), 0))))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::json::from_serde;
    use serde_json::json;

    fn with_plain(plain: serde_json::Value) -> Js {
        from_serde(&json!({
            "kind": "test",
            "command": "stat.anova.one-way",
            "decimals": 0,
            "tables": [{ "caption": { "key": "c" }, "head": [{ "key": "h" }], "titles": [null], "formats": ["count"], "rows": [[1]] }],
            "readings": [],
            "glossary": [],
            "plain": [plain],
        }))
    }

    /// In plain words joins sentences two at a time, so a paragraph of many sentences nests deep (a
    /// one-way ANOVA of three levels that all differ was refused in the app at 4 levels).
    #[test]
    fn takes_a_paragraph_of_many_sentences() {
        let mut paragraph = json!({ "key": "s" });
        for _ in 0..40 {
            paragraph = json!({ "key": "plainJoin", "values": { "first": paragraph, "second": { "key": "s" } } });
        }
        assert!(is_test_result(Some(&with_plain(paragraph.clone()))));
        for _ in 0..30 {
            paragraph = json!({ "key": "plainJoin", "values": { "first": paragraph, "second": { "key": "s" } } });
        }
        assert!(!is_test_result(Some(&with_plain(paragraph))), "nesting past 64 levels is refused");
    }
}
