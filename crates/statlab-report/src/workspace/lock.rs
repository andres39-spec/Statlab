//! The drawings of the workspace's tools for locking an improvement in (P5): process
//! certification's readiness by area. Its numbers come from statlab-data's own [`readiness`], the
//! function behind the tool's computed fields. The key-settings lock plan is a form and its table.

use crate::charts::axes::Decimal;
use crate::charts::bar_chart::{BarChartInput, bar_chart_drawing};
use crate::charts::shapes::Drawing;
use statlab_data::js;
use statlab_data::json::Js;
use statlab_data::workspace::tools::lock::{AREAS, may_start, readiness};
use statlab_data::workspace::{Words, txt};

/// A lock tool's drawing, or `None` for a tool with none or nothing yet to draw.
pub fn draw(kind: &str, data: &Js, lang: &str) -> Option<Drawing> {
    match kind {
        "process-certification" => certification(data, lang),
        _ => None,
    }
}

fn say(lang: &str, en: &'static str, es: &'static str) -> &'static str {
    Words::new(en, es).get(lang)
}

/// A percentage for a label: at most one decimal, no trailing zeros.
fn percent(value: f64) -> String {
    format!("{}%", js::number_to_string(js::round(value * 10.0) / 10.0 + 0.0))
}

/// A bar for each area's readiness, an area with no applicable item left empty; the title says
/// the overall readiness and whether production may start.
fn certification(data: &Js, lang: &str) -> Option<Drawing> {
    let overall = readiness(data, None)?;
    let areas: Vec<(&str, Option<f64>)> = AREAS.iter().map(|(id, name)| (name.get(lang), readiness(data, Some(id)))).collect();
    let start = if may_start(data, data) == Some(1.0) {
        say(lang, "production may start", "se puede empezar a producir")
    } else {
        say(lang, "production may not start yet", "todavía no se puede empezar a producir")
    };
    let process = txt(data, "process").trim();
    let heading = say(lang, "Readiness by area", "Preparación por área");
    let title = if process.is_empty() { heading.to_owned() } else { format!("{heading}: {process}") };
    let subtitle = format!("{} {}; {start}", say(lang, "Overall", "En total"), percent(overall));
    let shown = |value: Option<f64>| value.map_or_else(|| say(lang, "not applicable", "no aplica").to_owned(), percent);
    let label = format!(
        "{title}. {subtitle}. {}",
        areas.iter().map(|(name, value)| format!("{name} {}", shown(*value))).collect::<Vec<_>>().join(", ")
    );
    Some(bar_chart_drawing(&BarChartInput {
        title,
        subtitle: Some(subtitle),
        label,
        x_title: None,
        y_title: say(lang, "Ready (%)", "Listo (%)").to_owned(),
        categories: areas.iter().map(|(name, _)| (*name).to_owned()).collect(),
        series: None,
        legend_title: None,
        stacked: false,
        values: areas.iter().map(|(_, value)| vec![*value]).collect(),
        tips: areas.iter().map(|(name, value)| vec![format!("{name}: {}", shown(*value))]).collect(),
        texts: Some(areas.iter().map(|(_, value)| vec![value.map(percent)]).collect()),
        integer: false,
        decimal: Decimal::Point,
    }))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::charts::shapes::{PRINT_PALETTE, drawing_to_svg as to_svg};
    use statlab_data::json::parse;

    fn drawing_to_svg(drawing: &Drawing) -> String {
        to_svg(drawing, &PRINT_PALETTE)
    }

    #[test]
    fn certification_draws_each_area_and_says_whether_production_may_start() {
        let data = parse(
            r#"{"process":"Press 4","items":[
            {"area":"equipment","item":"Gauges","status":"ready"},
            {"area":"people","item":"Night shift trained","status":"not-ready"},
            {"area":"people","item":"Day shift trained","status":"ready"}]}"#,
        )
        .unwrap();
        let svg = drawing_to_svg(&draw("process-certification", &data, "en").unwrap());
        assert!(svg.contains("Readiness by area: Press 4"), "{svg}");
        assert!(svg.contains("Overall 66.7%; production may not start yet"), "{svg}");
        assert!(svg.contains("People 50%"), "{svg}");
        assert!(svg.contains("Materials not applicable"), "{svg}");
        let es = drawing_to_svg(&draw("process-certification", &data, "es").unwrap());
        assert!(es.contains("Personal 50%"), "{es}");
        assert!(draw("process-certification", &parse(r#"{"items":[{"area":"people"}]}"#).unwrap(), "en").is_none());
        assert!(draw("process-certification", &parse(r#"{"items":[{"area":"people","status":"na"}]}"#).unwrap(), "en").is_none());
        assert!(draw("key-settings-lock", &data, "en").is_none());
    }
}
