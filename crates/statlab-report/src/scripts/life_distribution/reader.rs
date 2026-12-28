//! The engine's result as a "test" result: its tables, graphs, readings and explanations.

use serde_json::{Value, json};
use statlab_core::life::{Base, Family};

use super::super::basic_tests::{glossary, m, p, table};
use crate::views::plain::life_distribution::{family_name, life_readings, life_story, units, why};
use crate::views::plain::num;

/// Rows of a staircase shown at most; more are thinned, the ends kept.
const MOST_ROWS: usize = 400;
/// Points and steps kept in a graph.
const MOST_MARKS: usize = 1500;

struct Reader<'a> {
    value: &'a Value,
    samples: Vec<&'a Value>,
    /// The samples' names, when there are several.
    names: Option<Vec<Value>>,
    level: Value,
    name: Value,
}

type Column<'a> = (Value, &'a str);

fn percent(value: &Value) -> Value {
    value.as_f64().map_or(Value::Null, |v| json!(100.0 * v))
}

fn ends(point: &Value) -> Value {
    json!([point["lower"], point["upper"]])
}

fn percent_ends(point: &Value) -> Value {
    json!([percent(&point["lower"]), percent(&point["upper"])])
}

fn list(value: &Value) -> impl Iterator<Item = &Value> {
    value.as_array().into_iter().flatten()
}

fn numbers(value: &Value) -> Vec<f64> {
    list(value).filter_map(Value::as_f64).collect()
}

fn text(text: &str) -> Value {
    m("testText", &[("text", json!(text))])
}

/// Every `n`-th of the items when there are more than `most`, the first and last kept.
fn thinned<T: Clone>(items: &[T], most: usize) -> Vec<T> {
    if items.len() <= most {
        return items.to_vec();
    }
    let last = items.len() - 1;
    (0..most).map(|k| items[(k as f64 * last as f64 / (most - 1) as f64).round() as usize].clone()).collect()
}

impl<'a> Reader<'a> {
    fn several(&self) -> bool {
        self.names.is_some()
    }

    /// A table with each sample's rows, its name in front when there are several.
    fn table(&self, caption: Value, columns: &[Column], rows: impl Fn(usize, &'a Value) -> Vec<Vec<Value>>) -> Option<Value> {
        let mut all = Vec::new();
        for (i, sample) in self.samples.iter().enumerate() {
            for mut row in rows(i, sample) {
                if let Some(names) = &self.names {
                    row.insert(0, names[i].clone());
                }
                all.push(row);
            }
        }
        let mut columns: Vec<Column> = columns.to_vec();
        if self.several() {
            columns.insert(0, (p("ldSample"), "text"));
        }
        (!all.is_empty()).then(|| table(caption, &columns, all))
    }

    fn interval(&self) -> Column<'static> {
        (m("ldInterval", &[("level", self.level.clone())]), "interval:sig6")
    }

    fn series_name(&self, i: usize) -> Value {
        self.names.as_ref().map_or_else(|| p("ldNone"), |names| names[i].clone())
    }

    /// The units of every sample, by what is known of them.
    fn tested(&self) -> Option<Value> {
        let any = |key: &str| self.samples.iter().any(|s| s["counts"][key].as_f64().unwrap_or(0.0) > 0.0);
        let (left, between) = (any("left"), any("between"));
        let mut columns: Vec<Column> = vec![(p("ldUnits"), "count"), (p("ldFailed"), "count"), (p("ldRunning"), "count")];
        if left {
            columns.push((p("ldLeft"), "count"));
        }
        if between {
            columns.push((p("ldBetween"), "count"));
        }
        self.table(p("ldTested"), &columns, |_, sample| {
            let (all, failed, running) = units(sample);
            let mut row = vec![json!(all), json!(failed), json!(running)];
            if left {
                row.push(sample["counts"]["left"].clone());
            }
            if between {
                row.push(sample["counts"]["between"].clone());
            }
            vec![row]
        })
    }

    /// The rows of a fit's lives, or of a promise's.
    fn lives(&self) -> Vec<Value> {
        let fitted = self.table(
            m("ldLives", &[("name", self.name.clone()), ("level", self.level.clone())]),
            &[(p("ldMeasure"), "text"), (p("ldEstimate"), "sig6"), self.interval()],
            |_, sample| {
                let fit = &sample["fit"];
                if !fit.is_object() {
                    if sample["promise"].is_object() {
                        return Vec::new();
                    }
                    let reason = why(sample["refused"].as_str().unwrap_or(""));
                    let said = m("plainLdOf", &[("sample", p("ldRefused")), ("text", reason)]);
                    return vec![vec![said, Value::Null, json!([null, null])]];
                }
                let rows = [
                    ("ldB10", "b10"),
                    ("ldQ1", "q1"),
                    ("ldMedian", "median"),
                    ("ldQ3", "q3"),
                    ("ldMean", "mean"),
                    ("ldDeviation", "deviation"),
                    ("ldIqr", "iqr"),
                ];
                rows.iter().map(|(key, of)| vec![p(key), fit[*of]["estimate"].clone(), ends(&fit[*of])]).collect()
            },
        );
        let promised = self.table(
            m("ldLivesLeast", &[("name", self.name.clone()), ("level", self.level.clone())]),
            &[(p("ldMeasure"), "text"), (p("ldLeast"), "sig6")],
            |_, sample| {
                let promise = &sample["promise"];
                if !promise.is_object() {
                    return Vec::new();
                }
                let mut rows: Vec<Vec<Value>> = [("ldB10", "b10"), ("ldMedian", "median"), ("ldMean", "mean")]
                    .iter()
                    .map(|(key, of)| vec![p(key), promise[*of].clone()])
                    .collect();
                for parameter in list(&promise["parameters"]) {
                    rows.push(vec![parameter_name(parameter), parameter["least"].clone()]);
                }
                rows
            },
        );
        fitted.into_iter().chain(promised).collect()
    }

    /// The share still running and failed at each time asked, from what each sample gives.
    fn at_times(&self, of: impl Fn(&'a Value) -> Vec<(Option<Value>, &'a Value)>) -> Option<Value> {
        let interval = self.interval().0;
        let cases = self.samples.iter().any(|s| of(s).iter().any(|(case, _)| case.is_some()));
        let mut columns: Vec<Column> = vec![(p("ldTime"), "number"), (p("ldAlive"), "sig5"), (interval.clone(), "interval:sig5")];
        columns.extend([(p("ldGone"), "sig5"), (interval, "interval:sig5")]);
        if cases {
            columns.insert(0, (p("ldCase"), "text"));
        }
        self.table(m("ldAtTimes", &[("level", self.level.clone())]), &columns, |_, sample| {
            let row = |case: &Option<Value>, row: &Value| {
                let (alive, gone) = (&row["survival"], &row["failure"]);
                let mut cells = vec![
                    row["time"].clone(),
                    percent(&alive["estimate"]),
                    percent_ends(alive),
                    percent(&gone["estimate"]),
                    percent_ends(gone),
                ];
                if cases {
                    cells.insert(0, case.clone().unwrap_or_else(|| p("ldNone")));
                }
                cells
            };
            of(sample).iter().flat_map(|(case, source)| list(&source["survival"]).map(|r| row(case, r)).collect::<Vec<_>>()).collect()
        })
    }

    fn percentiles(&self, of: impl Fn(&'a Value) -> &'a Value) -> Option<Value> {
        self.table(
            p("ldPercentiles"),
            &[(p("ldPercent"), "number"), (p("ldTime"), "sig6"), (p("ldError"), "sig6"), self.interval()],
            |_, sample| {
                list(&of(sample)["percentiles"])
                    .map(|row| vec![row["percent"].clone(), row["estimate"].clone(), row["se"].clone(), ends(row)])
                    .collect()
            },
        )
    }

    /// The staircase of a sample as a series: its steps in percent and the units taken off.
    fn staircase(&self, i: usize, steps: &Value, line: Value) -> Value {
        let marks: Vec<Value> =
            numbers(&steps["time"]).into_iter().zip(numbers(&steps["survival"])).map(|(time, s)| json!([time, 100.0 * s])).collect();
        json!({
            "name": self.series_name(i), "color": i, "points": [], "steps": thinned(&marks, MOST_MARKS),
            "running": thinned(&numbers(&steps["running"]), MOST_MARKS), "line": line,
        })
    }

    fn life(&self, title: Value, key: &str, panels: Vec<Value>) -> Value {
        json!({ "title": title, "key": p(key), "panels": panels })
    }

    /// One panel over the reader's own times.
    fn panel(&self, title: Value, y_title: &str, scale: &str, series: Vec<Value>) -> Value {
        json!({ "title": title, "xTitle": self.name, "yTitle": p(y_title), "scale": scale, "log": false, "series": series })
    }
}

fn parameter_name(parameter: &Value) -> Value {
    let name = p(&format!("ldParam_{}", parameter["name"].as_str().unwrap_or("scale")));
    if parameter["fixed"] == json!(true) { m("ldHeld", &[("name", name)]) } else { name }
}

fn parameter_rows(fit: &Value) -> Vec<Vec<Value>> {
    list(&fit["parameters"])
        .map(|q| {
            vec![parameter_name(q), q["estimate"].clone(), if q["fixed"] == json!(true) { Value::Null } else { q["se"].clone() }, ends(q)]
        })
        .collect()
}

/// A curve of a fit or a system over time as a series' line, in percent for the share still running.
fn curve_line(curve: &Value, value: &str, lower: &str, upper: &str, scale: f64, limits: bool) -> Value {
    let of = |key: &str| -> Vec<Value> {
        list(&curve[key]).map(|v| v.as_f64().map(|v| scale * v).filter(|v| v.is_finite()).map_or(Value::Null, |v| json!(v))).collect()
    };
    let none = vec![Value::Null; numbers(&curve["time"]).len()];
    let (lower, upper) = if limits { (of(lower), of(upper)) } else { (none.clone(), none) };
    json!({ "at": curve["time"], "value": of(value), "lower": lower, "upper": upper })
}

/// Where a family's probability plot is straight: its scale, and whether over the logarithm of time.
fn scale_of(family: &str) -> (&'static str, bool) {
    let family = Family::from_id(family).unwrap_or(Family::Weibull);
    let scale = match family.base() {
        Base::SmallestExtreme => "smallest",
        Base::LargestExtreme => "largest",
        Base::Normal => "normal",
        Base::Logistic => "logistic",
    };
    (scale, family.is_log())
}

/// A fit's points and line on its probability scale, as a series, its times past the threshold.
fn plotted(fit: &Value, name: Value, color: usize, limits: bool) -> Value {
    let threshold = list(&fit["parameters"]).find(|q| q["name"] == json!("threshold")).and_then(|q| q["estimate"].as_f64()).unwrap_or(0.0);
    let log = scale_of(fit["family"].as_str().unwrap_or("")).1;
    let shown = |t: f64| (t.is_finite() && (!log || t > 0.0)).then_some(t);
    let points: Vec<Value> = numbers(&fit["points"]["time"])
        .into_iter()
        .zip(numbers(&fit["points"]["percent"]))
        .filter_map(|(time, percent)| Some(json!([shown(time - threshold)?, percent])))
        .collect();
    let of = |key: &str| -> Vec<Value> {
        list(&fit["line"][key]).map(|v| v.as_f64().and_then(|v| shown(v - threshold)).map_or(Value::Null, |v| json!(v))).collect()
    };
    let none = vec![Value::Null; list(&fit["line"]["percent"]).count()];
    let (lower, upper) = if limits { (of("lower"), of("upper")) } else { (none.clone(), none) };
    json!({
        "name": name, "color": color, "points": thinned(&points, MOST_MARKS), "steps": [], "running": [],
        "line": { "at": fit["line"]["percent"], "value": of("fit"), "lower": lower, "upper": upper },
    })
}

impl Reader<'_> {
    /// The horizontal title of a probability plot.
    fn past_threshold(&self, family: &str) -> Value {
        if statlab_data::settings::life_threshold(family) {
            m("ldLessThreshold", &[("name", self.name.clone())])
        } else {
            self.name.clone()
        }
    }

    fn probability_panel(&self, title: Value, family: &str, series: Vec<Value>) -> Value {
        let (scale, log) = scale_of(family);
        json!({ "title": title, "xTitle": self.past_threshold(family), "yTitle": p("ldPercentAxis"), "scale": scale, "log": log, "series": series })
    }

    fn fit(&self, family: &str) -> (Vec<Value>, Vec<Value>) {
        let family_words = family_name(family);
        let fits: Vec<(usize, &Value)> = self.samples.iter().map(|s| &s["fit"]).enumerate().filter(|(_, f)| f.is_object()).collect();
        let mut tables: Vec<Value> = self.tested().into_iter().collect();
        tables.extend(self.lives());
        tables.extend(self.at_times(|sample| vec![(None, &sample["fit"])]));
        tables.extend(self.table(
            m("ldAtTimesLeast", &[("level", self.level.clone())]),
            &[(p("ldTime"), "number"), (p("ldAliveLeast"), "sig5")],
            |_, sample| list(&sample["promise"]["survival"]).map(|r| vec![r["time"].clone(), percent(&r["least"])]).collect(),
        ));
        tables.extend(self.table(
            m("ldParameters", &[("family", family_words.clone())]),
            &[(p("ldParameter"), "text"), (p("ldEstimate"), "sig6"), (p("ldError"), "sig6"), self.interval()],
            |_, sample| parameter_rows(&sample["fit"]),
        ));
        tables.extend(self.percentiles(|sample| &sample["fit"]));
        tables.extend(self.table(
            p("ldFitTable"),
            &[(p("ldLogLikelihood"), "sig6"), (p("ldAic"), "sig6"), (p("ldAd"), "sig6"), (p("ldCorrelation"), "fixed4")],
            |_, sample| {
                let fit = &sample["fit"];
                if !fit.is_object() {
                    return Vec::new();
                }
                vec![["logLikelihood", "aic", "andersonDarling", "correlation"].iter().map(|key| fit[*key].clone()).collect()]
            },
        ));
        let rows: Vec<Vec<Value>> = list(&self.value["tests"])
            .map(|t| {
                vec![
                    p(&format!("ldEqual_{}", t["test"].as_str().unwrap_or("both"))),
                    t["chiSquare"].clone(),
                    t["df"].clone(),
                    t["p"].clone(),
                ]
            })
            .collect();
        if !rows.is_empty() {
            let columns = [(p("ldTest"), "text"), (p("ldChiSquare"), "sig6"), (p("ldDf"), "count"), (p("ldP"), "p")];
            tables.push(table(p("ldTests"), &columns, rows));
        }
        let pairs: Vec<&Value> = list(&self.value["comparisons"]).collect();
        if let (Some(names), false) = (&self.names, pairs.is_empty()) {
            let log = scale_of(family).1;
            let spread = pairs.iter().any(|pair| pair["spread"].is_object());
            let interval = self.interval();
            let mut columns = vec![(p("ldPair"), "text"), (p(if log { "ldRatioMedian" } else { "ldGapMedian" }), "sig6"), interval.clone()];
            if spread {
                columns.extend([(p("ldRatioSpread"), "sig6"), interval]);
            }
            let rows = pairs
                .iter()
                .map(|pair| {
                    let name = |key: &str| names[pair[key].as_u64().unwrap_or(0) as usize].clone();
                    let mut row = vec![
                        m(if log { "ldOver" } else { "ldLess" }, &[("a", name("a")), ("b", name("b"))]),
                        pair["median"]["estimate"].clone(),
                        ends(&pair["median"]),
                    ];
                    if spread {
                        row.extend([pair["spread"]["estimate"].clone(), ends(&pair["spread"])]);
                    }
                    row
                })
                .collect();
            tables.push(table(m("ldPairs", &[("level", self.level.clone())]), &columns, rows));
        }

        let limits = self.samples.len() <= 2;
        let mut lives = Vec::new();
        if !fits.is_empty() {
            let series = self
                .samples
                .iter()
                .enumerate()
                .map(|(i, s)| {
                    let line = if s["fit"].is_object() {
                        curve_line(&s["fit"]["curve"], "survival", "lower", "upper", 100.0, limits)
                    } else {
                        Value::Null
                    };
                    self.staircase(i, &s["steps"], line)
                })
                .collect();
            lives.push(self.life(p("ldSurvivalTitle"), "ldSurvivalKey", vec![self.panel(Value::Null, "ldAlive", "percent", series)]));
            let series = fits.iter().map(|(i, fit)| plotted(fit, self.series_name(*i), *i, limits)).collect();
            lives.push(self.life(
                m("ldProbabilityTitle", &[("family", family_words)]),
                "ldProbabilityKey",
                vec![self.probability_panel(Value::Null, family, series)],
            ));
            let series = fits
                .iter()
                .map(|(i, fit)| {
                    let mut line = curve_line(&fit["curve"], "hazard", "hazardLower", "hazardUpper", 1.0, limits);
                    // At time 0 the hazard is 0, its limits too, and they jump at once.
                    for key in ["lower", "upper"] {
                        if let Some(first) = line[key].get_mut(0) {
                            *first = Value::Null;
                        }
                    }
                    json!({ "name": self.series_name(*i), "color": i, "points": [], "steps": [], "running": [], "line": line })
                })
                .collect();
            lives.push(self.life(p("ldHazardTitle"), "ldHazardKey", vec![self.panel(Value::Null, "ldHazard", "linear", series)]));
        }
        // The promises of the samples that have no fit.
        let promised: Vec<Value> = self
            .samples
            .iter()
            .enumerate()
            .filter(|(_, s)| !s["fit"].is_object() && s["promise"].is_object())
            .map(|(i, s)| self.staircase(i, &s["steps"], curve_line(&s["promise"]["curve"], "survival", "", "", 100.0, false)))
            .collect();
        if !promised.is_empty() {
            lives.push(self.life(p("ldLeastTitle"), "ldLeastKey", vec![self.panel(Value::Null, "ldAliveLeast", "percent", promised)]));
        }
        (tables, lives)
    }

    fn compare(&self) -> (Vec<Value>, Vec<Value>) {
        let named = |sample: &Value, k: usize, fit: &Value| {
            let name = family_name(fit["family"].as_str().unwrap_or(""));
            if sample["best"].as_u64() == Some(k as u64) { m("ldBest", &[("family", name)]) } else { name }
        };
        let mut tables: Vec<Value> = self.tested().into_iter().collect();
        tables.extend(self.table(
            p("ldFits"),
            &[
                (p("ldDistribution"), "text"),
                (p("ldLogLikelihood"), "sig6"),
                (p("ldAic"), "sig6"),
                (p("ldAd"), "sig6"),
                (p("ldCorrelation"), "fixed4"),
            ],
            |_, sample| {
                list(&sample["fits"])
                    .enumerate()
                    .map(|(k, fit)| {
                        let name = match fit["refused"].as_str() {
                            Some(code) => m("plainLdOf", &[("sample", named(sample, k, fit)), ("text", why(code))]),
                            None => named(sample, k, fit),
                        };
                        let mut row = vec![name];
                        row.extend(["logLikelihood", "aic", "andersonDarling", "correlation"].iter().map(|key| fit[*key].clone()));
                        row
                    })
                    .collect()
            },
        ));
        let interval = self.interval();
        tables.extend(self.table(
            m("ldLivesEach", &[("name", self.name.clone()), ("level", self.level.clone())]),
            &[
                (p("ldDistribution"), "text"),
                (p("ldB1"), "sig6"),
                interval.clone(),
                (p("ldB10"), "sig6"),
                interval.clone(),
                (p("ldMedian"), "sig6"),
                interval.clone(),
                (p("ldMean"), "sig6"),
                interval,
            ],
            |_, sample| {
                list(&sample["fits"])
                    .enumerate()
                    .filter(|(_, fit)| fit["b10"].is_object())
                    .map(|(k, fit)| {
                        let mut row = vec![named(sample, k, fit)];
                        for key in ["b1", "b10", "median", "mean"] {
                            row.extend([fit[key]["estimate"].clone(), ends(&fit[key])]);
                        }
                        row
                    })
                    .collect()
            },
        ));
        tables.extend(self.table(
            p("ldParametersEach"),
            &[
                (p("ldDistribution"), "text"),
                (p("ldParameter"), "text"),
                (p("ldEstimate"), "sig6"),
                (p("ldError"), "sig6"),
                self.interval(),
            ],
            |_, sample| {
                list(&sample["fits"])
                    .flat_map(|fit| {
                        parameter_rows(fit).into_iter().map(|mut row| {
                            row.insert(0, family_name(fit["family"].as_str().unwrap_or("")));
                            row
                        })
                    })
                    .collect()
            },
        ));
        let count = self.samples.first().map_or(0, |s| list(&s["fits"]).count());
        let limits = !self.several();
        let panels: Vec<Value> = (0..count)
            .filter_map(|k| {
                let id = self.samples[0]["fits"][k]["family"].as_str()?;
                let series: Vec<Value> = self
                    .samples
                    .iter()
                    .enumerate()
                    .filter(|(_, s)| s["fits"][k]["points"].is_object())
                    .map(|(i, s)| plotted(&s["fits"][k], self.series_name(i), i, limits))
                    .collect();
                (!series.is_empty()).then(|| self.probability_panel(family_name(id), id, series))
            })
            .collect();
        let lives = if panels.is_empty() { Vec::new() } else { vec![self.life(p("ldProbabilityTitles"), "ldProbabilityKey", panels)] };
        (tables, lives)
    }

    fn survival(&self) -> (Vec<Value>, Vec<Value>) {
        let mut tables: Vec<Value> = self.tested().into_iter().collect();
        tables.extend(self.table(
            m("ldNoCurve", &[("name", self.name.clone())]),
            &[(p("ldMeasure"), "text"), (p("ldEstimate"), "sig6"), (p("ldError"), "sig6"), self.interval()],
            |_, sample| {
                if !sample["steps"].is_array() {
                    return Vec::new();
                }
                let none = || json!([null, null]);
                let mut rows: Vec<Vec<Value>> = [("ldQ1", "q1"), ("ldMedian", "median"), ("ldQ3", "q3")]
                    .iter()
                    .map(|(key, of)| vec![p(key), sample[*of].clone(), Value::Null, none()])
                    .collect();
                let mean = &sample["mean"];
                if mean.is_object() {
                    let name = match mean["limited"].as_f64() {
                        Some(time) => m("ldMeanLimited", &[("time", num("sig6", time))]),
                        None => p("ldMean"),
                    };
                    rows.push(vec![name, mean["estimate"].clone(), mean["se"].clone(), ends(mean)]);
                }
                rows
            },
        ));
        tables.extend(self.table(
            m("ldAtTimes", &[("level", self.level.clone())]),
            &[(p("ldTime"), "number"), (p("ldAlive"), "sig5"), (self.interval().0, "interval:sig5")],
            |_, sample| {
                let rows = list(&sample["survival"]);
                rows.map(|r| vec![r["time"].clone(), percent(&r["survival"]["estimate"]), percent_ends(&r["survival"])]).collect()
            },
        ));
        let rows: Vec<Vec<Value>> = list(&self.value["tests"])
            .map(|t| {
                let name = p(if t["test"] == json!("wilcoxon") { "ldWilcoxon" } else { "ldLogRank" });
                vec![name, t["chiSquare"].clone(), t["df"].clone(), t["p"].clone()]
            })
            .collect();
        if let (Some(names), Some(test), false) = (&self.names, self.value["tests"].get(0), rows.is_empty()) {
            let columns = [(p("ldTest"), "text"), (p("ldChiSquare"), "sig6"), (p("ldDf"), "count"), (p("ldP"), "p")];
            tables.push(table(p("ldTests"), &columns, rows));
            let rows = names
                .iter()
                .enumerate()
                .map(|(i, name)| vec![name.clone(), test["observed"][i].clone(), test["expected"][i].clone()])
                .collect();
            let columns = [(p("ldSample"), "text"), (p("ldObservedCount"), "count"), (p("ldExpectedCount"), "sig6")];
            tables.push(table(p("ldObserved"), &columns, rows));
        }
        tables.extend(self.table(p("ldPercentiles"), &[(p("ldPercent"), "number"), (p("ldTime"), "sig6")], |_, sample| {
            list(&sample["percentiles"]).map(|r| vec![r["percent"].clone(), r["time"].clone()]).collect()
        }));
        // The staircase, step by step.
        let all: usize = self.samples.iter().map(|s| list(&s["steps"]).count()).sum();
        let most = MOST_ROWS / self.samples.len().max(1);
        let shown: usize = self.samples.iter().map(|s| list(&s["steps"]).count().min(most)).sum();
        let caption = if shown < all {
            let values = [("level", self.level.clone()), ("shown", num("count", shown as f64)), ("all", num("count", all as f64))];
            m("ldKmTableSome", &values)
        } else {
            m("ldKmTable", &[("level", self.level.clone())])
        };
        tables.extend(self.table(
            caption,
            &[
                (p("ldTime"), "sig6"),
                (p("ldAtRisk"), "count"),
                (p("ldFailedThen"), "count"),
                (p("ldAlive"), "sig5"),
                (p("ldError"), "sig4"),
                (self.interval().0, "interval:sig5"),
            ],
            |_, sample| {
                thinned(&list(&sample["steps"]).collect::<Vec<_>>(), most)
                    .into_iter()
                    .map(|s| {
                        vec![
                            s["time"].clone(),
                            s["atRisk"].clone(),
                            s["failed"].clone(),
                            percent(&s["survival"]),
                            percent(&s["se"]),
                            percent_ends(s),
                        ]
                    })
                    .collect()
            },
        ));
        tables.extend(self.table(
            m("ldTable", &[("level", self.level.clone())]),
            &[
                (p("ldFrom"), "sig6"),
                (p("ldTo"), "sig6"),
                (p("ldEntered"), "count"),
                (p("ldFailed"), "sig6"),
                (p("ldRemoved"), "count"),
                (p("ldChance"), "sig5"),
                (p("ldAliveEnd"), "sig5"),
                (self.interval().0, "interval:sig5"),
                (p("ldHazard"), "sig5"),
            ],
            |_, sample| {
                list(&sample["table"])
                    .map(|r| {
                        vec![
                            r["start"].clone(),
                            r["end"].clone(),
                            r["entered"].clone(),
                            r["failed"].clone(),
                            r["removed"].clone(),
                            percent(&r["chance"]),
                            percent(&r["survival"]["estimate"]),
                            percent_ends(&r["survival"]),
                            r["hazard"].clone(),
                        ]
                    })
                    .collect()
            },
        ));
        tables.extend(self.table(
            m("ldMasses", &[("level", self.level.clone())]),
            &[
                (p("ldFrom"), "sig6"),
                (p("ldTo"), "sig6"),
                (p("ldMass"), "sig5"),
                (p("ldError"), "sig4"),
                (self.interval().0, "interval:sig5"),
                (p("ldAliveAfter"), "sig5"),
            ],
            |_, sample| {
                list(&sample["masses"])
                    .map(|r| {
                        vec![
                            r["start"].clone(),
                            r["end"].clone(),
                            percent(&r["chance"]),
                            percent(&r["se"]),
                            percent_ends(r),
                            percent(&r["survival"]),
                        ]
                    })
                    .collect()
            },
        ));

        // The graph: each sample's staircase, with its limits when there are one or two.
        let limits = self.samples.len() <= 2;
        let series = self
            .samples
            .iter()
            .enumerate()
            .map(|(i, sample)| {
                let (mut steps, mut limit): (Vec<Value>, [Vec<Value>; 3]) = (Vec::new(), Default::default());
                let mut before = (json!(100.0), json!(100.0));
                let mut step = |time: &Value, point: &Value, survival: &Value, first: bool| {
                    steps.push(json!([time, percent(survival)]));
                    let now = (percent(&point["lower"]), percent(&point["upper"]));
                    for (lower, upper) in if first { vec![now.clone()] } else { vec![before.clone(), now.clone()] } {
                        limit[0].push(time.clone());
                        limit[1].push(lower);
                        limit[2].push(upper);
                    }
                    before = now;
                };
                let mut running = Vec::new();
                if let Some(rows) = sample["steps"].as_array() {
                    let kept = thinned(&rows.iter().collect::<Vec<_>>(), MOST_MARKS);
                    kept.into_iter().for_each(|s| step(&s["time"], s, &s["survival"], false));
                    running = thinned(&numbers(&sample["running"]), MOST_MARKS);
                } else if sample["table"].is_array() {
                    list(&sample["table"])
                        .filter(|r| r["end"].is_number())
                        .for_each(|r| step(&r["end"], &r["survival"], &r["survival"]["estimate"], false));
                } else {
                    list(&sample["masses"])
                        .filter(|r| r["end"].is_number())
                        .for_each(|r| step(&r["end"], &Value::Null, &r["survival"], true));
                }
                // The limits run on with the staircase, to the last unit taken off running.
                if let Some(last) = running.iter().copied().reduce(f64::max)
                    && limit[0].last().and_then(Value::as_f64).is_some_and(|time| time < last)
                {
                    limit[0].push(json!(last));
                    limit[1].push(before.0);
                    limit[2].push(before.1);
                }
                let [at, lower, upper] = limit;
                let line = if limits && lower.iter().any(Value::is_number) {
                    let value = vec![Value::Null; at.len()];
                    json!({ "at": at, "value": value, "lower": lower, "upper": upper })
                } else {
                    Value::Null
                };
                json!({ "name": self.series_name(i), "color": i, "points": [], "steps": steps, "running": running, "line": line })
            })
            .collect();
        let panel = self.panel(Value::Null, "ldAlive", "percent", series);
        (tables, vec![self.life(p("ldSurvivalTitle"), "ldStairsKey", vec![panel])])
    }

    fn modes(&self, family: &str, modes: &[Value]) -> (Vec<Value>, Vec<Value>) {
        let mode = |entry: &Value| entry["mode"].as_u64().and_then(|k| modes.get(k as usize)).cloned().unwrap_or(Value::Null);
        let failing = |sample: &'_ Value| -> Vec<Value> {
            list(&sample["modes"]).filter(|w| w["failed"].as_f64().unwrap_or(0.0) > 0.0).cloned().collect()
        };
        let mut tables: Vec<Value> = self.tested().into_iter().collect();
        tables.extend(self.table(
            p("ldWays"),
            &[(p("ldWay"), "text"), (p("ldFailed"), "count"), (p("ldAd"), "sig6"), (p("ldCorrelation"), "fixed4")],
            |_, sample| {
                failing(sample)
                    .iter()
                    .map(|w| {
                        let name = match w["refused"].as_str() {
                            Some(code) => m("plainLdOf", &[("sample", mode(w)), ("text", why(code))]),
                            None => mode(w),
                        };
                        vec![name, w["failed"].clone(), w["fit"]["andersonDarling"].clone(), w["fit"]["correlation"].clone()]
                    })
                    .collect()
            },
        ));
        /// Everything together, each way alone and all but each way.
        fn cases<'b>(sample: &'b Value, mode: &dyn Fn(&Value) -> Value) -> Vec<(Value, &'b Value)> {
            let mut out = Vec::new();
            if sample["system"].is_object() {
                out.push((p("ldAllWays"), &sample["system"]));
            }
            for w in list(&sample["modes"]).filter(|w| w["fit"].is_object()) {
                out.push((m("ldOnlyWay", &[("mode", mode(w))]), &w["fit"]));
            }
            for w in list(&sample["without"]) {
                out.push((m("ldWithoutWay", &[("mode", mode(w))]), w));
            }
            out
        }
        let interval = self.interval();
        tables.extend(self.table(
            m("ldWaysLives", &[("name", self.name.clone()), ("level", self.level.clone())]),
            &[
                (p("ldCase"), "text"),
                (p("ldB10"), "sig6"),
                interval.clone(),
                (p("ldMedian"), "sig6"),
                interval.clone(),
                (p("ldMean"), "sig6"),
                interval,
            ],
            |_, sample| {
                cases(sample, &mode)
                    .into_iter()
                    .map(|(name, case)| {
                        let mut row = vec![name];
                        for key in ["b10", "median", "mean"] {
                            row.extend([case[key]["estimate"].clone(), ends(&case[key])]);
                        }
                        row
                    })
                    .collect()
            },
        ));
        tables.extend(self.at_times(|sample| cases(sample, &mode).into_iter().map(|(name, case)| (Some(name), case)).collect()));
        tables.extend(self.table(
            m("ldParameters", &[("family", family_name(family))]),
            &[(p("ldWay"), "text"), (p("ldParameter"), "text"), (p("ldEstimate"), "sig6"), (p("ldError"), "sig6"), self.interval()],
            |_, sample| {
                failing(sample)
                    .iter()
                    .flat_map(|w| {
                        parameter_rows(&w["fit"]).into_iter().map(|mut row| {
                            row.insert(0, mode(w));
                            row
                        })
                    })
                    .collect()
            },
        ));
        tables.extend(self.percentiles(|sample| &sample["system"]));

        let alone = !self.several();
        let title = |i: usize| self.names.as_ref().map_or(Value::Null, |names| names[i].clone());
        let mut survival = Vec::new();
        let mut plots = Vec::new();
        for (i, sample) in self.samples.iter().enumerate() {
            let line = |curve: &Value, limits: bool| curve_line(curve, "survival", "lower", "upper", 100.0, limits);
            if sample["system"].is_object() {
                let mut all = self.staircase(0, &sample["steps"], line(&sample["system"]["curve"], alone));
                all["name"] = p("ldSystemLine");
                let mut series = vec![all];
                for w in list(&sample["without"]) {
                    let color = 1 + w["mode"].as_u64().unwrap_or(0);
                    let name = m("ldWithoutWay", &[("mode", mode(w))]);
                    series.push(
                        json!({ "name": name, "color": color, "points": [], "steps": [], "running": [], "line": line(&w["curve"], false) }),
                    );
                }
                survival.push(self.panel(title(i), "ldAlive", "percent", series));
            }
            let series: Vec<Value> = list(&sample["modes"])
                .filter(|w| w["fit"].is_object())
                .map(|w| plotted(&w["fit"], mode(w), 1 + w["mode"].as_u64().unwrap_or(0) as usize, false))
                .collect();
            if !series.is_empty() {
                plots.push(self.probability_panel(title(i), family, series));
            }
        }
        let mut lives = Vec::new();
        if !survival.is_empty() {
            lives.push(self.life(p("ldSurvivalTitle"), "ldWaysKey", survival));
        }
        if !plots.is_empty() {
            lives.push(self.life(m("ldProbabilityWays", &[("family", family_name(family))]), "ldProbabilityKey", plots));
        }
        (tables, lives)
    }
}

/// The distribution analysis' result, from the engine's output and the builder's meta.
pub fn read_life_distribution(meta: &statlab_data::json::Js, value: Option<&statlab_data::json::Js>) -> Option<statlab_data::json::Js> {
    let meta = statlab_data::json::to_serde(meta);
    let value = statlab_data::json::to_serde(value?);
    let samples: Vec<&Value> = value["samples"].as_array()?.iter().collect();
    let named = meta["samples"].as_array()?;
    if samples.is_empty() || samples.len() != named.len() || !samples.iter().all(|s| s["counts"]["units"].is_number()) {
        return None;
    }
    let names: Vec<Value> = named.iter().map(|name| text(name.as_str().unwrap_or(""))).collect();
    let reader = Reader {
        value: &value,
        names: (samples.len() > 1).then_some(names),
        samples,
        level: num("percent", value["confidence"].as_f64()?),
        name: text(meta["name"].as_str().unwrap_or("")),
    };
    let family = meta["distribution"].as_str().unwrap_or("weibull");
    let analysis = value["analysis"].as_str()?;
    let (tables, lives) = match analysis {
        "fit" => reader.fit(family),
        "compare" => reader.compare(),
        "survival" => reader.survival(),
        "modes" => reader.modes(family, &list(&meta["modes"]).map(|mode| text(mode.as_str().unwrap_or(""))).collect::<Vec<_>>()),
        _ => return None,
    };
    let (plain, details) = life_story(&meta, &value);
    let mut terms = vec![("ldTermCensored", "glossaryLdCensored")];
    if analysis == "survival" {
        terms.extend([("ldTermKm", "glossaryLdKm"), ("ldTermRank", "glossaryLdRank")]);
    } else {
        terms.extend([("ldTermB10", "glossaryLdB10"), ("ldTermHazard", "glossaryLdHazard")]);
        if family.starts_with("weibull") || analysis == "compare" {
            terms.extend([("ldTermShape", "glossaryLdShape"), ("ldTermScale", "glossaryLdScale")]);
        }
        terms.push(if analysis == "modes" { ("ldTermRisks", "glossaryLdRisks") } else { ("ldTermAic", "glossaryLdAic") });
    }
    let result = json!({
        "kind": "test",
        "command": "stat.reliability.distribution",
        "plain": plain,
        "details": details,
        "decimals": meta["decimals"].as_u64().unwrap_or(2),
        "tables": tables,
        "lives": lives,
        "readings": life_readings(&meta, &value),
        "glossary": glossary(&terms),
    });
    let result = statlab_data::json::from_serde(&result);
    statlab_data::results::test::is_test_result(Some(&result)).then_some(result)
}
