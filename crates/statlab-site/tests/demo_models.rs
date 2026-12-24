//! The demos' models: seeded random numbers, control chart constants and limits, the tests for
//! special causes, capability, normal areas, sample means and correlated pairs, as v1's
//! `src/site/demoModels.test.ts` checked them.

use statlab_site::demo_models::{
    Random, Signal, a2, capability, control_shift, correlated_pairs, d2, detection_chance, exponential_draws, individuals_limits,
    least_squares, mean, normal_area, normal_deviates, pearson, sample_means, skewness, special_causes, standard_deviation, test1, test2,
    test3, xbar_subgroups,
};

fn close(a: f64, b: f64, digits: i32) -> bool {
    (a - b).abs() < 10f64.powi(-digits) / 2.0
}

fn draws(seed: f64, count: usize) -> Vec<f64> {
    let mut random = Random::new(seed);
    (0..count).map(|_| random.next_value()).collect()
}

#[test]
fn seeded_numbers_are_the_same_for_the_same_seed_and_others_for_another() {
    let first = draws(7.0, 5);
    assert_eq!(draws(7.0, 5), first);
    assert_ne!(draws(8.0, 5), first);
    assert!(first.iter().all(|u| (0.0..1.0).contains(u)));
}

#[test]
fn the_sequence_is_pinned_so_pages_built_today_match_the_script_in_the_browser_tomorrow() {
    // Mulberry32's well-known first output for seed 1 is 0.6270739405881613.
    let fixed: Vec<String> = draws(1.0, 3).iter().map(|u| format!("{u:.10}")).collect();
    assert_eq!(fixed, ["0.6270739406", "0.0027357212", "0.5274470400"]);
}

#[test]
fn makes_uniform_and_standard_normal_numbers() {
    assert!(close(mean(&draws(42.0, 20000)), 0.5, 2));
    let z = normal_deviates(42.0, 20000);
    assert!(mean(&z).abs() < 0.02);
    assert!((0.98..1.02).contains(&standard_deviation(&z)));
    assert_eq!(normal_deviates(42.0, 5), z[..5]);
}

#[test]
fn the_control_chart_constants_are_the_published_d2_and_a2_for_n_2_to_10() {
    // Montgomery, Introduction to Statistical Quality Control, Appendix VI; NIST/SEMATECH
    // e-Handbook of Statistical Methods, section 6.3.2.
    let table = [
        (2, 1.128, 1.88),
        (3, 1.693, 1.023),
        (4, 2.059, 0.729),
        (5, 2.326, 0.577),
        (6, 2.534, 0.483),
        (7, 2.704, 0.419),
        (8, 2.847, 0.373),
        (9, 2.97, 0.337),
        (10, 3.078, 0.308),
    ];
    for (n, d, a) in table {
        assert_eq!((d2(n), a2(n)), (d, a));
        // A2 = 3 / (d2 √n), to the table's three decimals.
        assert!((a2(n) - 3.0 / (d2(n) * (n as f64).sqrt())).abs() < 0.0011);
    }
}

#[test]
fn individuals_limits_use_the_average_moving_range() {
    // Moving ranges 2, 1, 3, 1: MR̄ = 1.75.
    let limits = individuals_limits(&[10.0, 12.0, 11.0, 14.0, 13.0]);
    assert_eq!(limits.center, 12.0);
    assert_eq!(limits.mr_bar, 1.75);
    assert!(close(limits.sigma, 1.75 / 1.128, 12));
    assert!(close(limits.ucl, 16.654255319, 8));
    assert!(close(limits.lcl, 7.345744681, 8));
    // The textbook shortcut: the limits are X̄ ± 2.66 MR̄.
    assert!(close(limits.ucl - limits.center, 2.66 * 1.75, 2));
}

#[test]
fn test_1_a_point_beyond_a_control_limit() {
    assert_eq!(test1(&[0.0, 0.0, 4.0, 0.0, -4.0, 0.0, 3.0], 3.0, -3.0), [2, 4]);
}

fn ones(count: usize) -> Vec<f64> {
    vec![1.0; count]
}

fn joined(parts: &[&[f64]]) -> Vec<f64> {
    parts.concat()
}

#[test]
fn test_2_nine_points_in_a_row_on_one_side_flagging_the_ninth_and_later() {
    assert!(test2(&ones(8), 0.0, 9).is_empty());
    assert_eq!(test2(&ones(9), 0.0, 9), [8]);
    assert_eq!(test2(&joined(&[&[-1.0; 10], &[1.0]]), 0.0, 9), [8, 9]);
    // A point on the center line is on neither side: it breaks the run.
    assert!(test2(&joined(&[&[1.0, 1.0, 1.0, 1.0, 0.0], &ones(8)]), 0.0, 9).is_empty());
    assert_eq!(test2(&joined(&[&[1.0, 1.0, 1.0, 1.0, 0.0], &ones(9)]), 0.0, 9), [13]);
}

#[test]
fn test_3_six_points_each_increasing_or_each_decreasing_flagging_the_seventh_point_of_the_run_and_later() {
    assert!(test3(&[1.0, 2.0, 3.0, 4.0, 5.0, 6.0], 6).is_empty());
    assert_eq!(test3(&[1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0], 6), [6]);
    assert_eq!(test3(&[9.0, 8.0, 7.0, 6.0, 5.0, 4.0, 3.0, 2.0], 6), [6, 7]);
    // A tie breaks the trend.
    assert!(test3(&[1.0, 2.0, 3.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0], 6).is_empty());
    assert_eq!(test3(&[1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 2.0, 1.0], 6), [6]);
}

#[test]
fn special_causes_lists_the_tests_that_fire_in_order() {
    let values = [0.0, 0.0, 5.0, 1.0, 1.1, 1.2, 1.3, 1.4, 1.5, 1.6, 1.7, 1.8];
    assert_eq!(
        special_causes(&values, 0.0, 3.0, -3.0),
        [Signal { test: 1, points: vec![2] }, Signal { test: 2, points: vec![10, 11] }, Signal { test: 3, points: vec![9, 10, 11] }]
    );
    assert!(special_causes(&[0.0, 1.0, -1.0, 0.5], 0.0, 3.0, -3.0).is_empty());
}

#[test]
fn control_shift_sets_the_limits_from_the_25_baseline_points_and_keeps_them_when_the_new_points_change() {
    let (still, still_limits, _) = control_shift(50.0, 2.0, 3.0, 0.0, 1.0, 0.0);
    let (moved, moved_limits, _) = control_shift(50.0, 2.0, 3.0, 2.0, 2.0, 0.1);
    assert_eq!(still.len(), 50);
    assert_eq!(moved[..25], still[..25]);
    assert_eq!(moved_limits, still_limits);
    assert_eq!(still_limits, individuals_limits(&still[..25]));
}

#[test]
fn control_shift_moves_new_point_k_by_shift_plus_drift_times_k_and_scales_its_noise_by_the_spread() {
    let (base, _, _) = control_shift(50.0, 2.0, 3.0, 0.0, 1.0, 0.0);
    let (moved, _, _) = control_shift(50.0, 2.0, 3.0, 1.5, 2.0, 0.1);
    for k in 1..=25 {
        let noise = base[24 + k] - 50.0;
        assert!(close(moved[24 + k], 50.0 + 2.0 * (1.5 + 0.1 * k as f64) + 2.0 * noise, 10));
    }
}

#[test]
fn control_shift_finds_the_special_causes_on_all_50_points() {
    let (values, limits, signals) = control_shift(50.0, 2.0, 3.0, 3.0, 1.0, 0.0);
    let tests: Vec<u8> = signals.iter().map(|s| s.test).collect();
    assert!(tests.contains(&1) && tests.contains(&2), "{tests:?}");
    assert_eq!(signals, special_causes(&values, limits.center, limits.ucl, limits.lcl));
}

const XBAR: (f64, f64, f64, f64) = (10.0, 1.0, 1.0, 10.0);

fn xbar(n: usize) -> statlab_site::demo_models::XbarModel {
    let (mean, sigma, shift, seed) = XBAR;
    xbar_subgroups(mean, sigma, shift, seed, n)
}

#[test]
fn xbar_subgroup_computes_the_limits_from_the_20_baseline_subgroups_with_a2_and_r_bar() {
    let model = xbar(5);
    assert_eq!((model.means.len(), model.ranges.len()), (30, 30));
    let r_bar = mean(&model.ranges[..20]);
    let center = mean(&model.means[..20]);
    assert!(close(model.r_bar, r_bar, 12));
    assert!(close(model.center, center, 12));
    assert!(close(model.ucl, center + 0.577 * r_bar, 12));
    assert!(close(model.lcl, center - 0.577 * r_bar, 12));
    assert!(close(model.sigma_hat, r_bar / 2.326, 12));
}

#[test]
fn xbar_subgroup_adds_measurements_to_the_same_subgroups_as_n_grows_so_the_limits_tighten() {
    let widths: Vec<f64> = (2..=10).map(xbar).map(|model| model.ucl - model.center).collect();
    // A2 R̄ is about 3σ/√n: from about 2.1σ at n = 2 to about 0.95σ at n = 10.
    assert!(widths[0] > 1.6);
    assert!(widths[8] < 1.2);
    assert!(widths[8] < widths[0] / 1.6);
}

#[test]
fn xbar_subgroup_flags_subgroups_beyond_the_limits_and_counts_those_after_the_shift() {
    let model = xbar(10);
    assert!(model.beyond.iter().all(|&i| model.means[i] > model.ucl || model.means[i] < model.lcl));
    assert_eq!(model.detected, model.beyond.iter().filter(|&&i| i >= 20).count());
    assert!(model.detected >= 4);
}

#[test]
fn xbar_subgroup_with_this_seed_catches_more_shifted_subgroups_as_n_grows() {
    let detected: Vec<usize> = (2..=10).map(|n| xbar(n).detected).collect();
    assert_eq!(detected, [0, 1, 2, 2, 3, 3, 4, 5, 6]);
    for n in 2..=10 {
        assert!(xbar(n).beyond.iter().all(|&i| i >= 20));
    }
}

#[test]
fn xbar_subgroup_gives_the_chance_that_one_subgroup_after_the_shift_falls_beyond_a_limit() {
    // P = 1 − Φ(3 − δ√n) + Φ(−3 − δ√n); reference values from Python's math.erfc.
    assert!(close(detection_chance(1.0, 2.0), 0.05639895052726941, 12));
    assert!(close(detection_chance(1.0, 4.0), 0.15865554058302894, 12));
    assert!(close(detection_chance(1.0, 9.0), 0.5000000009865877, 12));
    assert!(close(detection_chance(-1.0, 9.0), 0.5000000009865877, 12));
    assert!(close(detection_chance(0.0, 5.0), 0.0026997960632602, 12));
}

#[test]
fn capability_computes_cp_cpk_and_the_expected_ppm_from_the_normal_model() {
    // Python: 2Φ(−3)·10⁶, 2Φ(−4)·10⁶ and (Φ(−4.5) + Φ(−1.5))·10⁶ with math.erfc.
    let centered = capability(9.0, 11.0, 10.0, 1.0 / 3.0);
    assert!(close(centered.cp, 1.0, 12));
    assert!(close(centered.cpk, 1.0, 12));
    assert!(close(centered.ppm, 2699.796063260191, 6));
    assert!(close(capability(9.0, 11.0, 10.0, 0.25).ppm, 63.34248366623993, 7));
    let off = capability(9.0, 11.0, 10.5, 1.0 / 3.0);
    assert!(close(off.cp, 1.0, 12));
    assert!(close(off.cpk, 0.5, 12));
    assert!(close(off.cpu, 0.5, 12));
    assert!(close(off.cpl, 1.5, 12));
    assert!(close(off.ppm, 66810.59894198281, 5));
    assert!(off.ppm_above > off.ppm_below);
}

#[test]
fn capability_goes_negative_when_the_mean_is_outside_the_specification() {
    assert!(close(capability(9.0, 11.0, 11.5, 0.5).cpk, -1.0 / 3.0, 12));
}

#[test]
fn the_normal_area_is_the_probability_between_two_bounds() {
    assert!(close(normal_area(0.0, 1.0, -1.0, 1.0), 0.6826894921370859, 13));
    assert!(close(normal_area(0.0, 1.0, -1.96, 1.96), 0.950004209703559, 13));
    assert!(close(normal_area(12.0, 2.0, 10.0, 13.0), 0.532807207342556, 13));
    // The bounds in either order.
    assert!(close(normal_area(12.0, 2.0, 13.0, 10.0), 0.532807207342556, 13));
}

fn population() -> Vec<Vec<f64>> {
    exponential_draws(3.0, 10.0, 400, 50)
}

#[test]
fn sample_means_draw_from_an_exponential_population_with_the_given_mean() {
    let draws = population();
    assert_eq!(draws.len(), 400);
    assert!(draws.iter().all(|row| row.len() == 50 && row.iter().all(|v| *v > 0.0)));
    let all: Vec<f64> = draws.concat();
    assert!((9.7..10.3).contains(&mean(&all)));
    // For an exponential population, σ = μ.
    assert!((9.5..10.5).contains(&standard_deviation(&all)));
}

#[test]
fn sample_means_reuse_the_same_draws_as_n_grows_and_their_spread_follows_the_standard_error() {
    let draws = population();
    for n in [1, 4, 16, 50] {
        let means = sample_means(&draws, n);
        assert_eq!(means.len(), 400);
        let se = 10.0 / (n as f64).sqrt();
        assert!((mean(&means) - 10.0).abs() < 3.0 * (se / 20.0) + 0.05);
        assert!((0.88..1.12).contains(&(standard_deviation(&means) / se)));
    }
    assert_eq!(sample_means(&draws, 1)[7], draws[7][0]);
    assert!(close(sample_means(&draws, 3)[7], (draws[7][0] + draws[7][1] + draws[7][2]) / 3.0, 12));
}

#[test]
fn sample_means_lose_their_skew_as_n_grows() {
    let draws = population();
    assert!(skewness(&sample_means(&draws, 1)) > 1.3);
    assert!(skewness(&sample_means(&draws, 50)) < 0.6);
    assert!(close(skewness(&[1.0, 2.0, 3.0]), 0.0, 12));
    // Fisher–Pearson adjusted sample skewness G₁, as spreadsheets' SKEW and SciPy's skew(bias=False) give it.
    assert!(close(skewness(&[1.0, 2.0, 3.0, 10.0]), 1.7636326148038877, 12));
}

#[test]
fn correlated_pairs_have_exactly_the_asked_for_correlation_with_the_same_x_for_every_r() {
    let (base, _) = correlated_pairs(9.0, 50, 0.0);
    for r in [-0.95, -0.4, 0.0, 0.5, 0.95] {
        let (x, y) = correlated_pairs(9.0, 50, r);
        assert_eq!(x, base);
        assert!(close(pearson(&x, &y), r, 12));
        assert!(close(mean(&y), 0.0, 12));
        assert!(close(standard_deviation(&y), 1.0, 12));
    }
}

#[test]
fn fits_a_least_squares_line() {
    let (intercept, slope) = least_squares(&[1.0, 2.0, 3.0, 4.0], &[3.0, 5.0, 7.0, 9.0]);
    assert!(close(slope, 2.0, 12));
    assert!(close(intercept, 1.0, 12));
    assert!(close(pearson(&[1.0, 2.0, 3.0], &[3.0, 2.0, 1.0]), -1.0, 12));
}
