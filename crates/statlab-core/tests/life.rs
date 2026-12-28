//! Life data (`life.rs`) held to `scripts/references/lifeData.py` (mpmath at 60 digits): the
//! standard distributions in both far tails, intervals from 1e-12 wide, and fits with every kind
//! of censoring, covariates, group scales, given scales and thresholds, with their covariances and
//! every estimate's standard error and interval.

use serde_json::Value;
use statlab_core::life::{Base, Data, Family, Fit, LifeError, Model, Observation, Point, Scale, Threshold, ThresholdKind};
use statlab_core::random::{Random, SeededRandom, create_random};

fn references() -> Value {
    let path = format!("{}/../../src/analyses/references/life-data.json", env!("CARGO_MANIFEST_DIR"));
    serde_json::from_str(&std::fs::read_to_string(path).unwrap()).unwrap()
}

fn num(v: &Value) -> f64 {
    v.as_f64().unwrap_or(f64::NAN)
}

/// The largest relative difference seen, with where.
struct Worst {
    size: f64,
    place: String,
    limit: f64,
    failures: Vec<String>,
}

impl Worst {
    fn new(limit: f64) -> Worst {
        Worst { size: 0.0, place: String::new(), limit, failures: Vec::new() }
    }

    fn see(&mut self, got: f64, want: f64, allowance: f64, place: impl Fn() -> String) {
        let size = if got == want { 0.0 } else { (got - want).abs() / (want.abs() + allowance) };
        if size > self.limit || size.is_nan() {
            self.failures.push(format!("{}: {got:e} for {want:e} ({size:.1e})", place()));
        }
        if size > self.size {
            self.size = size;
            self.place = place();
        }
    }

    fn done(self, what: &str) {
        println!("{what}: {:.2e} at {}", self.size, self.place);
        assert!(
            self.failures.is_empty(),
            "{what}: {} past {:e}:\n{}",
            self.failures.len(),
            self.limit,
            self.failures[..self.failures.len().min(25)].join("\n")
        );
    }
}

fn base(id: &str) -> Base {
    match id {
        "smallest" => Base::SmallestExtreme,
        "largest" => Base::LargestExtreme,
        "normal" => Base::Normal,
        _ => Base::Logistic,
    }
}

#[test]
fn the_standard_distributions_keep_their_digits_in_both_tails() {
    let refs = references();
    let mut worst = Worst::new(4e-14);
    for row in refs["bases"].as_array().unwrap() {
        let (b, z) = (base(row["base"].as_str().unwrap()), num(&row["z"]));
        let check = |worst: &mut Worst, name: &str, got: &[f64]| {
            for (i, (g, w)) in got.iter().zip(row[name].as_array().unwrap()).enumerate() {
                // A derivative far below the doubles may be 0.
                worst.see(*g, num(w), 1e-290, || format!("{} {name}[{i}] at {z}", row["base"]));
            }
        };
        let p = b.ln_pdf(z);
        check(&mut worst, "pdf", &[p.value, p.d1]);
        let s = b.ln_sf(z);
        check(&mut worst, "sf", &[s.value, s.d1, s.d2]);
        let c = b.ln_cdf(z);
        check(&mut worst, "cdf", &[c.value, c.d1, c.d2]);
    }
    worst.done("distributions");
}

/// ln h(z) and its slope, by mpmath at 40 digits, far past where the density and the survival vanish.
#[test]
fn hazards_keep_their_digits_where_nothing_survives() {
    let cases = [
        (Base::SmallestExtreme, 40.0, 40.0, 1.0),
        (Base::SmallestExtreme, 488.0, 488.0, 1.0),
        (Base::LargestExtreme, -3.0, -17.085_536_921_295_49, 19.085_536_961_193_093),
        (Base::LargestExtreme, 0.0, -0.541_324_854_612_918_1, 0.581_976_706_869_326_4),
        (Base::LargestExtreme, 8.0, -0.000_167_736_002_916_864_8, 0.000_167_740_691_882_464_94),
        (Base::Normal, -30.0, -450.918_938_533_204_67, 30.0),
        (Base::Normal, 2.5, 1.037_709_744_074_017_8, 0.322_744_797_663_907_2),
        (Base::Normal, 8.0, 2.094_498_626_709_877, 0.121_368_112_236_112_68),
        (Base::Normal, 1e4, 9.210_340_381_976_182, 0.000_099_999_998_000_000_1),
        (Base::Logistic, -3.0, -3.048_587_351_573_742, 0.952_574_126_822_433_2),
        (Base::Logistic, 40.0, -4.248_354_255_291_589e-18, 4.248_354_255_291_589e-18),
    ];
    for (base, z, value, slope) in cases {
        let (v, s) = base.ln_hazard(z);
        assert!((v - value).abs() <= 1e-15 * value.abs().max(1.0), "{base:?} at {z}: {v} for {value}");
        assert!((s - slope).abs() <= 1e-14 * slope, "{base:?}'s slope at {z}: {s} for {slope}");
    }
}

#[test]
fn intervals_keep_their_digits_however_narrow() {
    let refs = references();
    let mut worst = Worst::new(1e-12);
    for row in refs["intervals"].as_array().unwrap() {
        let (b, a, d) = (base(row["base"].as_str().unwrap()), num(&row["a"]), num(&row["d"]));
        let j = b.interval(a, d);
        for (name, got) in [("value", j.value), ("da", j.da), ("dd", j.dd), ("daa", j.daa), ("dad", j.dad), ("ddd", j.ddd)] {
            // The mixed derivatives are differences of terms of this size.
            let size = match name {
                "value" => 1.0,
                "da" => j.dd.abs().min(1.0),
                "dd" => 0.0,
                "daa" => 1.0 + j.da * j.da,
                "dad" => j.dd * (1.0 + j.da.abs()),
                _ => j.dd * j.dd,
            };
            worst.see(got, num(&row[name]), size, || format!("{} {name} at {a} + {d}", row["base"]));
        }
    }
    worst.done("intervals");
}

fn data(entry: &Value) -> Data {
    let mut observations = Vec::new();
    let mut weights = Vec::new();
    for row in entry["data"].as_array().unwrap() {
        let (a, b) = (num(&row[1]), num(&row[2]));
        observations.push(match row[0].as_str().unwrap() {
            "exact" => Observation::Exact(a),
            "right" => Observation::Right(a),
            "left" => Observation::Left(a),
            _ => Observation::Interval(a, b),
        });
        weights.push(num(&row[3]));
    }
    Data { observations, weights }
}

fn list(v: &Value) -> Vec<f64> {
    v.as_array().map_or(Vec::new(), |a| a.iter().map(num).collect())
}

fn quantile(level: f64) -> f64 {
    Base::Normal.quantile(0.5 + level / 2.0, 0.5 - level / 2.0)
}

/// Each number of a point against the reference's four, a value allowed `size` more of its own
/// rounding (cancellation about a far origin).
fn point(worst: &mut Worst, got: Point, want: &Value, size: f64, place: &dyn Fn() -> String) {
    let want = list(want);
    let want = if want.len() == 5 { &want[1..] } else { &want[..] };
    for (i, (g, w)) in [got.estimate, got.se, got.lower, got.upper].into_iter().zip(want).enumerate() {
        worst.see(g, *w, if i == 1 { 0.0 } else { size }, || format!("{}[{i}]", place()));
    }
}

fn estimates(worst: &mut Worst, fit: &Fit, entry: &Value) {
    let name = entry["name"].as_str().unwrap();
    let z = quantile(num(&entry["level"]));
    for at in entry["at"].as_array().unwrap() {
        let (x, g) = (list(&at["x"]), at["group"].as_u64().unwrap() as usize);
        let parameters = fit.parameters(&x, g, z);
        assert_eq!(parameters.len(), at["parameters"].as_object().unwrap().len(), "{name}");
        // A location or a threshold is a difference on the scale of the spread too.
        let spread = if fit.family.is_log() { 0.0 } else { fit.sigma(g) };
        for p in parameters {
            let size = if p.name == "threshold" {
                fit.unit.abs()
            } else if p.name == "location" {
                spread + 1.0f64.min(fit.unit)
            } else {
                0.0
            };
            point(worst, p.point, &at["parameters"][p.name], size, &|| format!("{name} {}", p.name));
        }
        for row in at["percentiles"].as_array().unwrap() {
            let p = num(&row[0]);
            point(worst, fit.percentile(p, 1.0 - p, &x, g, z), row, spread, &|| format!("{name} percentile {p}"));
        }
        for row in at["survival"].as_array().unwrap() {
            point(worst, fit.survival(num(&row[0]), &x, g, z).survival, row, 0.0, &|| format!("{name} survival at {}", row[0]));
        }
        for row in at["hazard"].as_array().unwrap() {
            point(worst, fit.hazard(num(&row[0]), &x, g, z), row, 0.0, &|| format!("{name} hazard at {}", row[0]));
        }
        for (key, got) in [("mean", fit.mean(&x, g, z)), ("sd", fit.deviation(&x, g, z)), ("iqr", Some(fit.quartile_range(&x, g, z)))] {
            assert_eq!(got.is_none(), at[key].is_null(), "{name} {key}");
            if let Some(got) = got {
                point(worst, got, &at[key], if key == "mean" { spread } else { 0.0 }, &|| format!("{name} {key}"));
            }
        }
    }
}

#[test]
fn fits_with_every_kind_of_record_are_the_references() {
    let refs = references();
    let (mut worst, mut far) = (Worst::new(2e-12), Worst::new(3e-9));
    for entry in refs["fits"].as_array().unwrap() {
        let name = entry["name"].as_str().unwrap();
        let family = Family::from_id(entry["family"].as_str().unwrap()).unwrap();
        let data = data(entry);
        let covariates: Vec<Vec<f64>> = entry["covariates"].as_array().map_or(Vec::new(), |c| c.iter().map(list).collect());
        let groups: Vec<usize> = list(&entry["groups"]).iter().map(|g| *g as usize).collect();
        let scale = match entry["sigma"].as_f64() {
            Some(s) => Scale::Fixed(s),
            None if groups.is_empty() => Scale::Estimated,
            None => Scale::ByGroup(&groups),
        };
        let model = Model { covariates: &covariates, scale, ..Model::new(family, &data) };
        let fit = model.fit().unwrap_or_else(|e| panic!("{name}: {e:?}"));
        // Values whose last digits are the times' own rounding.
        let worst =
            if name.starts_with("small spread") || name.starts_with("a billion off") && family.is_log() { &mut far } else { &mut worst };
        worst.see(fit.log_likelihood, num(&entry["logLikelihood"]), 1.0, || format!("{name} ln L"));
        let covariance = fit.raw_covariance().unwrap();
        let want: Vec<Vec<f64>> = entry["covariance"].as_array().unwrap().iter().map(list).collect();
        for (i, row) in want.iter().enumerate() {
            for (j, w) in row.iter().enumerate() {
                // A covariance against its two variances.
                let size = if i == j { 0.0 } else { (want[i][i] * want[j][j]).sqrt() };
                worst.see(covariance[i][j], *w, size, || format!("{name} covariance[{i}][{j}]"));
            }
        }
        let theta = list(&entry["theta"]);
        for (i, c) in fit.coefficients(1.96).iter().enumerate() {
            worst.see(c.estimate, theta[i], c.se, || format!("{name} b{i}"));
        }
        estimates(worst, &fit, entry);
    }
    worst.done("fits");
    far.done("fits of values far from 0 against their spread");
}

#[test]
fn thresholds_are_the_highest_interior_maximum_or_the_first_failures() {
    let refs = references();
    let mut worst = Worst::new(1e-9);
    for entry in refs["thresholds"].as_array().unwrap() {
        let name = entry["name"].as_str().unwrap();
        let family = Family::from_id(entry["family"].as_str().unwrap()).unwrap();
        let data = data(entry);
        let model = Model::new(family, &data);
        let kind = entry["kind"].as_str().unwrap();
        println!("{name}: {kind}");
        if kind == "runs-off" {
            assert_eq!(model.fit().unwrap_err(), LifeError::ThresholdRunsOff, "{name}");
            continue;
        }
        let fit = model.fit().unwrap_or_else(|e| panic!("{name}: {e:?}"));
        assert_eq!(fit.threshold_kind, if kind == "estimated" { ThresholdKind::Estimated } else { ThresholdKind::FirstFailure }, "{name}");
        worst.see(fit.log_likelihood, num(&entry["logLikelihood"]), 1.0, || format!("{name} ln L"));
        if kind == "estimated" {
            for g in model.gradient_at(&fit).unwrap() {
                assert!(g.abs() < 1e-9, "{name}: a slope of {g:e} standard errors is left");
            }
        }
        estimates(&mut worst, &fit, entry);
    }
    worst.done("thresholds");
}

/// The same values 2³⁰ further off (exact, being multiples of 2⁻¹⁰) take the same fit, their
/// threshold moved: the search works on the times less the first.
#[test]
fn thresholds_far_from_0_are_the_same_fit_moved() {
    let far = 2f64.powi(30);
    let t: Vec<f64> =
        [1230, 1942, 2099, 2662, 2775, 3379, 3994, 4505, 5120, 5731, 6348, 7475, 8806].iter().map(|v| f64::from(*v) / 1024.0).collect();
    for family in [Family::Weibull3, Family::Lognormal3, Family::Loglogistic3] {
        let fit = |move_by: f64| {
            let mut observations: Vec<Observation> = t.iter().map(|v| Observation::Exact(v + move_by)).collect();
            observations.push(Observation::Right(7.0 + move_by));
            observations.push(Observation::Interval(2.0 + move_by, 3.0 + move_by));
            Model::new(family, &Data::new(observations)).fit().unwrap()
        };
        for far in [far, -far] {
            let (near, away) = (fit(0.0), fit(far));
            assert_eq!(near.threshold_kind, away.threshold_kind, "{family:?}");
            assert!(
                (near.log_likelihood - away.log_likelihood).abs() < 1e-10,
                "{family:?}: {} {}",
                near.log_likelihood,
                away.log_likelihood
            );
            assert!((near.ln_sigma[0] - away.ln_sigma[0]).abs() < 1e-8, "{family:?}: {} {}", near.ln_sigma[0], away.ln_sigma[0]);
            let moved = away.threshold * away.unit - far;
            assert!((near.threshold * near.unit - moved).abs() < 1e-6, "{family:?}: {} {moved}", near.threshold * near.unit);
        }
    }
}

#[test]
fn what_cannot_be_fitted_says_why() {
    use Observation::*;
    let fit = |family: Family, observations: Vec<Observation>| Model::new(family, &Data::new(observations)).fit().map(|_| ());
    assert_eq!(fit(Family::Weibull, vec![]), Err(LifeError::NoFailures));
    assert_eq!(fit(Family::Weibull, vec![Right(5.0), Right(9.0)]), Err(LifeError::NoFailures));
    assert_eq!(fit(Family::Normal, vec![Left(5.0), Left(9.0)]), Err(LifeError::OnlyLeft));
    assert_eq!(fit(Family::Weibull, vec![Exact(5.0)]), Err(LifeError::PointMass));
    assert_eq!(fit(Family::Weibull, vec![Exact(5.0), Exact(5.0), Right(3.0), Left(9.0), Interval(4.0, 5.0)]), Err(LifeError::PointMass));
    assert_eq!(fit(Family::Normal, vec![Interval(1.0, 4.0), Interval(3.0, 6.0)]), Err(LifeError::PointMass));
    assert_eq!(fit(Family::Lognormal, vec![Right(1.0), Left(4.0)]), Err(LifeError::PointMass));
    assert_eq!(fit(Family::Lognormal, vec![Right(4.0), Left(1.0)]), Err(LifeError::NoTrend));
    assert_eq!(fit(Family::Weibull, vec![Exact(5.0), Exact(0.0)]), Err(LifeError::Nonpositive));
    assert_eq!(fit(Family::Weibull, vec![Exact(5.0), Exact(f64::NAN)]), Err(LifeError::BadValue));
    assert_eq!(fit(Family::Weibull3, vec![Exact(5.0), Exact(5.0)]), Err(LifeError::PointMass));
    // One failure is enough when others outlast it, and for the exponential always.
    assert_eq!(fit(Family::Weibull, vec![Exact(5.0), Right(6.0)]), Ok(()));
    assert_eq!(fit(Family::Exponential, vec![Exact(5.0)]), Ok(()));
    // Covariates: a constant one, a repeated one, and one that explains the failures exactly.
    let data = Data::new(vec![Exact(5.0), Exact(7.0), Exact(6.0), Right(9.0)]);
    let with = |c: Vec<Vec<f64>>| Model { covariates: &c, ..Model::new(Family::Weibull, &data) }.fit().map(|_| ());
    assert_eq!(with(vec![vec![1.0, 2.0, 1.0, 3.0]]), Ok(()));
    assert_eq!(with(vec![vec![2.0; 4]]), Err(LifeError::Aliased(0)));
    assert_eq!(with(vec![vec![1.0, 2.0, 1.0, 3.0], vec![3.0, 5.0, 3.0, 7.0]]), Err(LifeError::Aliased(1)));
    let exact = Data::new(vec![Exact(1.0), Exact(2.0), Exact(4.0)]);
    let c = vec![vec![0.0, 1.0, 2.0]];
    assert_eq!(Model { covariates: &c, ..Model::new(Family::Lognormal, &exact) }.fit().map(|_| ()), Err(LifeError::NoMaximum));
}

#[test]
fn a_given_fit_gives_its_estimates_without_errors() {
    let fit = Fit::given(Family::Weibull, 1000.0f64.ln(), 0.5, 0.0);
    let p = fit.percentile(0.632_120_558_828_557_7, 0.367_879_441_171_442_3, &[], 0, 1.96);
    assert!((p.estimate - 1000.0).abs() < 1e-9 && p.se.is_nan() && p.lower.is_nan());
    assert!((fit.survival(1000.0, &[], 0, 1.96).survival.estimate - (-1.0f64).exp()).abs() < 1e-15);
    let held = Fit::given(Family::Normal, 50.0, 4.0, 0.0);
    assert!((held.mean(&[], 0, 1.96).unwrap().estimate - 50.0).abs() < 1e-14 && (held.sigma(0) - 4.0).abs() < 1e-14);
    // A threshold given to a fit.
    let data = Data::new([512.0, 540.0, 561.0, 600.0].map(Observation::Exact).to_vec());
    let fit = Model { threshold: Threshold::Given(500.0), ..Model::new(Family::Weibull3, &data) }.fit().unwrap();
    assert_eq!((fit.threshold_kind, fit.lambda()), (ThresholdKind::Given, 500.0));
    let past = Data::new([12.0, 40.0, 61.0, 100.0].map(Observation::Exact).to_vec());
    let two = Model::new(Family::Weibull, &past).fit().unwrap();
    assert!((fit.sigma(0) / two.sigma(0) - 1.0).abs() < 1e-13 && (fit.log_likelihood - two.log_likelihood).abs() < 1e-12);
}

/// A seeded worksheet of one of many shapes: every kind of record, ties, few or many units, times
/// near 1 or far from it.
fn random_data(rng: &mut SeededRandom, family: Family) -> Data {
    let n = 2 + (rng.next() * rng.next() * 40.0) as usize;
    let (censoring, intervals, coarse) = (rng.next() * 0.8, rng.next() * rng.next(), rng.next() < 0.4);
    let sigma = (rng.next() * 4.0 - 3.0).exp();
    let shift = if family.has_threshold() { 100.0 * rng.next() } else { 0.0 };
    let mut data = Data::default();
    let mut time = || {
        let u = rng.next().clamp(1e-12, 1.0 - 1e-12);
        let y = 3.0 + sigma * family.base().quantile(u, 1.0 - u);
        let t = if family.is_log() { shift + y.exp() } else { y * 10.0 };
        if coarse { (t.clamp(1e-3, 1e9) * 2.0).ceil() / 2.0 } else { t }
    };
    let pairs: Vec<(f64, f64, f64)> = (0..n).map(|_| (time(), time(), time())).collect();
    for (t, c, b) in pairs {
        let (u, v) = (rng.next(), rng.next());
        data.observations.push(if v < intervals {
            if t <= c.min(b) {
                Observation::Left(c.min(b))
            } else if t > c.max(b) {
                Observation::Right(c.max(b))
            } else {
                Observation::Interval(c.min(b), c.max(b))
            }
        } else if u < censoring && c < t {
            Observation::Right(c)
        } else {
            Observation::Exact(t)
        });
        data.weights.push(if u < 0.2 { 1.0 + (v * 5.0).floor() } else { 1.0 });
    }
    data
}

#[test]
#[ignore = "timing by hand: --release -- --ignored --nocapture"]
fn how_long_a_hundred_thousand_take() {
    let mut rng = create_random(5);
    for family in Family::ALL {
        let mut data = Data::default();
        for _ in 0..100_000 {
            let u = rng.next();
            let t = 100.0 + 50.0 * (0.6 * family.base().quantile(u, 1.0 - u)).exp();
            data.observations.push(if t > 180.0 { Observation::Right(180.0) } else { Observation::Exact(t) });
            data.weights.push(1.0);
        }
        let start = std::time::Instant::now();
        let fit = Model::new(family, &data).fit();
        println!("{}: {:?}, {:?}", family.id(), start.elapsed(), fit.map(|f| (f.threshold_kind, f.lambda())));
    }
}

#[test]
fn seeded_worksheets_give_a_maximum_or_a_reason() {
    let mut rng = create_random(20261226);
    let mut counts = std::collections::BTreeMap::new();
    for round in 0..150 {
        for family in Family::ALL {
            let data = random_data(&mut rng, family);
            let model = Model::new(family, &data);
            let place = || format!("round {round}, {}: {data:?}", family.id());
            match model.fit() {
                Err(e) => {
                    *counts.entry(format!("{} {e:?}", family.id())).or_insert(0) += 1;
                    assert_ne!(e, LifeError::NotConverged, "{}", place());
                    assert_ne!(e, LifeError::BadValue, "{}", place());
                }
                Ok(fit) => {
                    *counts.entry(format!("{} {:?}", family.id(), fit.threshold_kind)).or_insert(0) += 1;
                    for g in model.gradient_at(&fit).unwrap() {
                        assert!(g.abs() < 1e-6, "a slope of {g:e} standard errors, {}", place());
                    }
                    assert!(
                        (model_value(&fit, &data) / fit.log_likelihood - 1.0).abs() < 1e-9
                            || (model_value(&fit, &data) - fit.log_likelihood).abs() < 1e-9,
                        "{}",
                        place()
                    );
                    // No step of a tenth of a standard error does better.
                    let c = fit.covariance.as_ref().unwrap();
                    for (i, row) in c.iter().enumerate() {
                        for step in [-0.1, 0.1] {
                            let mut other = fit.clone();
                            let d = step * row[i].sqrt();
                            if i == 0 {
                                other.location[0] += d;
                            } else if i == 1 && !fit.scale_fixed {
                                other.ln_sigma[0] += d;
                            } else {
                                other.threshold += d;
                            }
                            let v = model_value(&other, &data);
                            assert!(
                                v.is_nan() || v <= fit.log_likelihood + 1e-9 * fit.log_likelihood.abs(),
                                "{v} past {}, {}",
                                fit.log_likelihood,
                                place()
                            );
                        }
                    }
                    for p in [0.01, 0.5, 0.99] {
                        let t = fit.percentile(p, 1.0 - p, &[], 0, 1.96);
                        assert!(
                            t.estimate.is_finite() && t.se.is_finite() && t.lower <= t.estimate && t.estimate <= t.upper,
                            "{t:?}, {}",
                            place()
                        );
                        let s = fit.survival(t.estimate, &[], 0, 1.96);
                        assert!(
                            (s.failure.estimate - p).abs() < if fit.threshold_kind == ThresholdKind::None { 1e-10 } else { 1e-3 }
                                // A time a rounding away from the threshold.
                                || (t.estimate - fit.lambda()).abs() < 1e-9 * t.estimate.abs(),
                            "{s:?}, {}",
                            place()
                        );
                    }
                }
            }
        }
    }
    // Hopeless thresholds stay rare, with more than a few failures.
    let of = |kind: &str| counts.iter().filter(|(k, _)| k.ends_with(kind)).map(|(_, n)| *n).sum::<usize>();
    println!("{counts:#?}");
    assert!(of("ThresholdUnbounded") * 6 < of("Estimated") + of("FirstFailure"));
}

fn model_value(fit: &Fit, data: &Data) -> f64 {
    fit.log_likelihood_of(data, &[], &[])
}
