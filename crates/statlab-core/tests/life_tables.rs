//! Survival without a family and the gamma (`life/nonparametric.rs` and `life/gamma.rs`) held to
//! `scripts/references/lifeTables.py` (exact fractions and mpmath) and `lifeData.py`.

use serde_json::Value;
use statlab_core::life::nonparametric::{Positions, compare, kaplan_meier, life_table, mean, percentile, positions, turnbull};
use statlab_core::life::{Base, Data, LifeError, Observation, Point, ThresholdKind, fit_gamma};
use statlab_core::random::{Random, create_random};

fn read(name: &str) -> Value {
    let path = format!("{}/../../src/analyses/references/{name}.json", env!("CARGO_MANIFEST_DIR"));
    serde_json::from_str(&std::fs::read_to_string(path).unwrap()).unwrap()
}

fn num(v: &Value) -> f64 {
    v.as_f64().unwrap_or(f64::NAN)
}

fn data(rows: &Value) -> Data {
    let mut data = Data::default();
    for row in rows.as_array().unwrap() {
        let (a, b) = (num(&row[1]), num(&row[2]));
        data.observations.push(match row[0].as_str().unwrap() {
            "exact" => Observation::Exact(a),
            "right" => Observation::Right(a),
            "left" => Observation::Left(a),
            _ => Observation::Interval(a, b),
        });
        data.weights.push(num(&row[3]));
    }
    data
}

#[track_caller]
fn near(got: f64, want: f64, tolerance: f64, what: &str) {
    if want.is_nan() {
        assert!(!got.is_finite(), "{what}: {got} for none");
        return;
    }
    assert!((got - want).abs() <= tolerance * want.abs().max(1e-300) || got == want, "{what}: {got:e} for {want:e}");
}

#[test]
fn kaplan_and_meiers_estimate_its_mean_and_the_plotting_positions() {
    for case in read("life-tables")["kaplanMeier"].as_array().unwrap() {
        let name = case["name"].as_str().unwrap();
        let data = data(&case["data"]);
        let steps = kaplan_meier(&data).unwrap();
        let want = case["steps"].as_array().unwrap();
        assert_eq!(steps.len(), want.len(), "{name}");
        for (s, w) in steps.iter().zip(want) {
            for (got, i) in [(s.time, 0), (s.at_risk, 1), (s.failed, 2), (s.survival, 3), (s.se, 4)] {
                near(got, num(&w[i]), 1e-14, &format!("{name}, column {i} at {}", s.time));
            }
        }
        let m = mean(&data, &steps).unwrap();
        near(m.mean, num(&case["mean"][0]), 1e-14, name);
        near(m.se, num(&case["mean"][1]), 1e-13, name);
        assert_eq!(m.limited, case["mean"][2].as_f64(), "{name}");
        if let Some(want) = case["positions"].as_object() {
            for (key, method) in [
                ("median", Positions::MedianRank),
                ("herd", Positions::HerdJohnson),
                ("modified", Positions::ModifiedKaplanMeier),
                ("kaplan", Positions::KaplanMeier),
            ] {
                let got = positions(&data, method).unwrap();
                let want = want[key].as_array().unwrap();
                assert_eq!(got.len(), want.len(), "{name} {key}");
                for (g, w) in got.iter().zip(want) {
                    assert_eq!(g.time, num(&w[0]));
                    near(g.p, num(&w[1]), 1e-13, &format!("{name} {key} at {}", g.time));
                    near(g.q, 1.0 - num(&w[1]), 1e-13, &format!("{name} {key} at {}", g.time));
                }
            }
        }
    }
    // Every textbook's median remission under 6-MP, and what survival never reaches.
    let refs = read("life-tables");
    let six = kaplan_meier(&data(&refs["kaplanMeier"][1]["data"])).unwrap();
    assert_eq!((percentile(&six, 0.5), percentile(&six, 0.9)), (Some(23.0), None));
    assert!(kaplan_meier(&Data::new(vec![Observation::Left(3.0)])).is_none());
}

#[test]
fn the_life_table() {
    for case in read("life-tables")["lifeTables"].as_array().unwrap() {
        let name = case["name"].as_str().unwrap();
        let cuts: Vec<f64> = case["cuts"].as_array().unwrap().iter().map(num).collect();
        let rows = life_table(&data(&case["data"]), &cuts);
        for (r, w) in rows.iter().zip(case["rows"].as_array().unwrap()) {
            let got = [
                r.start,
                r.end,
                r.entered,
                r.failed,
                r.removed,
                r.chance,
                r.chance_se,
                r.survival,
                r.survival_se,
                r.hazard,
                r.hazard_se,
                r.density,
                r.density_se,
            ];
            for (i, g) in got.into_iter().enumerate() {
                near(g, num(&w[i]), 1e-13, &format!("{name}, column {i} from {}", r.start));
            }
        }
    }
}

#[test]
fn the_tests_of_equal_survival() {
    for case in read("life-tables")["tests"].as_array().unwrap() {
        let name = case["name"].as_str().unwrap();
        let samples: Vec<Data> = case["samples"].as_array().unwrap().iter().map(data).collect();
        let samples: Vec<&Data> = samples.iter().collect();
        for (key, by_risk) in [("logRank", false), ("wilcoxon", true)] {
            let got = compare(&samples, by_risk).unwrap();
            let want = &case[key];
            assert_eq!(got.df as f64, num(&want["df"]), "{name} {key}");
            // Two samples whose excess is exactly 0 leave rounding of 1e-33.
            let chi_square = num(&want["chiSquare"]);
            assert!((got.chi_square - chi_square).abs() <= 1e-12 * chi_square + 1e-25, "{name} {key}: {} for {chi_square}", got.chi_square);
            for (field, values) in [("excess", &got.excess), ("observed", &got.observed), ("expected", &got.expected)] {
                for (g, w) in values.iter().zip(want[field].as_array().unwrap()) {
                    assert!((g - num(w)).abs() <= 1e-12 * num(w).abs() + 1e-13, "{name} {key} {field}: {g} for {w}");
                }
            }
        }
    }
    // A sample with no units is left out of the degrees of freedom.
    let some = Data::new(vec![Observation::Exact(3.0), Observation::Exact(5.0)]);
    let more = Data::new(vec![Observation::Exact(4.0), Observation::Right(6.0)]);
    let none = Data::default();
    assert_eq!(compare(&[&some, &none, &more], false).unwrap().df, 1);
    assert!(compare(&[&some, &none], false).is_none());
}

#[test]
fn turnbulls_estimate() {
    for case in read("life-tables")["turnbull"].as_array().unwrap() {
        let name = case["name"].as_str().unwrap();
        let got = turnbull(&data(&case["data"])).unwrap();
        near(got.log_likelihood, num(&case["logLikelihood"]), 1e-12, name);
        let want = case["masses"].as_array().unwrap();
        assert_eq!(got.masses.len(), want.len(), "{name}");
        for (g, w) in got.masses.iter().zip(want) {
            near(g.start, num(&w[0]), 0.0, name);
            near(g.end, num(&w[1]), 0.0, name);
            near(g.chance, num(&w[2]), 1e-10, &format!("{name} up to {}", g.end));
            near(g.se, num(&w[3]), 1e-10, &format!("{name} up to {}", g.end));
        }
    }
}

fn point(got: Point, want: &Value, tolerance: f64, what: &str) {
    let want: Vec<f64> = want.as_array().unwrap().iter().map(num).collect();
    let want = &want[want.len() - 4..];
    for (g, w) in [got.estimate, got.se, got.lower, got.upper].into_iter().zip(want) {
        near(g, *w, tolerance, what);
    }
}

#[test]
fn the_gamma() {
    for case in read("life-data")["gammas"].as_array().unwrap() {
        let name = case["name"].as_str().unwrap();
        let times: Vec<f64> = case["data"].as_array().unwrap().iter().map(num).collect();
        let fit = fit_gamma(&times, &vec![1.0; times.len()], case["threshold"].as_bool().unwrap());
        let kind = case["kind"].as_str().unwrap();
        if kind == "runs-off" {
            assert_eq!(fit.unwrap_err(), LifeError::ThresholdRunsOff, "{name}");
            continue;
        }
        let fit = fit.unwrap();
        let expected = match kind {
            "none" => ThresholdKind::None,
            "estimated" => ThresholdKind::Estimated,
            _ => ThresholdKind::FirstFailure,
        };
        assert_eq!(fit.threshold_kind, expected, "{name}");
        let tolerance = if kind == "none" { 2e-12 } else { 1e-9 };
        near(fit.log_likelihood, num(&case["logLikelihood"]), 1e-12, name);
        let level = num(&case["level"]);
        let z = Base::Normal.quantile(0.5 + level / 2.0, 0.5 - level / 2.0);
        let parameters = fit.parameters(z);
        for (got, key) in parameters.into_iter().zip(["shape", "scale", "threshold"]) {
            point(got, &case["parameters"][key], tolerance, &format!("{name} {key}"));
        }
        for row in case["percentiles"].as_array().unwrap() {
            let p = num(&row[0]);
            point(fit.percentile(p, 1.0 - p, z), row, tolerance.max(1e-10), &format!("{name} percentile {p}"));
        }
        let (below, above) = fit.chances(num(&case["percentiles"][3][1]));
        assert!((below - 0.5).abs() < 1e-9 && (above - 0.5).abs() < 1e-9, "{name}: {below}");
    }
    assert_eq!(fit_gamma(&[3.0, 3.0], &[1.0, 1.0], false).unwrap_err(), LifeError::PointMass);
    assert_eq!(fit_gamma(&[3.0, 0.0], &[1.0, 1.0], false).unwrap_err(), LifeError::Nonpositive);
}

#[test]
fn turnbulls_estimate_of_seeded_records_meets_the_conditions_at_its_maximum() {
    let mut rng = create_random(20261226);
    for round in 0..303 {
        // The last rounds are large, with looks at times of their own.
        let n = if round < 300 { 1 + (rng.next() * rng.next() * 150.0) as usize } else { 1200 };
        let coarse = if round >= 300 {
            1e-6
        } else if round % 2 == 0 {
            1.0
        } else {
            0.01
        };
        let mut data = Data::default();
        for _ in 0..n {
            let mut times = [0.0; 3].map(|_| ((-rng.next().ln()).powf(0.6) * 40.0 / coarse).ceil() * coarse);
            let t = times[0];
            times[1..].sort_by(f64::total_cmp);
            let (a, b) = (times[1], times[2]);
            data.observations.push(if rng.next() < 0.2 {
                Observation::Exact(t)
            } else if t <= a {
                Observation::Left(a)
            } else if t > b || a == b {
                Observation::Right(b.min(t))
            } else {
                Observation::Interval(a, b)
            });
            data.weights.push(1.0 + (rng.next() * 3.0).floor());
        }
        let got = turnbull(&data).unwrap_or_else(|| panic!("round {round}: {data:?}"));
        assert!((got.masses.iter().map(|m| m.chance).sum::<f64>() - 1.0).abs() < 1e-12);
        let inside = |o: Observation, start: f64, end: f64| match o {
            Observation::Exact(t) => start == t && end == t,
            Observation::Right(t) => {
                if start == end {
                    start > t
                } else {
                    start >= t
                }
            }
            Observation::Left(t) => end <= t,
            Observation::Interval(a, b) => (if start == end { start > a } else { start >= a }) && end <= b,
        };
        let total: f64 = data.weights.iter().sum();
        let chance = |o: Observation| got.masses.iter().filter(|m| inside(o, m.start, m.end)).map(|m| m.chance).sum::<f64>();
        let slope = |start: f64, end: f64| data.iter().filter(|(o, _)| inside(*o, start, end)).map(|(o, w)| w / chance(o)).sum::<f64>();
        for m in &got.masses {
            assert!((slope(m.start, m.end) / total - 1.0).abs() < 1e-8, "round {round}: {m:?}: {}", slope(m.start, m.end) / total);
        }
        // No single time or gap between two named times would gain.
        let mut times: Vec<f64> = data.observations.iter().flat_map(|o| o.times()).flatten().collect();
        times.sort_by(f64::total_cmp);
        times.dedup();
        for pair in times.windows(2) {
            assert!(slope(pair[0], pair[1]) <= total * (1.0 + 1e-8), "round {round}: {pair:?}");
            assert!(slope(pair[1], pair[1]) <= total * (1.0 + 1e-8), "round {round}: {pair:?}");
        }
    }
}
