//! Graph › Distribution plot against the references of src/analyses/distributionPlot.python.test.ts:
//! each distribution's mean and standard deviation in closed form, densities that agree with
//! StatLab's own distribution functions, the plotted range, and the textbook areas (±1.96, the t
//! and chi-square tables of the NIST/SEMATECH e-Handbook, Poisson tails).

use statlab_core::distributions::{binomial_cdf, call, integer_cdf, integer_pdf, poisson_cdf};
use statlab_engine::distribution_plot::{
    DistributionPlotInput, DistributionPlotOutput, PlotDistribution, ShadeInput, Shaded, distribution_plot,
};

fn close(actual: f64, expected: f64, digits: i32, what: &str) {
    assert!((actual - expected).abs() <= 10f64.powi(-digits) * expected.abs().max(1.0), "{what}: {actual} vs {expected}");
}

fn run(distributions: &[(&str, &[f64])], shade: Option<(&str, &str, &[f64])>) -> DistributionPlotOutput {
    let input = DistributionPlotInput {
        distributions: distributions
            .iter()
            .map(|(name, parameters)| PlotDistribution { name: (*name).to_owned(), parameters: parameters.to_vec() })
            .collect(),
        shade: shade.map(|(by, area, values)| ShadeInput { by: by.to_owned(), area: area.to_owned(), values: values.to_vec() }),
    };
    distribution_plot(&input).unwrap()
}

fn shade(name: &str, parameters: &[f64], by: &str, area: &str, values: &[f64]) -> Shaded {
    run(&[(name, parameters)], Some((by, area, values))).shade.unwrap()
}

/// StatLab's own density and cumulative probability (statlab-core's distributions.rs, held to
/// mpmath), as the formula functions give them, and integer_pdf and integer_cdf.
fn own(name: &str, what: &str, x: f64, parameters: &[f64]) -> Option<f64> {
    if name == "integer" {
        let f = if what == "PDF" { integer_pdf } else { integer_cdf };
        return f(x, parameters[0], parameters[1]);
    }
    let function = match name {
        "normal" => "NORM",
        "lognormal" => "LOGNORM",
        "exponential" => "EXPON",
        "weibull" => "WEIBULL",
        "gamma" => "GAMMA",
        "beta" => "BETA",
        "uniform" => "UNIF",
        "t" => "T",
        "chisquare" => "CHISQ",
        "f" => "F",
        "binomial" => "BINOM",
        _ => "POISSON",
    };
    let mut args = vec![x];
    args.extend_from_slice(parameters);
    call(&format!("{function}{what}"), &args)
}

#[test]
fn draws_every_distribution_with_its_mean_and_standard_deviation() {
    let cases: [(&str, &[f64], f64, Option<f64>); 13] = [
        ("normal", &[10.0, 0.2], 10.0, Some(0.2)),
        ("lognormal", &[1.0, 0.5, 2.0], 2.0 + 1.125f64.exp(), Some(((0.25f64.exp() - 1.0) * 2.25f64.exp()).sqrt())),
        ("exponential", &[3.0, 1.0], 4.0, Some(3.0)),
        ("weibull", &[2.0, 100.0, 0.0], 100.0 * 0.886226925452758, Some(100.0 * (1.0 - std::f64::consts::FRAC_PI_4).sqrt())),
        ("gamma", &[3.0, 2.0, 0.0], 6.0, Some(12f64.sqrt())),
        ("beta", &[2.0, 5.0], 2.0 / 7.0, Some((10.0_f64 / (49.0 * 8.0)).sqrt())),
        ("uniform", &[2.0, 6.0], 4.0, Some(4.0 / 12f64.sqrt())),
        ("t", &[2.0], 0.0, None),
        ("chisquare", &[4.0], 4.0, Some(8f64.sqrt())),
        ("f", &[5.0, 10.0], 10.0 / 8.0, Some(((2.0_f64 * 100.0 * 13.0) / (5.0 * 64.0 * 6.0)).sqrt())),
        ("binomial", &[10.0, 0.3], 3.0, Some(2.1f64.sqrt())),
        ("poisson", &[4.0], 4.0, Some(2.0)),
        ("integer", &[1.0, 6.0], 3.5, Some((35.0_f64 / 12.0).sqrt())),
    ];
    for (name, parameters, mean, sd) in cases {
        let output = run(&[(name, parameters)], None);
        let curve = &output.curves[0];
        let discrete = matches!(name, "binomial" | "poisson" | "integer");
        assert_eq!(curve.discrete, discrete, "{name}");
        if discrete {
            assert!(curve.x.iter().all(|x| x.fract() == 0.0), "{name}: whole numbers");
        } else {
            assert!(curve.x.len() >= 401, "{name}: 401 points and more");
        }
        for (x, y) in curve.x.iter().zip(&curve.y) {
            match own(name, "PDF", *x, parameters) {
                Some(expected) => close(*y, expected, 9, &format!("{name} at {x}")),
                None => assert!(!y.is_finite(), "{name} at {x}: no density"),
            }
        }
        // The plotted range holds all but about 0.01% at each end (for counts, the first one plotted included).
        let first = curve.x[0] - if discrete { 1.0 } else { 0.0 };
        assert!(own(name, "CDF", first, parameters).unwrap() < 0.001, "{name}: lower end");
        assert!(own(name, "CDF", *curve.x.last().unwrap(), parameters).unwrap() > 0.999, "{name}: upper end");
        close(curve.mean, mean, 12, &format!("{name} mean"));
        match sd {
            Some(sd) => close(curve.sd, sd, 12, &format!("{name} sd")),
            None => assert!(curve.sd.is_infinite(), "{name}: infinite variance"),
        }
    }
}

#[test]
fn overlays_several_distributions_on_their_own_grids() {
    let output = run(&[("poisson", &[4.0]), ("normal", &[4.0, 2.0])], None);
    assert!(output.curves[0].x.iter().all(|x| x.fract() == 0.0));
    assert!(output.curves[1].x.len() > 400);
    assert!(output.curves[0].x[0] <= 0.0);
    // The normal's grid keeps the Poisson's lower end, 0, upright: 0 and the doubles on each side.
    assert!([0.0, 0f64.next_down(), 0f64.next_up()].iter().all(|end| output.curves[1].x.contains(end)));
}

#[test]
fn gives_the_textbook_areas() {
    // 5% outside ±1.96 standard deviations, and ±1.96 for 5% in both tails.
    close(shade("normal", &[0.0, 1.0], "x", "both", &[-1.96, 1.96]).probability, 0.0499957902964, 10, "outside ±1.96");
    let tails = shade("normal", &[0.0, 1.0], "probability", "both", &[0.05]);
    close(tails.cuts[0], -1.95996398454005, 10, "lower 2.5%");
    close(tails.cuts[1], 1.95996398454005, 10, "upper 2.5%");
    let middle = shade("normal", &[100.0, 15.0], "probability", "middle", &[0.95]);
    close(middle.cuts[0], 100.0 - 15.0 * 1.95996398454005, 10, "middle 95%");
    close(middle.probability, 0.95, 10, "middle probability");
    // NIST/SEMATECH e-Handbook, section 1.3.6.7.2: t(0.975; 10) = 2.228; section 1.3.6.7.4: the
    // lower 5% point of the chi-square with 10 degrees of freedom is 3.940.
    close(shade("t", &[10.0], "probability", "right", &[0.025]).cuts[0], 2.228, 3, "t table");
    close(shade("chisquare", &[10.0], "probability", "left", &[0.05]).cuts[0], 3.94, 3, "chi-square table");
}

#[test]
fn counts_both_ends_of_a_range_of_counts_and_keeps_each_tail_within_its_share() {
    let right = shade("binomial", &[10.0, 0.3], "x", "right", &[5.0]);
    close(right.probability, 1.0 - binomial_cdf(4.0, 10.0, 0.3).unwrap(), 10, "P(X >= 5)");
    let middle = shade("poisson", &[4.0], "x", "middle", &[2.0, 6.0]);
    close(middle.probability, poisson_cdf(6.0, 4.0).unwrap() - poisson_cdf(1.0, 4.0).unwrap(), 10, "P(2 <= X <= 6)");
    // Poisson with mean 4: P(X ≤ 0) = 0.0183 is the largest left tail within 2.5%; P(X ≥ 9) = 0.0214 the largest right one.
    let tails = shade("poisson", &[4.0], "probability", "both", &[0.05]);
    assert_eq!(tails.cuts, vec![0.0, 9.0]);
    close(tails.pieces[0], poisson_cdf(0.0, 4.0).unwrap(), 10, "left tail");
    close(tails.pieces[1], 1.0 - poisson_cdf(8.0, 4.0).unwrap(), 10, "right tail");
    let central = shade("poisson", &[4.0], "probability", "middle", &[0.95]);
    assert_eq!(central.cuts, vec![1.0, 8.0]);
    close(central.probability, poisson_cdf(8.0, 4.0).unwrap() - poisson_cdf(0.0, 4.0).unwrap(), 10, "central");
}

#[test]
fn refuses_what_python_refuses() {
    let refused = |distributions: Vec<PlotDistribution>| distribution_plot(&DistributionPlotInput { distributions, shade: None }).is_err();
    let one = |name: &str, parameters: &[f64]| PlotDistribution { name: name.to_owned(), parameters: parameters.to_vec() };
    // An empty list (min() of nothing), an unknown name and too few parameters.
    assert!(refused(vec![]));
    assert!(refused(vec![one("cauchy", &[0.0, 1.0])]));
    assert!(refused(vec![one("normal", &[0.0])]));
    // Boost's beta density overflows at the subnormal point beside 0 when its first shape is below 1.
    assert!(refused(vec![one("beta", &[0.5, 2.0]), one("normal", &[0.0, 1.0])]));
    assert!(!refused(vec![one("beta", &[1.5, 2.0]), one("normal", &[0.0, 1.0])]));
}

fn relative(actual: f64, expected: f64, tolerance: f64, what: &str) {
    let error = ((actual - expected) / expected).abs();
    assert!(error <= tolerance, "{what}: {actual:e} vs {expected:e}, relative error {error:e}");
}

#[test]
#[allow(clippy::excessive_precision, reason = "mpmath's values, to 17 digits")]
fn keeps_its_digits_for_large_and_small_shapes() {
    // mpmath at 40 digits: Q(10⁷, 10,003,000), and the quantiles P⁻¹(0.5) of a gamma of shape 0.01
    // and I⁻¹(0.3) of a beta(0.01, 0.01), far below 1 but found in ln x.
    relative(
        shade("gamma", &[1e7, 1.0, 0.0], "x", "right", &[10_003_000.0]).probability,
        0.17138817066812952,
        1e-12,
        "gamma 10⁷ right tail",
    );
    relative(shade("gamma", &[0.01, 1.0, 0.0], "probability", "left", &[0.5]).cuts[0], 4.4655350189103551e-31, 1e-12, "gamma 0.01 median");
    relative(shade("beta", &[0.01, 0.01], "probability", "left", &[0.3]).cuts[0], 6.4281199357186124e-23, 1e-12, "beta 0.01 30%");
    relative(shade("beta", &[0.01, 0.01], "probability", "right", &[0.3]).cuts[0], 1.0 - 6.4281199357186124e-23, 1e-15, "beta 0.01 70%");
    relative(shade("chisquare", &[2e7], "x", "left", &[2e7 + 6000.0]).probability, 0.82861182933187048, 1e-12, "chi-square 2·10⁷");
    // The curves of large shapes are drawn, not refused.
    for (name, parameters) in
        [("gamma", &[1e7, 1.0, 0.0][..]), ("chisquare", &[1e9][..]), ("beta", &[1e6, 3e6][..]), ("f", &[1e6, 1e7][..])]
    {
        let curve = &run(&[(name, parameters)], None).curves[0];
        assert!(curve.x.iter().chain(&curve.y).all(|v| v.is_finite()), "{name} {parameters:?} has a gap");
    }
}

#[test]
fn finds_the_cuts_of_large_counts_by_halving() {
    // mpmath: P(X ≥ 10,009,775) = 0.00099903962675941243 for a Poisson of mean 10⁷, and
    // P(X ≥ 10,009,774) = 0.0010001036288659921 is past the share.
    let poisson = shade("poisson", &[1e7], "probability", "right", &[0.001]);
    assert_eq!(poisson.cuts, vec![10_009_775.0]);
    relative(poisson.probability, 0.000999039626759412, 1e-12, "Poisson 10⁷ right tail");
    // 10⁹ trials: symmetric cuts, each tail within 2.5% and the next count past it.
    let binomial = shade("binomial", &[1e9, 0.5], "probability", "both", &[0.05]);
    let (low, high) = (binomial.cuts[0], binomial.cuts[1]);
    assert_eq!(low + high, 1e9, "{low} and {high}");
    assert!(binomial.pieces.iter().all(|&p| p <= 0.025 && p > 0.0249), "{:?}", binomial.pieces);
    let wider = shade("binomial", &[1e9, 0.5], "x", "left", &[low + 1.0]).probability;
    assert!(wider > 0.025 * (1.0 + 1e-12), "{wider}");
    // A range past 46,340, whose square a 32-bit integer would wrap.
    let wide = &run(&[("integer", &[0.0, 50_000.0][..])], None).curves[0];
    assert_eq!((wide.mean, wide.sd), (25_000.0, ((50_001f64 * 50_001.0 - 1.0) / 12.0).sqrt()));
    // Every whole number from 0 to 10⁹: the left 10% ends at 99,999,999, without listing them all.
    let integer = shade("integer", &[0.0, 1e9], "probability", "left", &[0.1]);
    assert_eq!(integer.cuts, vec![99_999_999.0]);
    relative(integer.probability, 1e8 / (1e9 + 1.0), 1e-15, "integer left 10%");
}
