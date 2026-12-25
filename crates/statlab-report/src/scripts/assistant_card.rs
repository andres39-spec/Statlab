//! The Assistant's report cards (P10): the reader. The engine's checks become a table (the check,
//! its verdict as a mark and a word, what was found, and what it means and calls for), the numbers
//! behind them, and the two explanations, all from the words of `views/plain/assistant.rs`.

use serde_json::{Map, Value, json};
use statlab_data::json::{Js, from_serde, to_serde};

use super::basic_tests::{glossary, table};
use crate::views::plain::assistant::WORDS;
use crate::views::plain::{join, list, m, num, p, p_value};

/// The engine's names for a check's numbers, in the order the second table gives them, each with
/// the format a message and a cell write it in.
const NUMBERS: &[(&str, &str)] = &[
    ("n", "count"),
    ("runs", "count"),
    ("parts", "count"),
    ("operators", "count"),
    ("fewest", "count"),
    ("most", "count"),
    ("subgroups", "count"),
    ("events", "number"),
    ("coefficients", "count"),
    ("each", "sig3"),
    ("spare", "number"),
    ("repeats", "number"),
    ("difference", "number"),
    ("base", "share"),
    ("other", "share"),
    ("power", "share"),
    ("needed", "number"),
    ("detectable", "sig3"),
    ("margin", "share"),
    ("enough", "count"),
    ("outside", "count"),
    ("points", "count"),
    ("value", "data"),
    ("p", "p"),
    ("runsP", "p"),
    ("ratio", "sig3"),
    ("least", "sig3"),
    ("small", "count"),
    ("cells", "count"),
    ("missing", "count"),
    ("rows", "count"),
    ("share", "share"),
    ("repeated", "count"),
    ("increment", "sig6"),
    ("steps", "sig3"),
    ("limit", "share"),
    ("off", "share"),
    ("mean", "stat"),
    ("middle", "sig6"),
    ("average", "sig3"),
    ("r", "fixed2"),
    ("spread", "sig3"),
    ("distance", "sig3"),
    ("vif", "sig3"),
    ("low", "count"),
    ("high", "count"),
    ("shared", "count"),
    ("leftOut", "count"),
];

/// A share as a percentage to 3 digits, and never 100% for a chance a little below it.
fn percent(x: f64) -> Value {
    let rounded = statlab_data::js::number(&statlab_data::js::to_precision(x, 3));
    num("percent", if x < 1.0 && rounded >= 1.0 { 0.999 } else { rounded })
}

/// A number of a check, written for a message.
fn written(key: &str, format: &str, x: f64) -> Value {
    match format {
        "share" => percent(x),
        "p" => p_value(x),
        // Sizes and counts of events are whole wherever the engine gives them; a long one keeps its digits.
        "number" if key != "difference" => num("sig6", x),
        _ => num(format, x),
    }
}

/// The key of a check's words, `plainCard` + its id + its case, if there are any.
fn key_of(id: &str, case: &str, end: &str) -> Option<&'static str> {
    let capital = |text: &str| {
        let mut chars = text.chars();
        chars.next().map(|first| first.to_uppercase().collect::<String>() + chars.as_str()).unwrap_or_default()
    };
    let wanted =
        if case == "tooFew" { format!("plainCardTooFew{end}") } else { format!("plainCard{}{}{end}", capital(id), capital(case)) };
    WORDS.iter().map(|(key, _)| *key).find(|key| *key == wanted)
}

/// The name of a check.
fn name_of(id: &str) -> Option<Value> {
    let mut chars = id.chars();
    let wanted = format!("cardName{}{}", chars.next()?.to_uppercase(), chars.as_str());
    WORDS.iter().map(|(key, _)| *key).find(|key| *key == wanted).map(p)
}

/// What a check found and what it calls for.
fn told(meta: &Value, check: &Value) -> Option<(Value, Value)> {
    let (id, case) = (check["id"].as_str()?, check["case"].as_str()?);
    let mut values: Map<String, Value> = Map::new();
    for (key, format) in NUMBERS {
        if let Some(x) = check.get(*key).and_then(Value::as_f64) {
            values.insert((*key).to_owned(), written(key, format, x));
        }
    }
    let shares = matches!(meta["test"].as_str(), Some("one-proportion" | "two-proportions"));
    if let (true, Some(x)) = (shares, check["difference"].as_f64()) {
        values.insert("difference".to_owned(), percent(x));
    }
    if case == "weak" || case == "blind" {
        let needed = check["needed"].as_f64();
        let needed = needed.map_or_else(|| p("plainCardNeededMany"), |n| m("plainCardNeeded", &[("n", num("sig6", n))]));
        values.insert("needed".to_owned(), needed);
    }
    let text = |value: &Value| m("testText", &[("text", json!(value.as_str().unwrap_or("")))]);
    if let Some(sample) = check["sample"].as_u64() {
        let names = &meta["names"];
        let paired = meta["test"] == "paired-t";
        values.insert("sample".to_owned(), if paired { p("plainCardDifferences") } else { text(&names[sample as usize]) });
    }
    if let Some(row) = check["row"].as_u64() {
        let sample = check["sample"].as_u64().unwrap_or(0) as usize;
        let known = meta["rows"][sample][row as usize].as_u64();
        let place = known.map_or_else(
            || m("plainCardPlace", &[("row", num("count", row as f64 + 1.0))]),
            |row| m("plainCardRow", &[("row", num("count", row as f64))]),
        );
        values.insert("where".to_owned(), place);
    }
    let predictor = check["predictor"].as_u64().or_else(|| check["factor"].as_u64());
    if let Some(k) = predictor {
        values.insert("predictor".to_owned(), text(&meta["predictors"][k as usize]));
    }
    let message = |end: &str| {
        let key = key_of(id, case, end)?;
        let (_, words) = WORDS.iter().find(|(known, _)| *known == key)?;
        // Only what the words use; a number the engine could not give shows as a star.
        let used = words.en.split('{').skip(1).filter_map(|part| part.split_once('}').map(|(name, _)| name));
        let used: Vec<(&str, Value)> =
            used.map(|name| (name, values.get(name).cloned().unwrap_or_else(|| num("number", f64::NAN)))).collect();
        Some(m(key, &used))
    };
    Some((message("")?, message("Do")?))
}

/// Which of The details a command's card reads by.
fn details_of(command: &str) -> &'static str {
    match command {
        "stat.basic.one-t" | "stat.basic.two-t" | "stat.basic.paired-t" | "stat.anova.one-way" => "detailsCardTests",
        "stat.basic.one-variance" | "stat.basic.two-variances" | "stat.anova.equal-variances" => "detailsCardSpreads",
        "stat.basic.one-proportion" | "stat.basic.two-proportions" => "detailsCardShares",
        "stat.basic.one-poisson" | "stat.basic.two-poisson" => "detailsCardRates",
        "stat.tables.cross-tabulation" => "detailsCardTable",
        "stat.quality.gage.type-1" => "detailsCardTypeOne",
        "stat.quality.gage.linearity-bias" => "detailsCardLinearity",
        "stat.quality.attribute-agreement" => "detailsCardAgreement",
        "stat.regression.binary-logistic" | "stat.regression.poisson" => "detailsCardGlm",
        other if other.starts_with("stat.regression.") => "detailsCardRegression",
        other if other.starts_with("stat.doe.") => "detailsCardDoe",
        other if other.starts_with("stat.control-charts.") => "detailsCardCharts",
        other if other.starts_with("stat.quality.gage.") => "detailsCardMsa",
        other if other.starts_with("graph.") => "detailsCardGraphs",
        _ => "detailsCardCapability",
    }
}

/// A report card's result, from the engine's output and the builder's meta.
pub fn read_card(area: &str, meta: &Js, value: Option<&Js>) -> Option<Js> {
    let meta = to_serde(meta);
    let value = to_serde(value?);
    let command = value["command"].as_str()?;
    let label = p(&format!("menu:{command}"));
    let checks = value["checks"].as_array()?;
    let mut rows = Vec::new();
    let mut behind = Vec::new();
    let mut by_verdict: [Vec<(Value, Value, Value)>; 4] = Default::default();
    for check in checks {
        let name = name_of(check["id"].as_str()?)?;
        let (found, act) = told(&meta, check)?;
        let (place, verdict) = match check["verdict"].as_str()? {
            "good" => (0, "cardGood"),
            "caution" => (1, "cardCaution"),
            "stop" => (2, "cardStop"),
            "none" => (3, "cardNone"),
            _ => return None,
        };
        rows.push(vec![name.clone(), p(verdict), found.clone(), act.clone()]);
        for (key, _) in NUMBERS {
            if let Some(x) = check.get(*key).and_then(Value::as_f64) {
                behind.push(vec![name.clone(), p(&format!("cardNum_{key}")), json!(x)]);
            }
        }
        by_verdict[place].push((name, found, act));
    }
    let [good, caution, stop, none] = by_verdict;
    let named = |items: &[(Value, Value, Value)]| list(items.iter().map(|(name, _, _)| name.clone()).collect());
    let count = |items: &[(Value, Value, Value)]| num("count", items.len() as f64);

    let verdict = if !stop.is_empty() {
        "plainCardStops"
    } else if !caution.is_empty() {
        "plainCardCautions"
    } else {
        "plainCardAllGood"
    };
    let counts = [("good", count(&good)), ("caution", count(&caution)), ("stop", count(&stop)), ("none", count(&none))];
    let mut plain = vec![join(vec![p("plainCardIntro"), p(verdict), m("plainCardCounts", &counts)])];
    for (lead, items) in [("plainCardStopLead", &stop), ("plainCardCautionLead", &caution)] {
        for (name, found, act) in items {
            plain.push(join(vec![m(lead, &[("name", name.clone())]), found.clone(), act.clone()]));
        }
    }
    let mut rest = Vec::new();
    if !good.is_empty() {
        rest.push(m("plainCardGoodLead", &[("names", named(&good))]));
    }
    if !none.is_empty() {
        rest.push(m("plainCardNoneLead", &[("names", named(&none))]));
    }
    if !rest.is_empty() {
        plain.push(join(rest));
    }
    plain.push(if stop.is_empty() && caution.is_empty() {
        p("plainCardNextGood")
    } else {
        join(vec![p("plainCardNext"), p("plainCardLuck")])
    });

    let all = num("count", checks.len() as f64);
    let reading = if !stop.is_empty() {
        m("cardReadingStop", &[("stop", count(&stop)), ("checks", all), ("names", named(&stop))])
    } else if !caution.is_empty() {
        m("cardReadingCaution", &[("caution", count(&caution)), ("checks", all), ("names", named(&caution))])
    } else {
        m("cardReadingGood", &[("good", count(&good)), ("none", count(&none))])
    };
    let mut tables = vec![table(
        m("cardTable", &[("command", label.clone())]),
        &[(p("cardCheck"), "text"), (p("cardVerdict"), "text"), (p("cardFound"), "text"), (p("cardDo"), "text")],
        rows,
    )];
    if !behind.is_empty() {
        tables.push(table(
            p("cardNumbers"),
            &[(p("cardCheck"), "text"), (p("cardNumber"), "text"), (p("cardValue"), "sig6")],
            behind,
        ));
    }
    let result = json!({
        "kind": "test",
        "command": area,
        "plain": plain,
        "details": [m("detailsCardWhat", &[("command", label)]), p(details_of(command)), p("detailsCardRate")],
        "decimals": meta["decimals"].as_u64().unwrap_or(2),
        "tables": tables,
        "readings": [reading],
        "glossary": glossary(&[
            ("cardTermVerdict", "glossaryCardVerdict"),
            ("cardTermPower", "glossaryCardPower"),
            ("cardTermBonferroni", "glossaryCardBonferroni"),
        ]),
    });
    let result = from_serde(&result);
    statlab_data::results::test::is_test_result(Some(&result)).then_some(result)
}
