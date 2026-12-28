//! Stat › Quality Tools › Gage study › Gage R&R (crossed) (P3b), Gage R&R (nested) and the gage run
//! chart (P3c), Gage linearity and bias and the Type 1 gage study (P3d), and the Attribute gage
//! study and Attribute agreement analysis (P3e), and EMP crossed (P3f) in the app, run in the engine's worker, with the numbers worked out by hand.

use serde_json::json;

use super::{Name, Site, Test, cell, finished_entry, last_call, mx, open_dialog, press_button, type_into};
use crate::Result;

pub const TESTS: &[Test] = &[
    ("gage R&R (crossed): three parts by two inspectors, both methods", crossed_runs),
    ("gage R&R (nested): two parts for each of two testers", nested_run),
    ("gage run chart: three parts by two inspectors", run_chart),
    ("gage linearity and bias: three references read twice", linearity_run),
    ("type 1 gage study: ten readings against limits", type1_run),
    ("attribute gage study: each check's answer for eight shafts", attribute_run),
    ("attribute agreement analysis: three inspectors rate ten covers twice", agreement_run),
    ("EMP crossed: three parts by two inspectors", emp_run),
];

fn crossed_runs(site: &Site) -> Result<()> {
    // Three parts about 10, 12 and 14, inspector B reading 0.2 above A, each pair of trials 0.2 apart.
    let mut page = site.open(mx().worksheet(json!([
        { "name": "Part", "type": "numeric", "values": [1, 1, 1, 1, 2, 2, 2, 2, 3, 3, 3, 3] },
        { "name": "Inspector", "type": "text", "values": ["A", "A", "B", "B", "A", "A", "B", "B", "A", "A", "B", "B"] },
        { "name": "Reading", "type": "numeric", "values": [9.9, 10.1, 10.1, 10.3, 11.9, 12.1, 12.1, 12.3, 13.9, 14.1, 14.1, 14.3] },
    ])))?;
    page.wait_eq("1".to_owned(), |page| cell(page, 0, 0))?;
    let path = ["Stat", "Quality Tools", "Gage study", "Gage R&R (crossed)"];
    let dialog = open_dialog(&mut page, &path, "Gage R&R (crossed)")?;
    let ok = page.find(Some(dialog), "button", Name::Is("OK"))?;
    // The readings first: a column chosen there is left out of the parts' and operators' lists.
    let measurement = page.find(Some(dialog), "combobox", Name::Is("Measurement data"))?;
    page.select(measurement, "2")?;
    let part = page.find(Some(dialog), "combobox", Name::Is("Parts"))?;
    page.select(part, "0")?;
    let operator = page.find(Some(dialog), "combobox", Name::Is("Operators (optional)"))?;
    page.select(operator, "1")?;
    // Limits and a tolerance together are refused.
    type_into(&mut page, dialog, "Lower specification limit", "11")?;
    type_into(&mut page, dialog, "Upper specification limit", "13")?;
    let tolerance = type_into(&mut page, dialog, "Or the tolerance's width (upper minus lower)", "2")?;
    page.wait_for("the message", |page| Ok(page.text(dialog)?.contains("Give the limits or the tolerance's width, not both.")))?;
    assert_eq!(page.prop(ok, "disabled")?, true);
    page.fill(tolerance, "")?;
    page.wait_eq(json!(false), |page| page.prop(ok, "disabled"))?;
    press_button(&mut page, Some(dialog), "OK")?;
    let entry = finished_entry(&mut page)?;
    let call = last_call(&mut page)?;
    assert_eq!(call["command"], "stat.quality.gage.crossed");
    assert_eq!(call["input"]["method"], "anova");
    assert_eq!(call["input"]["lower"], json!(11));
    assert_eq!(call["input"]["upper"], json!(13));
    assert_eq!(call["input"]["cells"], json!([[[9.9, 10.1], [10.1, 10.3]], [[11.9, 12.1], [12.1, 12.3]], [[13.9, 14.1], [14.1, 14.3]]]));
    // Each cell's two trials are 0.2 apart: repeatability's SS 6·0.02 = 0.12 on 6 DF. The parts'
    // means 10.1, 12.1 and 14.1 give SS 4·8 = 32, the inspectors' 12 and 12.2 SS 6·0.02 = 0.12, and
    // the interaction none, so its p-value is 1 and it joins the error: MS 0.24/8 = 0.015. Inspector
    // (0.12 − 0.015)/6 = 0.0175, part (16 − 0.015)/4 = 3.99625, gage 0.0325 of 4.02875: %Study Var
    // √(0.0325/4.02875) = 8.98%, and ndc ⌊1.41·√3.99625/√0.0325⌋ = ⌊15.6⌋ = 15. %Tolerance:
    // 6·√0.0325 = 1.08167 over 13 − 11 = 2, 54.08%.
    let text = page.text(entry)?;
    for expected in ["Inspector", "0.015", "3.99625", "8.98", "54.08", "15"] {
        assert!(text.contains(expected), "{expected} in {text}");
    }

    // The Xbar and R method, from the ranges.
    let dialog = open_dialog(&mut page, &path, "Gage R&R (crossed)")?;
    // The readings first: a column chosen there is left out of the parts' and operators' lists.
    let measurement = page.find(Some(dialog), "combobox", Name::Is("Measurement data"))?;
    page.select(measurement, "2")?;
    let part = page.find(Some(dialog), "combobox", Name::Is("Parts"))?;
    page.select(part, "0")?;
    let operator = page.find(Some(dialog), "combobox", Name::Is("Operators (optional)"))?;
    page.select(operator, "1")?;
    let xbar_r = page.find(Some(dialog), "radio", Name::Is("Xbar and R (from the ranges)"))?;
    page.click(xbar_r)?;
    press_button(&mut page, Some(dialog), "OK")?;
    finished_entry(&mut page)?;
    let call = last_call(&mut page)?;
    assert_eq!(call["input"]["method"], "xbarR");
    page.no_errors()
}

fn nested_run(site: &Site) -> Result<()> {
    // Tester A pulls parts 1 and 2, tester B parts 3 and 4, two pieces each, 0.2 apart.
    let mut page = site.open(mx().worksheet(json!([
        { "name": "Tester", "type": "text", "values": ["A", "A", "A", "A", "B", "B", "B", "B"] },
        { "name": "Part", "type": "numeric", "values": [1, 1, 2, 2, 3, 3, 4, 4] },
        { "name": "Pull", "type": "numeric", "values": [10.0, 10.2, 12.0, 12.2, 10.2, 10.4, 12.2, 12.4] },
    ])))?;
    page.wait_eq("A".to_owned(), |page| cell(page, 0, 0))?;
    let path = ["Stat", "Quality Tools", "Gage study", "Gage R&R (nested)"];
    let dialog = open_dialog(&mut page, &path, "Gage R&R (nested)")?;
    let ok = page.find(Some(dialog), "button", Name::Is("OK"))?;
    // The readings first: a column chosen there is left out of the parts' and operators' lists.
    let measurement = page.find(Some(dialog), "combobox", Name::Is("Measurement data"))?;
    page.select(measurement, "2")?;
    let part = page.find(Some(dialog), "combobox", Name::Is("Parts"))?;
    page.select(part, "1")?;
    // A nested study needs its operators: OK waits for them.
    assert_eq!(page.prop(ok, "disabled")?, true);
    let operator = page.find(Some(dialog), "combobox", Name::Is("Operators"))?;
    page.select(operator, "0")?;
    page.wait_eq(json!(false), |page| page.prop(ok, "disabled"))?;
    // No method to choose: the nested study is fitted by ANOVA only.
    assert!(!page.text(dialog)?.contains("Xbar and R"));
    type_into(&mut page, dialog, "Or the tolerance's width (upper minus lower)", "4")?;
    press_button(&mut page, Some(dialog), "OK")?;
    let entry = finished_entry(&mut page)?;
    let call = last_call(&mut page)?;
    assert_eq!(call["command"], "stat.quality.gage.nested");
    assert_eq!(call["input"]["cells"], json!([[[10, 10.2], [12, 12.2]], [[10.2, 10.4], [12.2, 12.4]]]));
    assert_eq!(call["input"]["tolerance"], json!(4));
    assert!(call["input"].get("method").is_none());
    // The testers' means 11.1 and 11.3 about 11.2 give SS 2·2·0.02 = 0.08 on 1 DF; the parts about
    // their tester's mean, 2·4·1 = 8 on 2 DF, MS 4; each pair 0.2 apart, SS 4·0.02 = 0.08 on 4 DF,
    // MS 0.02. Parts within testers: F = 4/0.02 = 200. Reproducibility (0.08 − 4)/4 < 0 is 0; part
    // (4 − 0.02)/2 = 1.99, gage 0.02 of 2.01: %Study Var √(0.02/2.01) = 9.98%, %Tolerance
    // 6·√0.02/4 = 21.21%, and ndc ⌊1.41·√1.99/√0.02⌋ = ⌊14.06⌋ = 14.
    let text = page.text(entry)?;
    for expected in ["Part (Tester)", "200", "1.99", "9.98", "21.21", "14"] {
        assert!(text.contains(expected), "{expected} in {text}");
    }
    page.no_errors()
}

fn run_chart(site: &Site) -> Result<()> {
    // Three parts about 10, 12 and 14, inspector B reading 0.2 above A, each pair of trials 0.2 apart.
    let mut page = site.open(mx().worksheet(json!([
        { "name": "Part", "type": "numeric", "values": [1, 1, 1, 1, 2, 2, 2, 2, 3, 3, 3, 3] },
        { "name": "Inspector", "type": "text", "values": ["A", "A", "B", "B", "A", "A", "B", "B", "A", "A", "B", "B"] },
        { "name": "Reading", "type": "numeric", "values": [9.9, 10.1, 10.1, 10.3, 11.9, 12.1, 12.1, 12.3, 13.9, 14.1, 14.1, 14.3] },
    ])))?;
    page.wait_eq("1".to_owned(), |page| cell(page, 0, 0))?;
    let path = ["Stat", "Quality Tools", "Gage study", "Gage run chart"];
    let dialog = open_dialog(&mut page, &path, "Gage run chart")?;
    let ok = page.find(Some(dialog), "button", Name::Is("OK"))?;
    let measurement = page.find(Some(dialog), "combobox", Name::Is("Measurement data"))?;
    page.select(measurement, "2")?;
    // The parts are needed; the operators are not.
    assert_eq!(page.prop(ok, "disabled")?, true);
    let part = page.find(Some(dialog), "combobox", Name::Is("Parts"))?;
    page.select(part, "0")?;
    page.wait_eq(json!(false), |page| page.prop(ok, "disabled"))?;
    let operator = page.find(Some(dialog), "combobox", Name::Is("Operators (optional)"))?;
    page.select(operator, "1")?;
    press_button(&mut page, Some(dialog), "OK")?;
    let entry = finished_entry(&mut page)?;
    let call = last_call(&mut page)?;
    assert_eq!(call["command"], "stat.quality.gage.run-chart");
    assert_eq!(call["input"]["cells"], json!([[[9.9, 10.1], [10.1, 10.3]], [[11.9, 12.1], [12.1, 12.3]], [[13.9, 14.1], [14.1, 14.3]]]));
    // The parts' means 10.1, 12.1 and 14.1 about 12.1; the inspectors' 12 and 12.2; every pair of
    // trials 0.2 apart, so R̄ = 0.2 and no range passes (1 + 3·d₃/d₂)·R̄ = 3.2665·0.2 = 0.6533.
    let text = page.text(entry)?;
    for expected in ["Inspector", "10.1", "14.1", "12.2", "0.2", "0.6533"] {
        assert!(text.contains(expected), "{expected} in {text}");
    }
    page.no_errors()
}

fn linearity_run(site: &Site) -> Result<()> {
    // Three reference blocks, 2, 4 and 6, each read twice: biases 0 and 0.2, 0.1 and 0.3, 0.2 and 0.4.
    let mut page = site.open(mx().worksheet(json!([
        { "name": "Block", "type": "numeric", "values": [2, 2, 4, 4, 6, 6] },
        { "name": "Reading", "type": "numeric", "values": [2.0, 2.2, 4.1, 4.3, 6.2, 6.4] },
    ])))?;
    page.wait_eq("2".to_owned(), |page| cell(page, 0, 0))?;
    let path = ["Stat", "Quality Tools", "Gage study", "Gage linearity and bias"];
    let dialog = open_dialog(&mut page, &path, "Gage linearity and bias")?;
    let ok = page.find(Some(dialog), "button", Name::Is("OK"))?;
    // The first two numeric columns are chosen to start with.
    assert_eq!(page.prop(ok, "disabled")?, false);
    let reference = page.find(Some(dialog), "combobox", Name::Is("Reference values"))?;
    page.select(reference, "0")?;
    let readings = page.find(Some(dialog), "combobox", Name::Is("Readings"))?;
    page.select(readings, "1")?;
    // A process variation of 0 is refused.
    let variation = type_into(&mut page, dialog, "Process variation (optional)", "0")?;
    page.wait_eq(json!(true), |page| page.prop(ok, "disabled"))?;
    page.fill(variation, "10")?;
    page.wait_eq(json!(false), |page| page.prop(ok, "disabled"))?;
    // The bias tests' repeatability: the sample range by default, the standard deviation here.
    let sd = page.find(Some(dialog), "radio", Name::Is("Sample standard deviation"))?;
    page.click(sd)?;
    press_button(&mut page, Some(dialog), "OK")?;
    let entry = finished_entry(&mut page)?;
    let call = last_call(&mut page)?;
    assert_eq!(call["command"], "stat.quality.gage.linearity-bias");
    assert_eq!(call["input"]["references"], json!([2, 2, 4, 4, 6, 6]));
    assert_eq!(call["input"]["variation"], json!(10));
    assert_eq!(call["input"]["method"], json!("sd"));
    // The biases about their mean 0.2: Sxy = 0.8 over Sxx = 16 gives the slope 0.05 through 0 at
    // 0, each residual ±0.1, so s = √(0.06/4) = 0.1225. Linearity 0.05·10 = 0.5, %linearity 5, and
    // the average bias 0.2 is 2% of the process variation.
    let text = page.text(entry)?;
    for expected in ["Block", "0.05", "0.1225", "0.5", "2.0"] {
        assert!(text.contains(expected), "{expected} in {text}");
    }
    page.no_errors()
}

fn type1_run(site: &Site) -> Result<()> {
    // A 5 mm part read ten times, at 5.00, 5.01 and 5.02: mean 5.01, so a bias of 0.01.
    let mut page = site.open(mx().worksheet(json!([
        { "name": "Pin", "type": "numeric", "values": [5.01, 5.02, 5.0, 5.01, 5.02, 5.01, 5.0, 5.01, 5.02, 5.0] },
    ])))?;
    page.wait_eq("5.01".to_owned(), |page| cell(page, 0, 0))?;
    let path = ["Stat", "Quality Tools", "Gage study", "Type 1 gage study"];
    let dialog = open_dialog(&mut page, &path, "Type 1 gage study")?;
    let ok = page.find(Some(dialog), "button", Name::Is("OK"))?;
    let readings = page.find(Some(dialog), "combobox", Name::Is("Readings of the reference part"))?;
    page.select(readings, "0")?;
    type_into(&mut page, dialog, "Reference value", "5")?;
    // The tolerance is needed.
    page.wait_for("the message", |page| Ok(page.text(dialog)?.contains("Give both limits or the tolerance's width.")))?;
    assert_eq!(page.prop(ok, "disabled")?, true);
    type_into(&mut page, dialog, "Lower specification limit", "4.9")?;
    type_into(&mut page, dialog, "Upper specification limit", "5.1")?;
    type_into(&mut page, dialog, "Resolution (optional)", "0.01")?;
    page.wait_eq(json!(false), |page| page.prop(ok, "disabled"))?;
    press_button(&mut page, Some(dialog), "OK")?;
    let entry = finished_entry(&mut page)?;
    let call = last_call(&mut page)?;
    assert_eq!(call["command"], "stat.quality.gage.type-1");
    // The limits' width as written, 5.1 − 4.9 = 0.2, not 0.1999…
    assert_eq!(call["input"]["tolerance"], json!(0.2));
    assert_eq!(call["input"]["percent"], json!(20));
    // s = √(0.0006/9) = 0.008165: Cg = 0.04/(6·0.008165) = 0.82 and Cgk = (0.02 − 0.01)/(3·0.008165)
    // = 0.41, so %Var 20/0.8165 = 24.5% and 20/0.4082 = 49.0%; the resolution is 5% of 0.2.
    let text = page.text(entry)?;
    for expected in ["Pin", "5.01", "0.82", "0.41", "24.5", "49.0"] {
        assert!(text.contains(expected), "{expected} in {text}");
    }
    page.no_errors()
}

fn attribute_run(site: &Site) -> Result<()> {
    // The Learn article's eight shafts at a 9.980 mm lower limit, each checked 20 times: a row a check.
    let references = [9.9735, 9.975, 9.9765, 9.978, 9.9795, 9.981, 9.9825, 9.984];
    let passes = [0, 1, 3, 7, 9, 17, 19, 20];
    let (mut shafts, mut values, mut answers) = (Vec::new(), Vec::new(), Vec::new());
    for (j, (&reference, &passed)) in references.iter().zip(&passes).enumerate() {
        for check in 0..20 {
            shafts.push(json!(format!("S{}", j + 1)));
            values.push(json!(reference));
            answers.push(json!(if check < passed { "OK" } else { "NG" }));
        }
    }
    let mut page = site.open(mx().worksheet(json!([
        { "name": "Shaft", "type": "text", "values": shafts },
        { "name": "True size", "type": "numeric", "values": values },
        { "name": "Verdict", "type": "text", "values": answers },
    ])))?;
    page.wait_eq("S1".to_owned(), |page| cell(page, 0, 0))?;
    let path = ["Stat", "Quality Tools", "Gage study", "Attribute gage study"];
    let dialog = open_dialog(&mut page, &path, "Attribute gage study")?;
    let ok = page.find(Some(dialog), "button", Name::Is("OK"))?;
    let parts = page.find(Some(dialog), "combobox", Name::Is("Parts"))?;
    page.select(parts, "0")?;
    let raw = page.find(Some(dialog), "radio", Name::Is("Each check's answer, one row a check"))?;
    page.click(raw)?;
    let answers = page.find(Some(dialog), "combobox", Name::Is("Answers"))?;
    page.select(answers, "2")?;
    type_into(&mut page, dialog, "Specification limit", "9.98")?;
    // Raw answers need the one that means accepted.
    page.wait_for("the message", |page| Ok(page.text(dialog)?.contains("Enter the answer that means accepted.")))?;
    assert_eq!(page.prop(ok, "disabled")?, true);
    type_into(&mut page, dialog, "Answer that means accepted", "ok")?;
    page.wait_eq(json!(false), |page| page.prop(ok, "disabled"))?;
    press_button(&mut page, Some(dialog), "OK")?;
    let entry = finished_entry(&mut page)?;
    let call = last_call(&mut page)?;
    assert_eq!(call["command"], "stat.quality.gage.attribute");
    assert_eq!(call["input"]["accepted"], json!(passes));
    assert_eq!(call["input"]["trials"], json!(vec![20; 8]));
    assert_eq!(call["input"]["side"], "lower");
    // The line through the six shafts accepted some of the time and the nearest never and always
    // accepted, z = −3777.58 + 378.558·x, crosses 0 at 9.97888 mm: a bias of 9.98 − 9.97888, and the
    // manual's t = 31.3·|bias|/repeatability = 2.792.
    let text = page.text(entry)?;
    for expected in ["Shaft", "S8", "9.97888", "378.558", "2.792", "AIAG"] {
        assert!(text.contains(expected), "{expected} in {text}");
    }
    page.no_errors()
}

fn agreement_run(site: &Site) -> Result<()> {
    // The Learn article's ten covers, rated twice by inspectors A, B and C, with the standard.
    let standard = "PFPPFPFPPF";
    let trials = [("A", ["PFPPFPFPPF", "PFPPFPFFPF"]), ("B", ["PFPPFPFPPF", "PFFPPPFPPF"]), ("C", ["PFPPPPFPPF", "PFPPPPFPPF"])];
    let (mut covers, mut inspectors, mut ratings, mut standards) = (Vec::new(), Vec::new(), Vec::new(), Vec::new());
    for (inspector, tries) in trials {
        for ratings_of in tries {
            for (cover, (rating, known)) in ratings_of.chars().zip(standard.chars()).enumerate() {
                covers.push(json!(cover + 1));
                inspectors.push(json!(inspector));
                ratings.push(json!(rating.to_string()));
                standards.push(json!(known.to_string()));
            }
        }
    }
    let mut page = site.open(mx().worksheet(json!([
        { "name": "Cover", "type": "numeric", "values": covers },
        { "name": "Inspector", "type": "text", "values": inspectors },
        { "name": "Rating", "type": "text", "values": ratings },
        { "name": "Standard", "type": "text", "values": standards },
    ])))?;
    page.wait_eq("1".to_owned(), |page| cell(page, 0, 0))?;
    let path = ["Stat", "Quality Tools", "Attribute agreement analysis"];
    let dialog = open_dialog(&mut page, &path, "Attribute agreement analysis")?;
    let ok = page.find(Some(dialog), "button", Name::Is("OK"))?;
    assert_eq!(page.prop(ok, "disabled")?, true);
    for (label, column) in [("Ratings", "2"), ("Samples", "0"), ("Appraisers", "1"), ("Known standard (optional)", "3")] {
        let select = page.find(Some(dialog), "combobox", Name::Is(label))?;
        page.select(select, column)?;
    }
    page.wait_eq(json!(false), |page| page.prop(ok, "disabled"))?;
    press_button(&mut page, Some(dialog), "OK")?;
    let entry = finished_entry(&mut page)?;
    let call = last_call(&mut page)?;
    assert_eq!(call["command"], "stat.quality.attribute-agreement");
    assert_eq!(call["input"]["categories"], 2);
    assert_eq!(call["input"]["ratings"].as_array().map(Vec::len), Some(3));
    // Between appraisers 7 of 10 covers agree, κ = (0.87333 − 0.52722)/(1 − 0.52722) = 0.73208;
    // C agrees with themself on all ten, so its interval is one-sided: 0.05^(1/10) = 74.11%.
    let text = page.text(entry)?;
    for expected in ["Inspector", "70.00", "0.73208", "74.11", "100.00"] {
        assert!(text.contains(expected), "{expected} in {text}");
    }
    page.no_errors()
}

fn emp_run(site: &Site) -> Result<()> {
    // The crossed study's three parts about 10, 12 and 14, inspector B reading 0.2 above A.
    let mut page = site.open(mx().worksheet(json!([
        { "name": "Part", "type": "numeric", "values": [1, 1, 1, 1, 2, 2, 2, 2, 3, 3, 3, 3] },
        { "name": "Inspector", "type": "text", "values": ["A", "A", "B", "B", "A", "A", "B", "B", "A", "A", "B", "B"] },
        { "name": "Reading", "type": "numeric", "values": [9.9, 10.1, 10.1, 10.3, 11.9, 12.1, 12.1, 12.3, 13.9, 14.1, 14.1, 14.3] },
    ])))?;
    page.wait_eq("1".to_owned(), |page| cell(page, 0, 0))?;
    let path = ["Stat", "Quality Tools", "Gage study", "EMP crossed"];
    let dialog = open_dialog(&mut page, &path, "EMP crossed")?;
    let ok = page.find(Some(dialog), "button", Name::Is("OK"))?;
    let measurement = page.find(Some(dialog), "combobox", Name::Is("Measurement data"))?;
    page.select(measurement, "2")?;
    let part = page.find(Some(dialog), "combobox", Name::Is("Parts"))?;
    page.select(part, "0")?;
    // EMP needs its operators: OK waits for them.
    assert_eq!(page.prop(ok, "disabled")?, true);
    let operator = page.find(Some(dialog), "combobox", Name::Is("Operators"))?;
    page.select(operator, "1")?;
    page.wait_eq(json!(false), |page| page.prop(ok, "disabled"))?;
    // An increment of 0 is refused.
    let increment = type_into(&mut page, dialog, "Measurement increment (optional)", "0")?;
    page.wait_for("the message", |page| Ok(page.text(dialog)?.contains("Enter a number above 0.")))?;
    assert_eq!(page.prop(ok, "disabled")?, true);
    page.fill(increment, "")?;
    page.wait_eq(json!(false), |page| page.prop(ok, "disabled"))?;
    press_button(&mut page, Some(dialog), "OK")?;
    let entry = finished_entry(&mut page)?;
    let call = last_call(&mut page)?;
    assert_eq!(call["command"], "stat.quality.gage.emp");
    assert_eq!(call["input"]["method"], "anova");
    assert_eq!(call["input"]["decision"], json!(0.05));
    assert_eq!(call["input"]["increment"], json!(null));
    assert_eq!(call["input"]["cells"], json!([[[9.9, 10.1], [10.1, 10.3]], [[11.9, 12.1], [12.1, 12.3]], [[13.9, 14.1], [14.1, 14.3]]]));
    // As in the crossed study: test-retest MS 0.015, inspector 0.0175, part 3.99625. The probable
    // error 0.67449·√0.015 = 0.0826078; the intraclass correlation 3.99625/(3.99625 + 0.015) =
    // 0.996261 without the bias and 3.99625/4.02875 = 0.991933 with it, first class; the increment
    // 0.1 is between 0.22 and 2.2 probable errors, 0.0181737 and 0.181737. The inspectors' means 12
    // and 12.2 about 12.1 lie outside 12.1 ± t(0.025, 8)·√0.015·√(1/12) = 12.1 ± 0.0815.
    let text = page.text(entry)?;
    for expected in ["0.0826078", "0.996261", "0.991933", "0.0181737", "0.181737", "99.19%", "first of four classes", "B run higher"] {
        assert!(text.contains(expected), "{expected} in {text}");
    }
    page.no_errors()
}
