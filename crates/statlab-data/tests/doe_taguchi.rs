//! Taguchi's orthogonal arrays (P7h), held to the NIST/SEMATECH e-Handbook's L9, L18, L27 and L36
//! (section 5.3.3.10, in src/analyses/references/nist/designs/taguchi-*.txt), to the rows Phadke
//! prints (Quality Engineering Using Robust Design, 1989, appendix C) and to the interactions
//! their linear graphs give.

use statlab_data::doe_taguchi::{TaguchiArray, add_taguchi_worksheet, interaction_columns};
use statlab_data::worksheet::{Value, Worksheet};

fn rows(array: TaguchiArray) -> Vec<String> {
    array.table().iter().map(|run| run.iter().map(|level| char::from(b'1' + level)).collect()).collect()
}

fn handbook(name: &str) -> Vec<String> {
    let path = format!("{}/../../src/analyses/references/nist/designs/taguchi-{name}.txt", env!("CARGO_MANIFEST_DIR"));
    let text = std::fs::read_to_string(path).expect("the e-Handbook's array");
    text.lines().filter(|line| !line.starts_with('#')).map(|line| line.split_whitespace().collect()).collect()
}

#[test]
fn the_handbook_arrays_are_its_tables() {
    for (array, name) in [(TaguchiArray::L9, "L9"), (TaguchiArray::L18, "L18"), (TaguchiArray::L27, "L27"), (TaguchiArray::L36, "L36")] {
        assert_eq!(rows(array), handbook(name), "{name}");
    }
    // Its L36's first eleven columns hold L12's runs, each three times.
    let l12 = rows(TaguchiArray::L12);
    for (i, run) in handbook("L36").iter().enumerate() {
        assert_eq!(run[..11], l12[i / 3], "L36 run {}", i + 1);
    }
}

#[test]
fn the_small_arrays_are_the_printed_tables() {
    assert_eq!(rows(TaguchiArray::L4), ["111", "122", "212", "221"]);
    assert_eq!(rows(TaguchiArray::L8), ["1111111", "1112222", "1221122", "1222211", "2121212", "2122121", "2211221", "2212112"]);
    assert_eq!(rows(TaguchiArray::L9), ["1111", "1222", "1333", "2123", "2231", "2312", "3132", "3213", "3321"]);
    let l16 = rows(TaguchiArray::L16);
    assert_eq!(l16[1], "111111122222222");
    assert_eq!(l16[2], "111222211112222");
    assert_eq!(l16[8], "212121212121212");
    assert_eq!(l16[15], "221211221121221");
    let l27 = rows(TaguchiArray::L27);
    assert_eq!(l27[1], "1111222222222");
    assert_eq!(l27[3], "1222111222333");
    assert_eq!(l27[9], "2123123123123");
    let l25 = rows(TaguchiArray::L25);
    assert_eq!(l25[5], "212345");
    assert_eq!(l25[6], "223451");
    assert_eq!(l25[24], "554321");
    assert_eq!(rows(TaguchiArray::L18)[9], "21133221");
    assert_eq!(rows(TaguchiArray::L32)[1], "1".repeat(15) + &"2".repeat(16));
}

#[test]
fn interactions_sit_where_the_linear_graphs_put_them() {
    let l8 = TaguchiArray::L8.table();
    assert_eq!(interaction_columns(&l8, 0, 1), [2]);
    assert_eq!(interaction_columns(&l8, 0, 3), [4]);
    assert_eq!(interaction_columns(&l8, 1, 3), [5]);
    assert_eq!(interaction_columns(&l8, 2, 3), [6]);
    let l9 = TaguchiArray::L9.table();
    assert_eq!(interaction_columns(&l9, 0, 1), [2, 3]);
    let l27 = TaguchiArray::L27.table();
    assert_eq!(interaction_columns(&l27, 0, 1), [2, 3]);
    assert_eq!(interaction_columns(&l27, 0, 4), [5, 6]);
    assert_eq!(interaction_columns(&l27, 1, 4), [7, 10]);
    assert_eq!(interaction_columns(&TaguchiArray::L16Four.table(), 0, 1), [2, 3, 4]);
    assert_eq!(interaction_columns(&TaguchiArray::L25.table(), 0, 1), [2, 3, 4, 5]);
    let l12 = TaguchiArray::L12.table();
    assert!((0..11).all(|a| (a + 1..11).all(|b| interaction_columns(&l12, a, b).is_empty())));
    // L18's first two columns' interaction is free of the others; of the rest, only columns 2, 4
    // and 5 hold one another's.
    let l18 = TaguchiArray::L18.table();
    let held: Vec<(usize, usize, Vec<usize>)> = (0..8)
        .flat_map(|a| (a + 1..8).map(move |b| (a, b)))
        .map(|(a, b)| (a, b, interaction_columns(&l18, a, b)))
        .filter(|(_, _, held)| !held.is_empty())
        .collect();
    assert_eq!(held, [(1, 3, vec![4]), (1, 4, vec![3]), (3, 4, vec![1])]);
    assert!(TaguchiArray::L12.spread() && TaguchiArray::L18.spread() && !TaguchiArray::L8.spread());
}

#[test]
fn keys_round_trip() {
    for array in TaguchiArray::ALL {
        assert_eq!(TaguchiArray::parse(array.key()), Some(array));
        assert_eq!(array.columns(), array.levels().len());
    }
    assert_eq!(TaguchiArray::parse("L7"), None);
}

#[test]
fn the_worksheet_takes_each_factor_from_its_column() {
    let table = TaguchiArray::L9.table();
    let number = |x: f64| Value::Number(x);
    let factors = vec![
        ("Height".to_owned(), vec![number(1.3), number(1.25), number(1.2)], 0),
        ("Anvil".to_owned(), vec![Value::Text("I".into()), Value::Text("II".into()), Value::Text("III".into())], 3),
    ];
    let sheet = add_taguchi_worksheet(&Worksheet::default(), &table, &factors);
    assert_eq!(sheet.columns[0].name, "Height");
    assert_eq!(sheet.columns[0].values[3], Some(number(1.25)));
    assert_eq!(sheet.columns[1].values[3], Some(Value::Text("III".into())));
    assert_eq!(sheet.columns[1].values.len(), 9);
}
