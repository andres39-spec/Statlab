//! The response surface designs (P7d), held to the NIST/SEMATECH e-Handbook's central composite
//! and Box-Behnken designs (section 5.3.3.6, tables 3.23 to 3.32) and to Box and Behnken's (1960)
//! construction.

use statlab_data::doe_design::TwoLevel;
use statlab_data::doe_surface::{
    Alpha, Composite, PointType, SurfaceColumnNames, SurfaceProblem, SurfaceRun, add_surface_worksheet, box_behnken_centers,
    box_behnken_runs, composite_block_choices, composite_centers, composite_cubes, composite_runs,
};
use statlab_data::worksheet::{Value, Worksheet};

fn composite(k: usize, cube_runs: usize, blocks: usize, alpha: Alpha) -> Composite {
    let cube = TwoLevel::of(k, cube_runs).unwrap();
    let (cube_centers, axial_centers) = composite_centers(k, cube_runs, blocks);
    Composite { cube, blocks, cube_centers, axial_centers, alpha, inscribed: false }
}

/// The runs as rows of coded values rounded to 3 decimals, as the e-Handbook prints them, sorted.
fn rows(runs: &[SurfaceRun]) -> Vec<Vec<i64>> {
    let mut rows: Vec<Vec<i64>> = runs.iter().map(|run| run.coded.iter().map(|x| (x * 1000.0).round() as i64).collect()).collect();
    rows.sort();
    rows
}

fn table(text: &str) -> Vec<Vec<i64>> {
    let mut rows: Vec<Vec<i64>> = text
        .lines()
        .map(str::trim)
        .filter(|line| !line.is_empty())
        .map(|line| line.split_whitespace().map(|cell| (cell.parse::<f64>().unwrap() * 1000.0).round() as i64).collect())
        .collect();
    rows.sort();
    rows
}

#[test]
fn rotatable_alpha_is_the_e_handbooks_table_3_23() {
    // (factors, cube runs, α to 3 decimals)
    for (k, runs, alpha) in [(2, 4, 1.414), (3, 8, 1.682), (4, 16, 2.0), (5, 16, 2.0), (5, 32, 2.378), (6, 32, 2.378), (6, 64, 2.828)] {
        let value = composite(k, runs, 1, Alpha::Rotatable).alpha_value().unwrap();
        assert_eq!((value * 1000.0).round() / 1000.0, alpha, "{k} factors in {runs}");
    }
}

#[test]
fn the_three_factor_designs_are_the_e_handbooks_table_3_24() {
    let ccc = composite_runs(&composite(3, 8, 1, Alpha::Rotatable), 1, false, 0).unwrap();
    let expected = "
        -1 -1 -1
        1 -1 -1
        -1 1 -1
        1 1 -1
        -1 -1 1
        1 -1 1
        -1 1 1
        1 1 1
        -1.682 0 0
        1.682 0 0
        0 -1.682 0
        0 1.682 0
        0 0 -1.682
        0 0 1.682
        0 0 0
        0 0 0
        0 0 0
        0 0 0
        0 0 0
        0 0 0";
    assert_eq!(rows(&ccc), table(expected));
    // In the standard order: the cube in the factorial's order, the star points, then the center.
    assert_eq!(ccc[1].coded, [1.0, -1.0, -1.0]);
    assert_eq!(ccc[8].point, PointType::Axial);
    assert!(ccc[14..].iter().all(|run| run.point == PointType::Center));
    let ccf = composite_runs(&composite(3, 8, 1, Alpha::FaceCentered), 1, false, 0).unwrap();
    assert_eq!(rows(&ccf), table(&expected.replace("1.682", "1")));
    // The Box-Behnken design, run for run as the e-Handbook lists it.
    let bbd = box_behnken_runs(3, box_behnken_centers(3), 1, false, false, 0).unwrap();
    let listed: Vec<Vec<f64>> = bbd.iter().map(|run| run.coded.clone()).collect();
    let expected: Vec<Vec<f64>> = [
        [-1, -1, 0],
        [1, -1, 0],
        [-1, 1, 0],
        [1, 1, 0],
        [-1, 0, -1],
        [1, 0, -1],
        [-1, 0, 1],
        [1, 0, 1],
        [0, -1, -1],
        [0, 1, -1],
        [0, -1, 1],
        [0, 1, 1],
        [0, 0, 0],
        [0, 0, 0],
        [0, 0, 0],
    ]
    .iter()
    .map(|row| row.iter().map(|&x| f64::from(x)).collect())
    .collect();
    assert_eq!(listed, expected);
}

#[test]
fn the_settings_are_the_e_handbooks_table_3_25() {
    let names = SurfaceColumnNames { standard: "StdOrder", run: "RunOrder", point: "PtType", blocks: "Blocks" };
    let factors: Vec<(String, f64, f64)> = ["X1", "X2", "X3"].iter().map(|name| (name.to_string(), 10.0, 20.0)).collect();
    let column = |sheet: &Worksheet, j: usize| -> Vec<f64> {
        sheet.columns[j].values.iter().map(|v| if let Some(Value::Number(x)) = v { *x } else { f64::NAN }).collect()
    };
    let round1 = |x: f64| (x * 10.0).round() / 10.0;
    // Circumscribed: the cube at 10 and 20, the star points at 6.6 and 23.4.
    let ccc = composite_runs(&composite(3, 8, 1, Alpha::Rotatable), 1, false, 0).unwrap();
    let sheet = add_surface_worksheet(&Worksheet::default(), &ccc, &factors, &names);
    let x1: Vec<f64> = column(&sheet, 4).into_iter().map(round1).collect();
    assert_eq!(x1, [10., 20., 10., 20., 10., 20., 10., 20., 6.6, 23.4, 15., 15., 15., 15., 15., 15., 15., 15., 15., 15.]);
    assert_eq!(column(&sheet, 2)[..10], [1., 1., 1., 1., 1., 1., 1., 1., -1., -1.]);
    assert_eq!(column(&sheet, 2)[19], 0.0);
    // Inscribed: the star points at 10 and 20, the cube at 12 and 18.
    let cci = composite_runs(&Composite { inscribed: true, ..composite(3, 8, 1, Alpha::Rotatable) }, 1, false, 0).unwrap();
    let sheet = add_surface_worksheet(&Worksheet::default(), &cci, &factors, &names);
    let x2: Vec<f64> = column(&sheet, 5).into_iter().map(f64::round).collect();
    assert_eq!(x2, [12., 12., 18., 18., 12., 12., 18., 18., 15., 15., 10., 20., 15., 15., 15., 15., 15., 15., 15., 15.]);
    assert_eq!(column(&sheet, 5)[10..12], [10.0, 20.0]);
    // Face-centered and Box-Behnken designs take the three levels exactly.
    let bbd = box_behnken_runs(3, 3, 1, false, false, 0).unwrap();
    let sheet = add_surface_worksheet(&Worksheet::default(), &bbd, &factors, &names);
    assert_eq!(column(&sheet, 6), [15., 15., 15., 15., 10., 10., 20., 20., 10., 10., 20., 20., 15., 15., 15.]);
    assert!(column(&sheet, 2)[..12].iter().all(|&point| point == 2.0));
}

#[test]
fn the_run_counts_are_the_e_handbooks_table_3_28() {
    let count = |k, runs| composite_runs(&composite(k, runs, 1, Alpha::Rotatable), 1, false, 0).unwrap().len();
    assert_eq!(
        [count(2, 4), count(3, 8), count(4, 16), count(5, 16), count(5, 32), count(6, 32), count(6, 64)],
        [13, 20, 30, 33, 52, 54, 91]
    );
    let boxes: Vec<usize> = (3..=6).map(|k| box_behnken_runs(k, box_behnken_centers(k), 1, false, false, 0).unwrap().len()).collect();
    assert_eq!(boxes, [15, 27, 46, 54]);
    assert_eq!(box_behnken_runs(7, box_behnken_centers(7), 1, false, false, 0).unwrap().len(), 62);
}

#[test]
fn orthogonal_blocks_are_the_e_handbooks_tables_3_29_to_3_32() {
    // Two factors in two blocks: the cube with 3 center points, the star points at ±1.414214 with 3.
    let two = composite_runs(&composite(2, 4, 2, Alpha::Orthogonal), 1, false, 0).unwrap();
    let blocks: Vec<usize> = two.iter().map(|run| run.block).collect();
    assert_eq!(blocks, [0, 0, 0, 0, 0, 0, 0, 1, 1, 1, 1, 1, 1, 1]);
    assert_eq!(rows(&two[7..11]), table("-1.414214 0\n1.414214 0\n0 -1.414214\n0 1.414214"));
    // Three factors in three blocks: each half of the cube by ABC with 2 center points, α 1.63299.
    let three = composite(3, 8, 3, Alpha::Orthogonal);
    assert_eq!((three.alpha_value().unwrap() * 1e5).round() / 1e5, 1.63299);
    let runs = composite_runs(&three, 1, false, 0).unwrap();
    for block in 0..2 {
        let cube: Vec<&SurfaceRun> = runs.iter().filter(|run| run.block == block && run.point == PointType::Cube).collect();
        assert_eq!(cube.len(), 4);
        let sign = if block == 0 { -1.0 } else { 1.0 };
        assert!(cube.iter().all(|run| run.coded.iter().product::<f64>() == sign));
        assert_eq!(runs.iter().filter(|run| run.block == block && run.point == PointType::Center).count(), 2);
    }
    assert_eq!(runs.iter().filter(|run| run.block == 2).count(), 8);
    // Four factors in three blocks: α 2, the cube split by ABCD.
    let four = composite(4, 16, 3, Alpha::Orthogonal);
    assert_eq!(four.alpha_value(), Some(2.0));
    let runs = composite_runs(&four, 1, false, 0).unwrap();
    assert!(runs.iter().filter(|run| run.block == 0 && run.point == PointType::Cube).all(|run| run.coded.iter().product::<f64>() == -1.0));
    // Five factors in the half fraction, two blocks: 6 center points with the cube, 1 with the star
    // points at ±2.
    let five = Composite { cube_centers: 6, axial_centers: 1, ..composite(5, 16, 2, Alpha::Orthogonal) };
    assert_eq!(five.alpha_value(), Some(2.0));
    let runs = composite_runs(&five, 1, false, 0).unwrap();
    assert_eq!(runs.len(), 33);
    // E = ABCD, as the table's first run −−−−+ shows.
    assert!(runs[..16].iter().all(|run| run.coded[4] == run.coded[..4].iter().product::<f64>()));
}

#[test]
fn every_box_behnken_design_is_balanced_and_orthogonal() {
    for k in 3..=7 {
        let runs = box_behnken_runs(k, 0, 1, false, false, 0).unwrap();
        let column = |j: usize| -> Vec<f64> { runs.iter().map(|run| run.coded[j]).collect() };
        let squares = (0..k).map(|j| column(j).iter().map(|x| x * x).sum::<f64>()).collect::<Vec<_>>();
        for i in 0..k {
            assert_eq!(column(i).iter().sum::<f64>(), 0.0, "{k}: {i}");
            assert_eq!(squares[i], squares[0], "{k}: every factor set alike");
            for j in i + 1..k {
                let cross: f64 = column(i).iter().zip(column(j)).map(|(a, b)| a * b).sum();
                assert_eq!(cross, 0.0, "{k}: {i}, {j}");
                // Every pair of factors appears at ±1 together, so their interaction is estimable.
                assert!(runs.iter().any(|run| run.coded[i] != 0.0 && run.coded[j] != 0.0), "{k}: {i}, {j}");
            }
        }
        // No factor is at ±1 in more than half of the runs, and each set holds 2 or 3 factors.
        assert!(runs.iter().all(|run| (2..=3).contains(&run.coded.iter().filter(|x| **x != 0.0).count())));
    }
}

#[test]
fn offers_the_cubes_and_blocks_a_quadratic_model_allows() {
    assert_eq!(composite_cubes(2), [4]);
    assert_eq!(composite_cubes(5), [16, 32]);
    assert_eq!(composite_cubes(8), [64, 128, 256]);
    assert_eq!(composite_cubes(11), Vec::<usize>::new());
    // A 2³ splits in two (by ABC) but not in four, which would confound a two-factor interaction.
    assert_eq!(composite_block_choices(&TwoLevel::full(3)), [1, 2, 3]);
    assert_eq!(composite_block_choices(&TwoLevel::full(2)), [1, 2]);
    assert_eq!(composite_block_choices(&TwoLevel::full(5)), [1, 2, 3, 5]);
}

#[test]
fn shuffles_within_blocks_and_refuses_what_it_cannot_lay_out() {
    let design = composite(3, 8, 3, Alpha::Orthogonal);
    let a = composite_runs(&design, 2, true, 7).unwrap();
    assert_eq!(a, composite_runs(&design, 2, true, 7).unwrap());
    let blocks: Vec<usize> = a.iter().map(|run| run.block).collect();
    let mut sorted = blocks.clone();
    sorted.sort_unstable();
    assert_eq!(blocks, sorted);
    assert_eq!(*blocks.last().unwrap(), 5);
    assert_ne!(a.iter().map(|run| run.standard).collect::<Vec<_>>(), (0..a.len()).collect::<Vec<_>>());
    assert_eq!(composite_runs(&composite(3, 8, 1, Alpha::Orthogonal), 1, false, 0), Err(SurfaceProblem::Alpha));
    assert_eq!(composite_runs(&composite(3, 8, 1, Alpha::Custom(0.0)), 1, false, 0), Err(SurfaceProblem::Alpha));
    assert_eq!(composite_runs(&composite(3, 8, 5, Alpha::Rotatable), 1, false, 0), Err(SurfaceProblem::Blocks));
    assert_eq!(composite_runs(&composite(3, 8, 1, Alpha::Rotatable), 0, false, 0), Err(SurfaceProblem::Replicates));
    let fraction = Composite { cube: TwoLevel::of(4, 8).unwrap(), ..composite(4, 16, 1, Alpha::Rotatable) };
    assert_eq!(composite_runs(&fraction, 1, false, 0), Err(SurfaceProblem::Cube));
    assert_eq!(box_behnken_runs(8, 3, 1, false, false, 0), Err(SurfaceProblem::Factors));
    assert_eq!(box_behnken_runs(3, 51, 1, false, false, 0), Err(SurfaceProblem::CenterPoints));
}
