//! Clipping lines to a chart's plot area (`src/charts/geometry.test.ts`).

use statlab_report::charts::geometry::{Box, clip_path};

#[test]
fn keeps_a_line_inside_the_box_in_one_piece() {
    // 92.80013443044813 + 1 × (14.161285098113119 − 92.80013443044813) is not 14.161285098113119, so
    // the first segment once ended a hair from where the second began and the line broke in two.
    let area = Box { left: 0.0, right: 100.0, top: 0.0, bottom: 100.0 };
    let points = [[92.800_134_430_448_13, 0.0], [14.161_285_098_113_119, 50.0], [30.0, 60.0]];
    assert_eq!(clip_path(&points, &area), vec![points.to_vec()]);
}
