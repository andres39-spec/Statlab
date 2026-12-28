//! Least squares in double-double (`least_squares.rs`) held to NIST's Statistical Reference
//! Datasets for linear regression (src/analyses/references/nist/regression/, downloaded from
//! https://www.itl.nist.gov/div898/strd/lls/lls.shtml): each certified estimate, its standard
//! deviation, the residual standard deviation and R², from 500-digit arithmetic, to at least 13
//! significant digits (NIST asks a package for 6 on the lower and average sets). R² of the models
//! without a constant (NoInt1 and NoInt2) is NIST's uncentered one, 1 − SSE/Σy².

use statlab_core::double_double::Dd;
use statlab_core::least_squares::least_squares;

struct Certified {
    estimates: Vec<(f64, f64)>,
    residual_sd: f64,
    r_squared: f64,
    rows: Vec<Vec<f64>>,
}

fn read(name: &str) -> Certified {
    let path = format!("{}/../../src/analyses/references/nist/regression/{name}.dat", env!("CARGO_MANIFEST_DIR"));
    let text = std::fs::read_to_string(path).unwrap();
    let lines: Vec<&str> = text.lines().collect();
    let mut estimates = Vec::new();
    let (mut residual_sd, mut r_squared) = (f64::NAN, f64::NAN);
    for (i, line) in lines.iter().enumerate().take(59) {
        let words: Vec<&str> = line.split_whitespace().collect();
        if words.len() == 3 && words[0].starts_with('B') && words[0][1..].parse::<usize>().is_ok() {
            estimates.push((words[1].parse().unwrap(), words[2].parse().unwrap()));
        } else if words.first() == Some(&"Standard") && lines[i - 1].trim() == "Residual" {
            residual_sd = words[2].parse().unwrap();
        } else if words.first() == Some(&"R-Squared") {
            r_squared = words[1].parse().unwrap();
        }
    }
    let rows = lines[60..]
        .iter()
        .map(|line| line.split_whitespace().map(|w| w.parse::<f64>().unwrap()).collect::<Vec<_>>())
        .filter(|row| !row.is_empty())
        .collect();
    Certified { estimates, residual_sd, r_squared, rows }
}

/// Significant digits of a against b; exact agreement and two zeros count as 16.
fn digits(a: f64, b: f64) -> f64 {
    if a == b {
        return 16.0;
    }
    if b == 0.0 {
        return -a.abs().log10();
    }
    (-((a - b) / b).abs().log10()).min(16.0)
}

/// Fits the dataset: y on the powers 0 (when `constant`) to `degree` of x, or on every column.
fn check(name: &str, degree: Option<u32>, constant: bool, least: f64) {
    let data = read(name);
    let y: Vec<f64> = data.rows.iter().map(|r| r[0]).collect();
    let n = y.len();
    let mut columns: Vec<Vec<Dd>> = Vec::new();
    if constant {
        columns.push(vec![Dd::ONE; n]);
    }
    match degree {
        Some(d) => {
            for k in 1..=d {
                columns.push(data.rows.iter().map(|r| Dd::new(r[1]).powi(k)).collect());
            }
        }
        None => {
            for j in 1..data.rows[0].len() {
                columns.push(data.rows.iter().map(|r| Dd::new(r[j])).collect());
            }
        }
    }
    let fit = least_squares(&columns, &y, None);
    let p = columns.len();
    assert_eq!(fit.rank, p, "{name}: rank");
    let df = (n - p) as f64;
    let mse = fit.sse / df;
    let inverse = fit.inverse();
    let total = if constant { fit.sst } else { y.iter().map(|v| v * v).sum::<f64>() };
    let s = mse.sqrt();
    let mut worst = f64::INFINITY;
    for (j, (estimate, sd)) in data.estimates.iter().enumerate() {
        let se = (mse * inverse[j][j]).sqrt();
        worst = worst.min(digits(fit.coefficients[j], *estimate));
        if *sd == 0.0 {
            // Wampler 1 and 2 fit exactly: no standard deviation, to the arithmetic's rounding.
            assert!(se <= 1e-15 * estimate.abs().max(1.0), "{name}: B{j}'s sd {se}");
        } else {
            worst = worst.min(digits(se, *sd));
        }
    }
    if data.residual_sd == 0.0 {
        assert!(s <= 1e-15 * y.iter().fold(0.0f64, |m, v| m.max(v.abs())), "{name}: s {s}");
        assert!(digits(1.0 - fit.sse / total, 1.0) >= 15.0);
    } else {
        worst = worst.min(digits(s, data.residual_sd));
        worst = worst.min(digits(1.0 - fit.sse / total, data.r_squared));
    }
    assert!(worst >= least, "{name}: {worst:.1} digits, below {least}");
}

#[test]
fn reproduce_nist_certified_values() {
    check("Norris", Some(1), true, 13.0);
    check("Pontius", Some(2), true, 13.0);
    check("NoInt1", Some(1), false, 13.0);
    check("NoInt2", Some(1), false, 13.0);
    check("Longley", None, true, 13.0);
    check("Filip", Some(10), true, 13.0);
    check("Wampler1", Some(5), true, 13.0);
    check("Wampler2", Some(5), true, 13.0);
    check("Wampler3", Some(5), true, 13.0);
    check("Wampler4", Some(5), true, 13.0);
    check("Wampler5", Some(5), true, 13.0);
}

#[test]
fn sequential_sums_of_squares_add_up() {
    let data = read("Pontius");
    let y: Vec<f64> = data.rows.iter().map(|r| r[0]).collect();
    let columns: Vec<Vec<Dd>> = (0..3).map(|k| data.rows.iter().map(|r| Dd::new(r[1]).powi(k)).collect()).collect();
    let fit = least_squares(&columns, &y, None);
    // NIST's certified regression sum of squares: 15.6040343244198.
    let regression = fit.sequential[1] + fit.sequential[2];
    assert!(digits(regression, 15.6040343244198) >= 13.0, "{regression}");
    assert!(digits(fit.sst - fit.sse, regression) >= 13.0);
}

#[test]
fn weights_are_rows_repeated() {
    // A row of weight 2 fits as that row given twice.
    let x = [1.0, 2.0, 3.0, 5.0, 8.0];
    let y = [2.0, 2.5, 4.1, 5.0, 9.3];
    let weights = [1.0, 2.0, 1.0, 1.0, 3.0];
    let col = |v: &[f64]| v.iter().map(|&v| Dd::new(v)).collect::<Vec<_>>();
    let weighted = least_squares(&[col(&[1.0; 5]), col(&x)], &y, Some(&weights));
    let (mut xs, mut ys) = (Vec::new(), Vec::new());
    for i in 0..5 {
        for _ in 0..weights[i] as usize {
            xs.push(x[i]);
            ys.push(y[i]);
        }
    }
    let repeated = least_squares(&[col(&vec![1.0; xs.len()]), col(&xs)], &ys, None);
    for j in 0..2 {
        assert!(digits(weighted.coefficients[j], repeated.coefficients[j]) >= 15.0);
    }
    assert!(digits(weighted.sse, repeated.sse) >= 15.0);
    assert!(digits(weighted.sst, repeated.sst) >= 15.0);
    let (wi, ri) = (weighted.inverse(), repeated.inverse());
    assert!(digits(wi[1][1], ri[1][1]) >= 15.0);
}
