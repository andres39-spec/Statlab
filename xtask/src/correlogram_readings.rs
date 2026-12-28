//! The correlograms' In plain words on series with no pattern at all (P9's gate review): with many
//! lags checked, a few cross their 95% limits by luck alone, and the readings must not tell those
//! crossings as a pattern. White noise, seeded, through the engine and the reader as the app runs
//! them; the share of readings that tell a pattern stays near the 5% or so a test at 95% allows, and
//! every reading keeps the plain words' rules in both languages.

use serde_json::{Value, json};
use statlab_core::random::{Random, create_random};
use statlab_data::json::{from_serde, to_serde};
use statlab_data::regional::DEFAULT_REGIONAL;
use statlab_engine::correlogram::{CorrelogramInput, CrossInput, autocorrelation, cross_correlation, partial_autocorrelation};
use statlab_report::i18n::Lang;
use statlab_report::scripts::correlogram::{read_autocorrelation, read_cross_correlation, read_partial_autocorrelation};
use statlab_report::views::plain::check;
use statlab_report::views::test_result::render;

/// `n` independent normal values, by Box and Muller's method on the seeded generator.
fn noise(random: &mut impl Random, n: usize) -> Vec<Option<f64>> {
    (0..n)
        .map(|_| {
            let (u, v) = (1.0 - random.next(), random.next());
            Some(10.0 + (-2.0 * u.ln()).sqrt() * (2.0 * std::f64::consts::PI * v).cos())
        })
        .collect()
}

/// The keys of the messages a result's In plain words holds, and the plain words checked in both
/// languages.
fn plain_keys(result: &Value) -> String {
    for lang in [Lang::En, Lang::Es] {
        let messages = result["plain"].as_array().cloned().unwrap_or_default();
        let texts = render(&messages, 0.0, DEFAULT_REGIONAL, lang);
        check(&texts, lang).unwrap_or_else(|error| panic!("{error}: {texts:?}"));
        assert!(texts.iter().all(|text| !text.contains('{')), "{texts:?}");
    }
    result["plain"].to_string()
}

fn share(found: usize, of: usize) -> f64 {
    found as f64 / of as f64
}

#[test]
fn reads_white_noise_as_independent() {
    let mut random = create_random(20261225);
    let meta = from_serde(&json!({ "name": "Weight", "decimals": 2 }));
    let pattern_acf = ["plainCgAcfFade", "plainCgAcfNeighbours", "plainCgAcfAlternate", "plainCgAcfLate", "plainCgAcfTogether"];
    let pattern_pacf = ["plainCgPacfCutOne", "plainCgPacfCut\"", "plainCgPacfScattered"];
    let runs = 300;
    for n in [100, 200, 1000] {
        let (mut acf_told, mut acf_stray, mut pacf_told, mut pacf_chance) = (0, 0, 0, 0);
        for _ in 0..runs {
            let input = CorrelogramInput { values: noise(&mut random, n), lags: None, difference: 0.0 };
            let value = from_serde(&autocorrelation(&input).unwrap());
            let keys = plain_keys(&to_serde(&read_autocorrelation(&meta, Some(&value)).unwrap()));
            acf_told += usize::from(pattern_acf.iter().any(|key| keys.contains(key)));
            acf_stray += usize::from(keys.contains("plainCgAcfStray"));
            let value = from_serde(&partial_autocorrelation(&input).unwrap());
            let keys = plain_keys(&to_serde(&read_partial_autocorrelation(&meta, Some(&value)).unwrap()));
            pacf_told += usize::from(pattern_pacf.iter().any(|key| keys.contains(key)));
            pacf_chance += usize::from(keys.contains("plainCgPacfChance"));
        }
        // Lag 1 crossing by luck (about 5%) and, for the autocorrelation, Ljung and Box's test
        // passing by luck (about 5%) still tell a pattern; nothing more should.
        assert!(share(acf_told, runs) < 0.15, "{n} values: the autocorrelation told a pattern {acf_told} times in {runs}");
        assert!(share(pacf_told, runs) < 0.15, "{n} values: the partial autocorrelation told a pattern {pacf_told} times in {runs}");
        // The stray crossings are common at these lengths, and their readings are used.
        assert!(acf_stray > 0 && pacf_chance > 0, "{n} values: {acf_stray} and {pacf_chance}");
    }
}

/// The caution names the series that leads as the one to change on purpose.
#[test]
fn cautions_with_the_series_that_leads() {
    let mut random = create_random(7);
    let driver = noise(&mut random, 103);
    let follower: Vec<Option<f64>> = (0..100).map(|t| Some(driver[t].unwrap() + 0.1 * noise(&mut random, 1)[0].unwrap())).collect();
    let leader: Vec<Option<f64>> = driver[2..102].to_vec();
    let meta = |x: &str, y: &str| from_serde(&json!({ "x": x, "y": y, "decimals": 2 }));
    for (x, y, (xs, ys), lag, change, watch) in [
        ("Ad", "Sales", (leader.clone(), follower.clone()), -2, "Ad", "Sales"),
        ("Sales", "Ad", (follower.clone(), leader.clone()), 2, "Ad", "Sales"),
        ("Ad", "Copy", (leader.clone(), leader.clone()), 0, "", ""),
    ] {
        let value = cross_correlation(&CrossInput { x: xs, y: ys, lags: Some(5.0), difference: 0.0 }).unwrap();
        let peak = value["rows"]
            .as_array()
            .unwrap()
            .iter()
            .max_by(|a, b| a["r"].as_f64().unwrap().abs().total_cmp(&b["r"].as_f64().unwrap().abs()))
            .unwrap();
        assert_eq!(peak["lag"], lag);
        let result = to_serde(&read_cross_correlation(&meta(x, y), Some(&from_serde(&value))).unwrap());
        let messages = result["plain"].as_array().cloned().unwrap();
        let text = render(&messages, 0.0, DEFAULT_REGIONAL, Lang::En).join(" ");
        let caution = if lag == 0 {
            "change one of them on purpose and watch the other".to_owned()
        } else {
            format!("change {change} on purpose and watch {watch}")
        };
        assert!(text.contains(&caution), "{text}");
        let spanish = render(&messages, 0.0, DEFAULT_REGIONAL, Lang::Es).join(" ");
        let cuidado = if lag == 0 {
            "cambia una de las dos a propósito y observa la otra".to_owned()
        } else {
            format!("cambia {change} a propósito y observa {watch}")
        };
        assert!(spanish.contains(&cuidado), "{spanish}");
    }
}

/// Every reference case's result reads in both languages with its counts in the right number
/// ("1 step", "the last reading"), on every branch the cases take.
#[test]
fn reads_every_reference_case_in_good_words() {
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/../src/analyses/references/correlogram.json");
    let file: Value = serde_json::from_str(&std::fs::read_to_string(path).unwrap()).unwrap();
    let mut read = 0;
    for (kind, reader) in [
        ("autocorrelation", read_autocorrelation as fn(&_, Option<&_>) -> _),
        ("partial", read_partial_autocorrelation),
        ("cross", read_cross_correlation),
    ] {
        for case in file[kind].as_array().unwrap() {
            let given = case["input"]["lags"].is_number();
            let meta = from_serde(&json!({ "name": "Weight", "x": "Ad", "y": "Sales", "decimals": 2, "lagsGiven": given }));
            let result = to_serde(&reader(&meta, Some(&from_serde(&case["output"]))).unwrap());
            for lang in [Lang::En, Lang::Es] {
                for key in ["plain", "details", "readings"] {
                    let messages = result[key].as_array().cloned().unwrap_or_default();
                    for text in render(&messages, 0.0, DEFAULT_REGIONAL, lang) {
                        assert!(!text.contains('{'), "{}: {text}", case["name"]);
                        for wrong in [" 1 steps", " 1 readings", " 1 pasos", " 1 lecturas", "last 1 ", "últimas 1 "] {
                            assert!(!text.contains(wrong), "{}: {text}", case["name"]);
                        }
                    }
                }
            }
            read += 1;
        }
    }
    assert!(read > 40);
}
