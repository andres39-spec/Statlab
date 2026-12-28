//! The mixture designs (P7g), held to Scheffé's simplex lattice and centroid as Cornell lays them
//! out (Experiments with Mixtures, 3rd ed.), the Learn article's augmented {3, 2}
//! lattice, and McLean and Anderson's (1966) extreme vertices of their railroad flare, with the
//! centroids of its faces and of the whole region.

use statlab_data::doe_mixture::{
    Mixture, MixtureColumnNames, MixtureKind, MixturePoint, MixtureProblem, MixtureRun, add_mixture_worksheet, extreme_vertices,
    lattice_points, mixture_runs,
};
use statlab_data::worksheet::{Value, Worksheet};

fn simplex(kind: MixtureKind, q: usize, center: bool, axial: bool) -> Mixture {
    Mixture { kind, total: 1.0, lower: vec![0.0; q], upper: vec![1.0; q], center, axial }
}

fn flare(degree: usize, center: bool) -> Mixture {
    Mixture {
        kind: MixtureKind::ExtremeVertices(degree),
        total: 1.0,
        lower: vec![0.40, 0.10, 0.10, 0.03],
        upper: vec![0.60, 0.50, 0.50, 0.08],
        center,
        axial: false,
    }
}

/// The amounts rounded to 6 decimals, in the order given.
fn rounded(runs: &[MixtureRun]) -> Vec<Vec<i64>> {
    runs.iter().map(|run| run.amounts.iter().map(|x| (x * 1e6).round() as i64).collect()).collect()
}

fn table(rows: &[&[f64]]) -> Vec<Vec<i64>> {
    rows.iter().map(|row| row.iter().map(|x| (x * 1e6).round() as i64).collect()).collect()
}

fn sorted(mut rows: Vec<Vec<i64>>) -> Vec<Vec<i64>> {
    rows.sort();
    rows
}

#[test]
fn the_augmented_3_2_lattice_is_the_learn_articles_ten_blends() {
    let runs = mixture_runs(&simplex(MixtureKind::Lattice(2), 3, true, true), 1, false, false, 0).unwrap();
    let (s, t) = (1.0 / 6.0, 2.0 / 3.0);
    let third = 1.0 / 3.0;
    assert_eq!(
        rounded(&runs),
        table(&[
            &[1.0, 0.0, 0.0],
            &[0.0, 1.0, 0.0],
            &[0.0, 0.0, 1.0],
            &[0.5, 0.5, 0.0],
            &[0.5, 0.0, 0.5],
            &[0.0, 0.5, 0.5],
            &[third, third, third],
            &[t, s, s],
            &[s, t, s],
            &[s, s, t],
        ])
    );
    let points: Vec<f64> = runs.iter().map(|run| run.point.code()).collect();
    assert_eq!(points, [1.0, 1.0, 1.0, 2.0, 2.0, 2.0, 0.0, -1.0, -1.0, -1.0]);
    assert!(runs.iter().enumerate().all(|(i, run)| run.standard == i && run.block == 0));
}

#[test]
fn a_lattice_has_c_q_plus_m_minus_1_m_points() {
    // Cornell's counts: {3, 2} 6, {3, 3} 10, {4, 2} 10, {4, 3} 20, {5, 4} 70.
    for (q, m, count) in [(3, 2, 6), (3, 3, 10), (4, 2, 10), (4, 3, 20), (5, 4, 70), (2, 1, 2), (10, 1, 10)] {
        assert_eq!(lattice_points(q, m), Some(count));
        assert_eq!(mixture_runs(&simplex(MixtureKind::Lattice(m), q, false, false), 1, false, false, 0).unwrap().len(), count);
    }
    // The {3, 3} lattice holds the centroid itself, so asking for it adds nothing.
    let runs = mixture_runs(&simplex(MixtureKind::Lattice(3), 3, true, false), 1, false, false, 0).unwrap();
    assert_eq!(runs.len(), 10);
    assert_eq!(runs.iter().filter(|run| run.point == MixturePoint::Center).count(), 1);
    assert_eq!(runs.iter().filter(|run| run.point == MixturePoint::Blend(2)).count(), 6);
    // {3, 4}: (1/2, 1/4, 1/4) holds every component but is not the centroid.
    let runs = mixture_runs(&simplex(MixtureKind::Lattice(4), 3, false, false), 1, false, false, 0).unwrap();
    assert_eq!(runs.iter().filter(|run| run.point == MixturePoint::Blend(3)).count(), 3);
    assert_eq!(runs.iter().filter(|run| run.point == MixturePoint::Center).count(), 0);
}

#[test]
fn the_simplex_centroid_has_every_subsets_equal_blend() {
    let runs = mixture_runs(&simplex(MixtureKind::Centroid, 3, true, false), 1, false, false, 0).unwrap();
    let third = 1.0 / 3.0;
    assert_eq!(
        rounded(&runs),
        table(&[
            &[1.0, 0.0, 0.0],
            &[0.0, 1.0, 0.0],
            &[0.0, 0.0, 1.0],
            &[0.5, 0.5, 0.0],
            &[0.5, 0.0, 0.5],
            &[0.0, 0.5, 0.5],
            &[third, third, third],
        ])
    );
    for q in 2..=10 {
        let runs = mixture_runs(&simplex(MixtureKind::Centroid, q, false, true), 1, false, false, 0).unwrap();
        assert_eq!(runs.len(), (1 << q) - 1 + q);
        assert_eq!(runs.iter().filter(|run| run.point == MixturePoint::Center).count(), 1);
    }
}

#[test]
fn lower_limits_lay_the_design_on_the_pseudo_components() {
    // Lower limits 0.2, 0.1 and 0 leave 0.7 to share: x = L + 0.7·z.
    let design = Mixture { lower: vec![0.2, 0.1, 0.0], ..simplex(MixtureKind::Lattice(2), 3, true, true) };
    let runs = mixture_runs(&design, 1, false, false, 0).unwrap();
    assert_eq!(rounded(&runs[..4]), table(&[&[0.9, 0.1, 0.0], &[0.2, 0.8, 0.0], &[0.2, 0.1, 0.7], &[0.55, 0.45, 0.0]]));
    for run in &runs {
        assert!((run.amounts.iter().sum::<f64>() - 1.0).abs() < 1e-15);
        assert!(run.amounts.iter().zip(&design.lower).all(|(x, low)| x >= low));
    }
    // A total of 100 (percent): every blend adds up to 100.
    let percent = Mixture { total: 100.0, lower: vec![20.0, 10.0, 0.0], ..design };
    for run in mixture_runs(&percent, 1, false, false, 0).unwrap() {
        assert!((run.amounts.iter().sum::<f64>() - 100.0).abs() < 1e-12);
    }
}

#[test]
fn the_flares_extreme_vertices_are_mclean_and_andersons() {
    // Magnesium 0.40–0.60, sodium nitrate and strontium nitrate 0.10–0.50, binder 0.03–0.08: eight
    // vertices.
    let found = extreme_vertices(&[0.40, 0.10, 0.10, 0.03], &[0.60, 0.50, 0.50, 0.08], 1.0);
    let vertices: Vec<Vec<i64>> = found.iter().map(|(x, _)| x.iter().map(|v| (v * 1e6).round() as i64).collect()).collect();
    assert_eq!(
        sorted(vertices),
        sorted(table(&[
            &[0.40, 0.10, 0.47, 0.03],
            &[0.40, 0.10, 0.42, 0.08],
            &[0.60, 0.10, 0.27, 0.03],
            &[0.60, 0.10, 0.22, 0.08],
            &[0.40, 0.47, 0.10, 0.03],
            &[0.40, 0.42, 0.10, 0.08],
            &[0.60, 0.27, 0.10, 0.03],
            &[0.60, 0.22, 0.10, 0.08],
        ]))
    );
    // Degree 3: the vertices, the 12 edges' midpoints and the 6 faces' centroids, and the overall
    // centroid, the mean of the vertices, (0.5, 0.2225, 0.2225, 0.055).
    let runs = mixture_runs(&flare(3, true), 1, false, false, 0).unwrap();
    let count = |point: MixturePoint| runs.iter().filter(|run| run.point == point).count();
    assert_eq!((count(MixturePoint::Vertex), count(MixturePoint::Blend(2)), count(MixturePoint::Blend(3))), (8, 12, 6));
    let center: Vec<&MixtureRun> = runs.iter().filter(|run| run.point == MixturePoint::Center).collect();
    assert_eq!(rounded(&[center[0].clone()]), table(&[&[0.5, 0.2225, 0.2225, 0.055]]));
    // Their face centroids: magnesium at 0.40 and at 0.60, each nitrate at 0.10, the binder at
    // 0.03 and at 0.08.
    let faces: Vec<MixtureRun> = runs.iter().filter(|run| run.point == MixturePoint::Blend(3)).cloned().collect();
    assert_eq!(
        sorted(rounded(&faces)),
        sorted(table(&[
            &[0.40, 0.2725, 0.2725, 0.055],
            &[0.60, 0.1725, 0.1725, 0.055],
            &[0.50, 0.10, 0.3450, 0.055],
            &[0.50, 0.3450, 0.10, 0.055],
            &[0.50, 0.2350, 0.2350, 0.03],
            &[0.50, 0.2100, 0.2100, 0.08],
        ]))
    );
    for run in &runs {
        assert!((run.amounts.iter().sum::<f64>() - 1.0).abs() < 1e-14);
    }
    // Degree 1 with the centroid: McLean and Anderson's vertices and the middle, 9 runs.
    assert_eq!(mixture_runs(&flare(1, true), 1, false, false, 0).unwrap().len(), 9);
}

#[test]
fn limits_that_reach_past_the_total_add_no_vertex() {
    // An upper limit of 0.9 can never be reached by A when B and C need 0.2 at least: the vertices
    // are those of the smaller simplex the lower limits leave.
    let found = extreme_vertices(&[0.3, 0.1, 0.1], &[0.9, 0.9, 0.9], 1.0);
    let vertices: Vec<Vec<i64>> = found.iter().map(|(x, _)| x.iter().map(|v| (v * 1e6).round() as i64).collect()).collect();
    assert_eq!(sorted(vertices), sorted(table(&[&[0.8, 0.1, 0.1], &[0.3, 0.6, 0.1], &[0.3, 0.1, 0.6]])));
}

#[test]
fn replicates_blocks_and_shuffling() {
    let design = simplex(MixtureKind::Lattice(2), 3, true, false);
    let runs = mixture_runs(&design, 3, true, true, 20261221).unwrap();
    assert_eq!(runs.len(), 21);
    for block in 0..3 {
        let mut order: Vec<usize> = runs[block * 7..block * 7 + 7].iter().map(|run| run.standard).collect();
        assert!(runs[block * 7..block * 7 + 7].iter().all(|run| run.block == block));
        order.sort();
        assert_eq!(order, (block * 7..block * 7 + 7).collect::<Vec<_>>());
    }
    assert_eq!(runs, mixture_runs(&design, 3, true, true, 20261221).unwrap());
    assert_ne!(runs, mixture_runs(&design, 3, true, false, 0).unwrap());
    let unblocked = mixture_runs(&design, 2, false, false, 0).unwrap();
    assert!(unblocked.iter().all(|run| run.block == 0));
    assert_eq!(rounded(&unblocked[..7]), rounded(&unblocked[7..]));
}

#[test]
fn refuses_what_cannot_be_designed() {
    let refused = |design: Mixture, replicates: usize| mixture_runs(&design, replicates, false, false, 0).unwrap_err();
    assert_eq!(refused(simplex(MixtureKind::Lattice(2), 1, false, false), 1), MixtureProblem::Components);
    assert_eq!(refused(simplex(MixtureKind::Lattice(2), 11, false, false), 1), MixtureProblem::Components);
    assert_eq!(refused(simplex(MixtureKind::Lattice(0), 3, false, false), 1), MixtureProblem::Degree);
    assert_eq!(refused(Mixture { total: 0.0, ..simplex(MixtureKind::Centroid, 3, false, false) }, 1), MixtureProblem::Total);
    assert_eq!(
        refused(Mixture { lower: vec![-0.1, 0.0, 0.0], ..simplex(MixtureKind::Centroid, 3, false, false) }, 1),
        MixtureProblem::Limits
    );
    assert_eq!(
        refused(Mixture { lower: vec![0.5, 0.3, 0.2], ..simplex(MixtureKind::Centroid, 3, false, false) }, 1),
        MixtureProblem::NoRegion
    );
    assert_eq!(refused(Mixture { upper: vec![0.5, 0.2, 0.08], ..flare(1, false) }, 1), MixtureProblem::Limits);
    assert_eq!(refused(Mixture { upper: vec![0.42, 0.2, 0.2, 0.05], ..flare(1, false) }, 1), MixtureProblem::NoRegion);
    assert_eq!(refused(simplex(MixtureKind::Lattice(2), 3, false, false), 0), MixtureProblem::Replicates);
    // {10, 10} has 92,378 blends; twice over is past 100,000 runs.
    assert_eq!(mixture_runs(&simplex(MixtureKind::Lattice(10), 10, false, false), 1, false, false, 0).unwrap().len(), 92_378);
    assert_eq!(refused(simplex(MixtureKind::Lattice(10), 10, false, false), 2), MixtureProblem::TooManyRuns);
}

#[test]
fn the_worksheet_gets_the_order_point_type_blocks_and_amounts() {
    let runs = mixture_runs(&simplex(MixtureKind::Centroid, 3, false, false), 1, false, false, 0).unwrap();
    let names = MixtureColumnNames { standard: "StdOrder", run: "RunOrder", point: "PtType", blocks: "Blocks" };
    let components = ["A".to_owned(), "B".to_owned(), "C".to_owned()];
    let sheet = add_mixture_worksheet(&Worksheet::default(), &runs, &components, &names);
    let names: Vec<&str> = sheet.columns.iter().take(7).map(|column| column.name.as_str()).collect();
    assert_eq!(names, ["StdOrder", "RunOrder", "PtType", "Blocks", "A", "B", "C"]);
    let number = |column: usize, row: usize| match sheet.columns[column].values[row] {
        Some(Value::Number(value)) => value,
        _ => f64::NAN,
    };
    assert_eq!((0..7).map(|row| number(2, row)).collect::<Vec<_>>(), [1.0, 1.0, 1.0, 2.0, 2.0, 2.0, 0.0]);
    assert_eq!((number(4, 3), number(5, 3), number(6, 3)), (0.5, 0.5, 0.0));
}
