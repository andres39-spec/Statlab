//! The drawings of the workspace's decisions tools: the Pugh matrix's totals and the house of
//! quality's requirement importance as bar charts, the impact and effort grid with its ideas placed,
//! the SWOT's four lists in a 2×2 grid, and the Kano categories of a survey as grouped bars.

use super::count_of;
use crate::charts::axes::{Decimal, clip, format_tick, text_width};
use crate::charts::bar_chart::{BarChartInput, BarSeries, bar_chart_drawing};
use crate::charts::shapes::{Anchor, CATEGORY_FILLS, ColorRole, Drawing, Shape};
use statlab_data::js;
use statlab_data::json::Js;
use statlab_data::workspace::tools::decisions::{
    CONCEPT_NAMES, IMPACT_EFFORT_CUT, REQUIREMENT_NAMES, absolute_importance, kano_counts, pugh_concept_totals, pugh_score, quadrant,
    requirement_used,
};
use statlab_data::workspace::{num, rows, txt};

/// The words of a language: Spanish for "es", English otherwise.
fn say(lang: &str, en: &'static str, es: &'static str) -> &'static str {
    if lang == "es" { es } else { en }
}

/// A number as people write it: whole numbers plainly, others to two decimals at most.
fn plain(x: f64) -> String {
    let rounded = js::round(x * 100.0) / 100.0 + 0.0;
    if rounded.is_finite() { js::number_to_string(rounded) } else { super::NO_VALUE.to_owned() }
}

/// A decisions tool's drawing, or `None` for a tool with none or with too little filled in.
pub fn draw(kind: &str, data: &Js, lang: &str) -> Option<Drawing> {
    match kind {
        "pugh" => pugh(data, lang),
        "impact-effort" => impact_effort(data, lang),
        "house-of-quality" => house_of_quality(data, lang),
        "swot" => swot(data, lang),
        "kano" => kano(data, lang),
        _ => None,
    }
}

/// Each concept's pluses, minuses (below zero) and weighted sum against the datum.
fn pugh(data: &Js, lang: &str) -> Option<Drawing> {
    let scored = rows(data, "criteria").iter().any(|row| (0..6).any(|k| pugh_score(row, k).is_some()));
    if !scored {
        return None;
    }
    let concepts: Vec<(String, [f64; 4])> = (0..6)
        .filter_map(|k| {
            let totals = pugh_concept_totals(data, k)?;
            let name = txt(data, CONCEPT_NAMES[k]).trim();
            let name = if name.is_empty() { format!("{} {}", say(lang, "Concept", "Concepto"), k + 1) } else { name.to_owned() };
            Some((name, totals))
        })
        .collect();
    let datum = txt(data, "datum").trim();
    let title = if datum.is_empty() {
        say(lang, "Pugh matrix: each concept against the datum", "Matriz de Pugh: cada concepto contra la referencia").to_owned()
    } else {
        format!("{}{datum}", say(lang, "Pugh matrix: each concept against ", "Matriz de Pugh: cada concepto contra "))
    };
    let names = [say(lang, "Better (+)", "Mejor (+)"), say(lang, "Worse (−)", "Peor (−)"), say(lang, "Weighted sum", "Suma ponderada")];
    let series = names.iter().zip(CATEGORY_FILLS).map(|(name, color)| BarSeries { name: (*name).to_owned(), color }).collect();
    let values = concepts.iter().map(|(_, t)| vec![Some(t[0]), Some(-t[1]), Some(t[3])]).collect();
    let texts = concepts.iter().map(|(_, t)| vec![Some(plain(t[0])), Some(plain(t[1])), Some(plain(t[3]))]).collect();
    let tips = concepts
        .iter()
        .map(|(name, t)| {
            let tip = match lang {
                "es" => {
                    format!("{name}: {} mejor, {} peor, suma {}, suma ponderada {}", plain(t[0]), plain(t[1]), plain(t[2]), plain(t[3]))
                }
                _ => format!("{name}: {} better, {} worse, sum {}, weighted sum {}", plain(t[0]), plain(t[1]), plain(t[2]), plain(t[3])),
            };
            vec![tip; 3]
        })
        .collect();
    let label = match lang {
        "es" => format!("Totales de la matriz de Pugh de {}", count_of(lang, concepts.len(), ("", ""), ("concepto", "conceptos"))),
        _ => format!("Pugh matrix totals of {}", count_of(lang, concepts.len(), ("concept", "concepts"), ("", ""))),
    };
    Some(bar_chart_drawing(&BarChartInput {
        title,
        subtitle: None,
        label,
        x_title: None,
        y_title: say(lang, "Criteria, or weighted score", "Criterios, o puntaje ponderado").to_owned(),
        categories: concepts.into_iter().map(|(name, _)| name).collect(),
        series: Some(series),
        legend_title: None,
        stacked: false,
        values,
        tips,
        texts: Some(texts),
        integer: false,
        decimal: Decimal::Point,
    }))
}

const PLOT_WIDTH: f64 = 640.0;
const FONT: f64 = 12.0;

/// The ideas on a grid of effort (across) against impact (up), each scale 1 to 10, cut at 5.5 into
/// the four quadrants.
fn impact_effort(data: &Js, lang: &str) -> Option<Drawing> {
    let ideas: Vec<(usize, String, f64, f64)> = rows(data, "ideas")
        .iter()
        .enumerate()
        .filter_map(|(i, row)| {
            quadrant(row, data)?;
            let name = txt(row, "idea").trim();
            let name = if name.is_empty() { format!("{} {}", say(lang, "Idea", "Idea"), i + 1) } else { name.to_owned() };
            Some((i, name, num(row, "impact")?, num(row, "effort")?))
        })
        .collect();
    if ideas.is_empty() {
        return None;
    }
    let small = FONT * 0.92;
    let (left, right, top, bottom) = (58.0, PLOT_WIDTH - 20.0, 44.0, 444.0);
    let x = |effort: f64| left + (effort - 0.5) / 10.0 * (right - left);
    let y = |impact: f64| bottom - (impact - 0.5) / 10.0 * (bottom - top);
    let mut shapes = vec![
        Shape::text(PLOT_WIDTH / 2.0, FONT * 1.6, say(lang, "Impact vs. effort", "Impacto contra esfuerzo"), ColorRole::Text)
            .part("title")
            .anchor(Anchor::Middle)
            .bold(true),
        Shape::rect(left, top, right - left, bottom - top, None, ColorRole::Axis, 1.0).part("frame"),
        Shape::line(x(IMPACT_EFFORT_CUT), top, x(IMPACT_EFFORT_CUT), bottom, ColorRole::Muted, 1.0).part("cut").dash(true),
        Shape::line(left, y(IMPACT_EFFORT_CUT), right, y(IMPACT_EFFORT_CUT), ColorRole::Muted, 1.0).part("cut").dash(true),
    ];
    // The quadrants' names in their outer corners.
    let corners = [
        (say(lang, "Quick wins", "Victorias rápidas"), left + 8.0, top + 18.0, Anchor::Start),
        (say(lang, "Major projects", "Proyectos mayores"), right - 8.0, top + 18.0, Anchor::End),
        (say(lang, "Fill-ins", "Rellenos"), left + 8.0, bottom - 10.0, Anchor::Start),
        (say(lang, "Thankless tasks", "Tareas ingratas"), right - 8.0, bottom - 10.0, Anchor::End),
    ];
    for (name, cx, cy, anchor) in corners {
        shapes.push(Shape::text(cx, cy, name, ColorRole::Muted).part("quadrant").anchor(anchor).bold(true));
    }
    // The scales.
    for tick in 1..=10 {
        let t = f64::from(tick);
        shapes.push(
            Shape::text(x(t), bottom + small + 4.0, tick.to_string(), ColorRole::Muted).part("x-tick").anchor(Anchor::Middle).size(small),
        );
        shapes.push(
            Shape::text(left - 6.0, y(t) + small * 0.35, tick.to_string(), ColorRole::Muted).part("y-tick").anchor(Anchor::End).size(small),
        );
    }
    shapes.push(
        Shape::text((left + right) / 2.0, bottom + small + 24.0, say(lang, "Effort", "Esfuerzo"), ColorRole::Text)
            .part("x-title")
            .anchor(Anchor::Middle),
    );
    shapes.push(
        Shape::text(16.0, (top + bottom) / 2.0, say(lang, "Impact", "Impacto"), ColorRole::Text)
            .part("y-title")
            .anchor(Anchor::Middle)
            .rotate(-90.0),
    );
    // Each idea a point with its name beside it; ideas at the same spot stack their names.
    let mut placed: Vec<(f64, f64)> = Vec::new();
    for (i, name, impact, effort) in &ideas {
        let (px, py) = (x(*effort), y(*impact));
        let same = placed.iter().filter(|(ex, ey)| (ex - px).abs() < 1.0 && (ey - py).abs() < 1.0).count();
        placed.push((px, py));
        let tip = match lang {
            "es" => format!("{name}: impacto {}, esfuerzo {}", plain(*impact), plain(*effort)),
            _ => format!("{name}: impact {}, effort {}", plain(*impact), plain(*effort)),
        };
        shapes.push(Shape::circle(px, py, 5.0, Some(CATEGORY_FILLS[i % 7]), ColorRole::Paper, 1.0).part("idea").tip(tip));
        let leftward = px > right - 130.0;
        let tx = if leftward { px - 8.0 } else { px + 8.0 };
        let text = clip(name, 120.0, small);
        shapes.push(
            Shape::text(tx, py + small * 0.35 + same as f64 * (small + 2.0), text, ColorRole::Text)
                .part("idea-name")
                .anchor(if leftward { Anchor::End } else { Anchor::Start })
                .size(small),
        );
    }
    let label = match lang {
        "es" => format!("{} por impacto y esfuerzo", count_of(lang, ideas.len(), ("", ""), ("idea", "ideas"))),
        _ => format!("{} by impact and effort", count_of(lang, ideas.len(), ("idea", "ideas"), ("", ""))),
    };
    Some(Drawing { width: PLOT_WIDTH, height: bottom + small + 36.0, label, font_size: FONT, shapes })
}

/// Each requirement's relative importance, in percent.
fn house_of_quality(data: &Js, lang: &str) -> Option<Drawing> {
    let total: f64 = (0..8).map(|k| absolute_importance(data, k)).sum();
    if total <= 0.0 {
        return None;
    }
    let used: Vec<(String, f64, f64)> = (0..8)
        .filter(|k| requirement_used(data, *k))
        .map(|k| {
            let name = txt(data, REQUIREMENT_NAMES[k]).trim();
            let name = if name.is_empty() { format!("{} {}", say(lang, "Requirement", "Requisito"), k + 1) } else { name.to_owned() };
            let absolute = absolute_importance(data, k);
            (name, absolute, 100.0 * absolute / total)
        })
        .collect();
    let tips = used
        .iter()
        .map(|(name, absolute, relative)| {
            let relative = format_tick(*relative, 1, Decimal::Point);
            vec![match lang {
                "es" => format!("{name}: importancia absoluta {}, {relative}% del total", plain(*absolute)),
                _ => format!("{name}: absolute importance {}, {relative}% of the total", plain(*absolute)),
            }]
        })
        .collect();
    let label = match lang {
        "es" => {
            format!("Importancia relativa de {}", count_of(lang, used.len(), ("", ""), ("requisito de diseño", "requisitos de diseño")))
        }
        _ => format!("Relative importance of {}", count_of(lang, used.len(), ("design requirement", "design requirements"), ("", ""))),
    };
    Some(bar_chart_drawing(&BarChartInput {
        title: say(lang, "House of quality: the requirements' importance", "Casa de la calidad: importancia de los requisitos").to_owned(),
        subtitle: None,
        label,
        x_title: None,
        y_title: say(lang, "Relative importance (%)", "Importancia relativa (%)").to_owned(),
        categories: used.iter().map(|(name, _, _)| name.clone()).collect(),
        series: None,
        legend_title: None,
        stacked: false,
        values: used.iter().map(|(_, _, relative)| vec![Some(*relative)]).collect(),
        tips,
        texts: Some(used.iter().map(|(_, _, relative)| vec![Some(format!("{}%", format_tick(*relative, 1, Decimal::Point)))]).collect()),
        integer: false,
        decimal: Decimal::Point,
    }))
}

/// Words wrapped to lines of at most `chars` characters.
fn wrap(text: &str, chars: usize) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    let mut line = String::new();
    for word in text.split(js::is_space).filter(|word| !word.is_empty()) {
        let next = if line.is_empty() { word.to_owned() } else { format!("{line} {word}") };
        if js::length(&next) <= chars || line.is_empty() {
            line = next;
        } else {
            out.push(std::mem::replace(&mut line, word.to_owned()));
        }
    }
    if !line.is_empty() {
        out.push(line);
    }
    out.into_iter()
        .map(|text| if js::length(&text) > chars { format!("{}…", js::slice(&text, 0.0, Some((chars - 1) as f64))) } else { text })
        .collect()
}

/// The lines written in a SWOT box at most; the rest are counted on one more line.
const SWOT_LINES: usize = 14;

/// The strengths, weaknesses, opportunities and threats in a 2×2 grid: inside the organization on
/// top, outside below; helpful on the left, harmful on the right.
fn swot(data: &Js, lang: &str) -> Option<Drawing> {
    let lists = [
        ("strengths", say(lang, "Strengths", "Fortalezas"), "S", ColorRole::Series3),
        ("weaknesses", say(lang, "Weaknesses", "Debilidades"), say(lang, "W", "D"), ColorRole::Series2),
        ("opportunities", say(lang, "Opportunities", "Oportunidades"), "O", ColorRole::Point),
        ("threats", say(lang, "Threats", "Amenazas"), "T", ColorRole::Limit),
    ];
    let lists: Vec<(&str, &str, &str, ColorRole, Vec<String>)> = lists
        .into_iter()
        .map(|(key, name, letter, color)| {
            let items = rows(data, key).iter().map(|row| txt(row, "item").trim().to_owned()).filter(|item| !item.is_empty()).collect();
            (key, name, letter, color, items)
        })
        .collect();
    if lists.iter().all(|list| list.4.is_empty()) {
        return None;
    }
    let small = FONT * 0.92;
    let row_h = small + 4.0;
    let (left, top, gap) = (34.0, 56.0, 10.0);
    let box_w = (PLOT_WIDTH - left - 8.0 - gap) / 2.0;
    let chars = ((box_w - 20.0) / (small * 0.56)).floor() as usize;
    // Each box's lines: every item numbered and wrapped, cut at `SWOT_LINES` with a count of the rest.
    let lines: Vec<Vec<(String, bool)>> = lists
        .iter()
        .map(|(_, _, letter, _, items)| {
            let mut lines = Vec::new();
            for (n, item) in items.iter().enumerate() {
                for (j, line) in wrap(&format!("{letter}{} {item}", n + 1), chars).into_iter().enumerate() {
                    lines.push((line, j == 0));
                }
            }
            if lines.len() > SWOT_LINES {
                let more = items.len() - lines[..SWOT_LINES - 1].iter().filter(|(_, first)| *first).count();
                lines.truncate(SWOT_LINES - 1);
                lines.push((format!("+{more} {}", say(lang, "more", "más")), false));
            }
            lines
        })
        .collect();
    let heading = 24.0;
    let height_of = |a: usize, b: usize| heading + 12.0 + js::max(2.0, lines[a].len().max(lines[b].len()) as f64) * row_h;
    let heights = [height_of(0, 1), height_of(2, 3)];
    let subject = txt(data, "subject").trim();
    let title = if subject.is_empty() {
        say(lang, "SWOT analysis", "Análisis FODA").to_owned()
    } else {
        format!("{}: {subject}", say(lang, "SWOT", "FODA"))
    };
    let mut shapes = vec![
        Shape::text(PLOT_WIDTH / 2.0, FONT * 1.6, clip(&title, PLOT_WIDTH - 16.0, FONT), ColorRole::Text)
            .part("title")
            .anchor(Anchor::Middle)
            .bold(true),
        Shape::text(left + box_w / 2.0, top - 8.0, say(lang, "Helpful", "A favor"), ColorRole::Muted)
            .part("axis")
            .anchor(Anchor::Middle)
            .size(small),
        Shape::text(left + box_w * 1.5 + gap, top - 8.0, say(lang, "Harmful", "En contra"), ColorRole::Muted)
            .part("axis")
            .anchor(Anchor::Middle)
            .size(small),
        Shape::text(18.0, top + heights[0] / 2.0, say(lang, "Inside", "Internas"), ColorRole::Muted)
            .part("axis")
            .anchor(Anchor::Middle)
            .size(small)
            .rotate(-90.0),
        Shape::text(18.0, top + heights[0] + gap + heights[1] / 2.0, say(lang, "Outside", "Externas"), ColorRole::Muted)
            .part("axis")
            .anchor(Anchor::Middle)
            .size(small)
            .rotate(-90.0),
    ];
    for (i, (key, name, _, color, items)) in lists.iter().enumerate() {
        let bx = left + (i % 2) as f64 * (box_w + gap);
        let by = top + if i < 2 { 0.0 } else { heights[0] + gap };
        let bh = heights[i / 2];
        shapes.push(Shape::rect(bx, by, box_w, bh, Some(ColorRole::Paper), ColorRole::Axis, 1.0).part(key));
        shapes.push(Shape::rect(bx, by, box_w, heading, Some(*color), *color, 0.0).part("swot-heading"));
        shapes.push(
            Shape::text(bx + 10.0, by + heading / 2.0 + FONT * 0.35, format!("{name} ({})", items.len()), ColorRole::Paper)
                .part("swot-name")
                .bold(true),
        );
        for (j, (line, first)) in lines[i].iter().enumerate() {
            let indent = if *first || line.starts_with('+') { 10.0 } else { 10.0 + text_width("S1 ", small) };
            shapes.push(
                Shape::text(bx + indent, by + heading + 8.0 + (j as f64 + 0.8) * row_h, line.clone(), ColorRole::Text)
                    .part("swot-item")
                    .size(small),
            );
        }
    }
    let total: usize = lists.iter().map(|list| list.4.len()).sum();
    let label = match lang {
        "es" => format!("Análisis FODA de {total} elementos"),
        _ => format!("SWOT analysis of {total} items"),
    };
    Some(Drawing { width: PLOT_WIDTH, height: top + heights[0] + gap + heights[1] + 8.0, label, font_size: FONT, shapes })
}

/// How many survey answers about each feature fall in each Kano category, as grouped bars.
fn kano(data: &Js, lang: &str) -> Option<Drawing> {
    // The features named in the features table, then any the survey names that the table lacks.
    let mut names: Vec<String> = Vec::new();
    let seen = |names: &Vec<String>, name: &str| names.iter().any(|known| known.to_lowercase() == name.to_lowercase());
    for key in ["features", "responses"] {
        for row in rows(data, key) {
            let name = txt(row, "feature").trim();
            if !name.is_empty() && !seen(&names, name) {
                names.push(name.to_owned());
            }
        }
    }
    let counted: Vec<(String, [f64; 6])> = names.into_iter().filter_map(|name| Some((name.clone(), kano_counts(&name, data)?))).collect();
    if counted.is_empty() {
        return None;
    }
    let categories = [
        say(lang, "Attractive", "Atractiva"),
        say(lang, "One-dimensional", "Unidimensional"),
        say(lang, "Must-be", "Obligatoria"),
        say(lang, "Indifferent", "Indiferente"),
        say(lang, "Reverse", "Inversa"),
        say(lang, "Questionable", "Dudosa"),
    ];
    let series = categories.iter().zip(CATEGORY_FILLS).map(|(name, color)| BarSeries { name: (*name).to_owned(), color }).collect();
    let tips = counted
        .iter()
        .map(|(feature, counts)| {
            counts.iter().zip(categories).map(|(count, category)| format!("{feature}, {category}: {}", plain(*count))).collect()
        })
        .collect();
    let label = match lang {
        "es" => format!(
            "Categorías de Kano de {} según la encuesta",
            count_of(lang, counted.len(), ("", ""), ("característica", "características"))
        ),
        _ => format!("Kano categories of {} from the survey", count_of(lang, counted.len(), ("feature", "features"), ("", ""))),
    };
    Some(bar_chart_drawing(&BarChartInput {
        title: say(lang, "Kano model: survey answers by category", "Modelo de Kano: respuestas de la encuesta por categoría").to_owned(),
        subtitle: None,
        label,
        x_title: None,
        y_title: say(lang, "Answers", "Respuestas").to_owned(),
        categories: counted.iter().map(|(name, _)| name.clone()).collect(),
        series: Some(series),
        legend_title: None,
        stacked: false,
        values: counted.iter().map(|(_, counts)| counts.iter().map(|count| Some(*count)).collect()).collect(),
        tips,
        texts: None,
        integer: true,
        decimal: Decimal::Point,
    }))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::charts::shapes::{PRINT_PALETTE, drawing_to_svg};
    use statlab_data::json::parse;

    fn js(text: &str) -> Js {
        parse(text).unwrap()
    }

    fn svg(kind: &str, data: &str, lang: &str) -> String {
        drawing_to_svg(&draw(kind, &js(data), lang).unwrap_or_else(|| panic!("{kind} draws")), &PRINT_PALETTE)
    }

    #[test]
    fn empty_tools_draw_nothing() {
        for kind in ["pugh", "impact-effort", "house-of-quality", "swot", "kano", "desirability"] {
            assert!(draw(kind, &js("{}"), "en").is_none(), "{kind}");
        }
        assert!(draw("pugh", &js(r#"{"concept1":"Clamp","criteria":[{"criterion":"Cost"}]}"#), "en").is_none(), "named but unscored");
        assert!(draw("impact-effort", &js(r#"{"ideas":[{"idea":"Jig","impact":12,"effort":2}]}"#), "en").is_none(), "off the scale");
        assert!(draw("house-of-quality", &js(r#"{"req1":"Mass","needs":[{"need":"Light","importance":5}]}"#), "en").is_none());
        assert!(draw("swot", &js(r#"{"strengths":[{"item":"  "}]}"#), "en").is_none());
        assert!(draw("kano", &js(r#"{"features":[{"feature":"Quiet","functional":"like","dysfunctional":"dislike"}]}"#), "en").is_none());
    }

    #[test]
    fn the_pugh_totals_are_bars_per_concept() {
        let data = r#"{"datum":"Bolted","concept1":"Clamp","concept2":"Magnet & co","criteria":[
            {"criterion":"Cost","weight":3,"c1":"1","c2":"-1"},{"criterion":"Speed","c1":"-1","c2":"0"},{"criterion":"Life","weight":2,"c3":"1"}]}"#;
        let out = svg("pugh", data, "en");
        // Clamp: one +, one −, weighted 3 − 1 = 2; Magnet: one −, weighted −3; concept 3 unnamed.
        for text in ["Clamp", "Magnet &amp; co", "Concept 3", "Bolted", "Weighted sum", "Better (+)"] {
            assert!(out.contains(text), "{text}: {out}");
        }
        assert!(svg("pugh", data, "es").contains("Suma ponderada"));
    }

    #[test]
    fn the_impact_effort_grid_places_and_names_the_ideas() {
        let drawing = draw(
            "impact-effort",
            &js(r#"{"ideas":[{"idea":"Poka-yoke on the press","impact":9,"effort":2},{"idea":"New oven","impact":8,"effort":9},
                {"idea":"Twin","impact":9,"effort":2},{"idea":"Skip","impact":null,"effort":3}]}"#),
            "en",
        )
        .unwrap();
        assert_eq!(drawing.shapes.iter().filter(|shape| shape.is_part("idea")).count(), 3);
        let out = drawing_to_svg(&drawing, &PRINT_PALETTE);
        for text in
            ["Poka-yoke on the press", "New oven", "Quick wins", "Major projects", "Fill-ins", "Thankless tasks", "Effort", "Impact"]
        {
            assert!(out.contains(text), "{text}");
        }
        assert!(svg("impact-effort", r#"{"ideas":[{"idea":"A","impact":3,"effort":3}]}"#, "es").contains("Victorias rápidas"));
    }

    #[test]
    fn the_house_of_quality_charts_each_requirements_share() {
        // Fan speed 5·9 + 3·1 = 48 of 90, 53.3%; Housing mass 5·3 + 3·9 = 42, 46.7%.
        let out = svg(
            "house-of-quality",
            r#"{"req1":"Fan speed","req2":"Housing mass","needs":[{"need":"Quiet","importance":5,"r1":"9","r2":"3"},{"need":"Cheap","importance":3,"r1":"1","r2":"9"}]}"#,
            "en",
        );
        for text in ["Fan speed", "Housing mass", "53.3%", "46.7%", "Relative importance (%)"] {
            assert!(out.contains(text), "{text}");
        }
    }

    #[test]
    fn the_swot_is_a_grid_of_four_lists() {
        let data = r#"{"subject":"Line 3","strengths":[{"item":"Skilled crew"}],"weaknesses":[{"item":"Old press"}],
            "opportunities":[{"item":"New customer in Monterrey"}],"threats":[{"item":"Cheaper imports"}]}"#;
        let out = svg("swot", data, "en");
        for text in [
            "SWOT: Line 3",
            "Strengths (1)",
            "Weaknesses (1)",
            "Opportunities (1)",
            "Threats (1)",
            "S1 Skilled crew",
            "T1 Cheaper imports",
            "Helpful",
            "Outside",
        ] {
            assert!(out.contains(text), "{text}");
        }
        let es = svg("swot", data, "es");
        assert!(es.contains("Fortalezas (1)") && es.contains("D1 Old press"), "{es}");
        // A long list is cut, with the rest counted.
        let many: Vec<String> = (1..=30).map(|n| format!(r#"{{"item":"Strength {n}"}}"#)).collect();
        let long = svg("swot", &format!(r#"{{"strengths":[{}]}}"#, many.join(",")), "en");
        assert!(long.contains("+17 more") && long.contains("S13 Strength 13") && !long.contains("S14 "), "{long}");
    }

    #[test]
    fn the_kano_survey_is_grouped_bars() {
        let data = r#"{"features":[{"feature":"Quiet"},{"feature":"Cheap"}],"responses":[
            {"feature":"Quiet","functional":"like","dysfunctional":"dislike"},
            {"feature":"quiet","functional":"expect","dysfunctional":"dislike"},
            {"feature":"Fast","functional":"like","dysfunctional":"neutral"}]}"#;
        let drawing = draw("kano", &js(data), "en").unwrap();
        let out = drawing_to_svg(&drawing, &PRINT_PALETTE);
        for text in ["Quiet", "Fast", "Must-be", "One-dimensional", "Attractive"] {
            assert!(out.contains(text), "{text}");
        }
        assert!(!out.contains(">Cheap<"), "a feature with no answers has no bars");
        assert!(drawing_to_svg(&draw("kano", &js(data), "es").unwrap(), &PRINT_PALETTE).contains("Obligatoria"));
        assert_eq!(drawing.label, "Kano categories of 2 features from the survey");
        // One feature: the noun agrees, in both languages.
        let one = r#"{"responses":[{"feature":"Quiet","functional":"like","dysfunctional":"dislike"}]}"#;
        assert_eq!(draw("kano", &js(one), "en").unwrap().label, "Kano categories of 1 feature from the survey");
        assert_eq!(draw("kano", &js(one), "es").unwrap().label, "Categorías de Kano de 1 característica según la encuesta");
        let idea = r#"{"ideas":[{"idea":"Clean","impact":8,"effort":2}]}"#;
        assert_eq!(draw("impact-effort", &js(idea), "en").unwrap().label, "1 idea by impact and effort");
    }
}
