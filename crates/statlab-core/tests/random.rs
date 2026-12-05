//! The seeded generator, value for value with v1's src/data/random.ts (and its tests,
//! src/data/random.test.ts), and the samplers of src/data/distributionCatalog.ts.

use statlab_core::distribution_catalog::{DISTRIBUTION_IDS, DistributionId, random_values, valid_parameters};
use statlab_core::random::{Random, create_random, is_seed, xoshiro128};

#[test]
fn matches_the_reference_c_code_of_blackman_and_vigna() {
    // Outputs of prng.di.unimi.it/xoshiro128starstar.c from the state {1, 2, 3, 4}: the first 8 and the 1001st.
    let mut next = xoshiro128([1, 2, 3, 4]);
    let first: Vec<u32> = (0..8).map(|_| next.next_u32()).collect();
    assert_eq!(first, [11520, 0, 5927040, 70819200, 2031721883, 1637235492, 1287239034, 3734860849]);
    for _ in 0..992 {
        next.next_u32();
    }
    assert_eq!(next.next_u32(), 136054147);
}

#[test]
fn repeats_for_the_same_seed_and_differs_for_another() {
    let draw = |seed| {
        let mut random = create_random(seed);
        (0..5).map(|_| random.next()).collect::<Vec<_>>()
    };
    assert_eq!(draw(12345), draw(12345));
    assert_ne!(draw(12345), draw(12346));
}

#[test]
fn keeps_giving_v1s_values() {
    // Pinned in random.test.ts, so a seed in an old log line still makes the same worksheet.
    let mut random = create_random(2026);
    let values: Vec<f64> = (0..3).map(|_| random.next()).collect();
    assert_eq!(values, [0.33451979736075693, 0.40437605459742704, 0.6313242900194385]);
}

#[test]
fn lies_strictly_between_0_and_1_with_the_moments_of_the_uniform() {
    let mut random = create_random(7);
    let n = 100_000;
    let (mut sum, mut squares, mut low, mut high) = (0.0, 0.0, 1.0_f64, 0.0_f64);
    for _ in 0..n {
        let u = random.next();
        sum += u;
        squares += u * u;
        low = low.min(u);
        high = high.max(u);
    }
    assert!(low > 0.0 && high < 1.0);
    let mean = sum / n as f64;
    assert!((mean - 0.5).abs() < 5.0 * (1.0 / 12.0 / n as f64).sqrt());
    assert!((squares / n as f64 - mean * mean - 1.0 / 12.0).abs() < 0.002);
}

#[test]
fn takes_seeds_from_1_to_2_32_minus_1() {
    assert!(is_seed(1.0) && is_seed(4_294_967_295.0));
    assert!(!is_seed(0.0) && !is_seed(4_294_967_296.0) && !is_seed(1.5) && !is_seed(f64::NAN) && !is_seed(f64::INFINITY));
}

/// Kolmogorov–Smirnov distance between a sample and a distribution's CDF.
fn ks_distance(sample: &[f64], cdf: impl Fn(f64) -> f64, discrete: bool) -> f64 {
    let mut sorted = sample.to_vec();
    sorted.sort_by(f64::total_cmp);
    let n = sorted.len();
    let mut distance = 0.0_f64;
    for i in 0..n {
        if discrete && i + 1 < n && sorted[i + 1] == sorted[i] {
            continue;
        }
        let f = cdf(sorted[i]);
        distance = distance.max(((i + 1) as f64 / n as f64 - f).abs());
        if !discrete {
            distance = distance.max((f - i as f64 / n as f64).abs());
        }
    }
    distance
}

#[test]
fn draws_from_every_distribution() {
    use DistributionId::*;
    let mut cases: Vec<(DistributionId, Vec<f64>)> =
        DISTRIBUTION_IDS.iter().map(|&id| (id, id.spec().params.iter().map(|p| p.default).collect())).collect();
    cases.extend([
        (Normal, vec![10.0, 0.02]),
        (Lognormal, vec![2.0, 0.5, 4.0]),
        (Exponential, vec![250.0, 10.0]),
        (Weibull, vec![0.6, 1000.0, 0.0]),
        (Gamma, vec![0.3, 2.0, 0.0]),
        (Gamma, vec![40.0, 0.5, 1.0]),
        (Beta, vec![0.5, 0.5]),
        (Beta, vec![30.0, 2.0]),
        (T, vec![1.0]),
        (T, vec![2.5]),
        (Chisquare, vec![0.8]),
        (F, vec![1.0, 1.0]),
        (Binomial, vec![50.0, 0.01]),
        (Binomial, vec![1_000_000.0, 0.3]),
        (Binomial, vec![7.0, 0.95]),
        (Poisson, vec![0.05]),
        (Poisson, vec![12.5]),
        (Poisson, vec![10_000.0]),
        (Integer, vec![-3.0, 3.0]),
    ]);
    for (id, values) in cases {
        let spec = id.spec();
        let n = 20_000;
        let sample = random_values(spec, &values, &mut create_random(424242), n).unwrap();
        assert_eq!(sample.len(), n);
        assert!(sample.iter().all(|x| x.is_finite()), "{id:?} {values:?}");
        if spec.discrete {
            assert!(sample.iter().all(|x| x.fract() == 0.0), "{id:?} {values:?}");
        }
        let distance = ks_distance(&sample, |x| spec.cdf(x, &values).unwrap(), spec.discrete);
        assert!(distance < 1.95 / (n as f64).sqrt(), "{id:?} {values:?}: {distance}");
    }
}

#[test]
fn stays_within_the_support() {
    use DistributionId::*;
    let mut random = create_random(99);
    let min = |values: Vec<f64>| values.into_iter().fold(f64::INFINITY, f64::min);
    assert!(min(random_values(Lognormal.spec(), &[0.0, 1.0, 5.0], &mut random, 5000).unwrap()) > 5.0);
    assert!(min(random_values(Exponential.spec(), &[2.0, -3.0], &mut random, 5000).unwrap()) > -3.0);
    assert!(random_values(Beta.spec(), &[0.2, 0.2], &mut random, 5000).unwrap().iter().all(|x| (0.0..=1.0).contains(x)));
    let mut dice = random_values(Integer.spec(), &[1.0, 6.0], &mut random, 6000).unwrap();
    dice.sort_by(f64::total_cmp);
    dice.dedup();
    assert_eq!(dice, [1.0, 2.0, 3.0, 4.0, 5.0, 6.0]);
    assert_eq!(random_values(Binomial.spec(), &[5.0, 0.0], &mut random, 10).unwrap(), [0.0; 10]);
    assert_eq!(random_values(Binomial.spec(), &[5.0, 1.0], &mut random, 10).unwrap(), [5.0; 10]);
}

#[test]
fn refuses_parameters_out_of_range() {
    use DistributionId::*;
    assert!(!valid_parameters(Normal.spec(), &[0.0, 0.0]));
    assert!(!valid_parameters(Uniform.spec(), &[2.0, 2.0]));
    assert!(!valid_parameters(Integer.spec(), &[6.0, 1.0]));
    assert!(!valid_parameters(Integer.spec(), &[1.0, 6.5]));
    assert!(!valid_parameters(Binomial.spec(), &[10.5, 0.5]));
    assert!(!valid_parameters(Binomial.spec(), &[10.0, 1.5]));
    assert!(!valid_parameters(Weibull.spec(), &[2.0, 1.0]));
    assert!(random_values(Normal.spec(), &[0.0, -1.0], &mut create_random(1), 3).is_none());
}

#[test]
fn gives_every_distribution_valid_defaults_that_its_functions_accept() {
    for id in DISTRIBUTION_IDS {
        let spec = id.spec();
        let values: Vec<f64> = spec.params.iter().map(|p| p.default).collect();
        assert!(valid_parameters(spec, &values), "{id:?}");
        let median = spec.inv(0.5, &values).unwrap();
        assert!(spec.cdf(median, &values).unwrap() >= 0.5 - 1e-12, "{id:?}");
        assert!(spec.pdf(median, &values).unwrap() > 0.0, "{id:?}");
        assert_eq!(DistributionId::parse(id.as_str()), Some(id));
    }
}

#[test]
fn refuses_parameters_too_large_to_sample_rather_than_drawing_wrong_values() {
    let start = std::time::Instant::now();
    let mut random = create_random(1);
    assert_eq!(random_values(DistributionId::Poisson.spec(), &[1e9], &mut random, 5), None);
    assert_eq!(random_values(DistributionId::Poisson.spec(), &[9e15], &mut random, 5), None);
    assert_eq!(random_values(DistributionId::Binomial.spec(), &[1e13, 0.3], &mut random, 100), None);
    assert_eq!(random_values(DistributionId::Binomial.spec(), &[9e15, 0.5], &mut random, 5), None);
    assert!(start.elapsed().as_secs_f64() < 2.0, "{:?}", start.elapsed());
    let draws = random_values(DistributionId::Poisson.spec(), &[1e6], &mut random, 200).unwrap();
    let mean = draws.iter().sum::<f64>() / 200.0;
    assert!((mean - 1e6).abs() < 5.0 * 1e3 / 200f64.sqrt(), "{mean}");
}
