//! Taguchi designs (P7h): the orthogonal arrays Taguchi tabulates (System of Experimental Design,
//! 1987; Phadke, Quality Engineering Using Robust Design, 1989, appendix C), each in its standard
//! row and column order, so a design reads as the published table does.
//!
//! - The 2-level arrays L4, L8, L16 and L32 are the full factorials in 2, 3, 4 and 5 basic
//!   columns with every interaction column between them: column c (from 1) is the sum modulo 2 of
//!   the basic columns its binary digits name, its lowest digit the slowest-changing basic column.
//! - The 3-level L9 and L27 and the 5-level L25 are the Galois-field arrays: each column a linear
//!   form in the basic columns modulo 3 or 5, in Taguchi's order (L9: a, b, a + b, 2a + b).
//! - The 4-level L16 is written out, as are the Plackett-Burman L12 and the mixed L18 (one 2-level
//!   column and seven 3-level ones) and L36 (eleven and twelve), as the NIST/SEMATECH e-Handbook
//!   prints them (section 5.3.3.10), whose interactions are mostly spread thinly over the other
//!   columns rather than held by any one.
//!
//! An interaction of two columns is held by every other column that is a function of the pair,
//! found from the array itself: so the preview can say when a factor's column also carries the
//! interaction of two others.

use crate::operations::store_column;
use crate::worksheet::{Column, ColumnType, Value, Worksheet, used_column_count};

/// The orthogonal arrays StatLab offers, in the order the dialog lists them.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TaguchiArray {
    L4,
    L8,
    L12,
    L16,
    L32,
    L9,
    L27,
    L16Four,
    L25,
    L18,
    L36,
}

impl TaguchiArray {
    pub const ALL: [TaguchiArray; 11] = [
        TaguchiArray::L4,
        TaguchiArray::L8,
        TaguchiArray::L12,
        TaguchiArray::L16,
        TaguchiArray::L32,
        TaguchiArray::L9,
        TaguchiArray::L27,
        TaguchiArray::L16Four,
        TaguchiArray::L25,
        TaguchiArray::L18,
        TaguchiArray::L36,
    ];

    /// The array's key in settings and recipes.
    pub fn key(self) -> &'static str {
        match self {
            TaguchiArray::L4 => "L4",
            TaguchiArray::L8 => "L8",
            TaguchiArray::L12 => "L12",
            TaguchiArray::L16 => "L16",
            TaguchiArray::L32 => "L32",
            TaguchiArray::L9 => "L9",
            TaguchiArray::L27 => "L27",
            TaguchiArray::L16Four => "L16-4",
            TaguchiArray::L25 => "L25",
            TaguchiArray::L18 => "L18",
            TaguchiArray::L36 => "L36",
        }
    }

    pub fn parse(key: &str) -> Option<Self> {
        TaguchiArray::ALL.into_iter().find(|array| array.key() == key)
    }

    /// Its name as tables print it: L8 (2⁷), L18 (2¹ 3⁷).
    pub fn label(self) -> &'static str {
        match self {
            TaguchiArray::L4 => "L4 (2³)",
            TaguchiArray::L8 => "L8 (2⁷)",
            TaguchiArray::L12 => "L12 (2¹¹)",
            TaguchiArray::L16 => "L16 (2¹⁵)",
            TaguchiArray::L32 => "L32 (2³¹)",
            TaguchiArray::L9 => "L9 (3⁴)",
            TaguchiArray::L27 => "L27 (3¹³)",
            TaguchiArray::L16Four => "L16 (4⁵)",
            TaguchiArray::L25 => "L25 (5⁶)",
            TaguchiArray::L18 => "L18 (2¹ 3⁷)",
            TaguchiArray::L36 => "L36 (2¹¹ 3¹²)",
        }
    }

    pub fn runs(self) -> usize {
        match self {
            TaguchiArray::L4 => 4,
            TaguchiArray::L8 => 8,
            TaguchiArray::L9 => 9,
            TaguchiArray::L12 => 12,
            TaguchiArray::L16 | TaguchiArray::L16Four => 16,
            TaguchiArray::L18 => 18,
            TaguchiArray::L25 => 25,
            TaguchiArray::L27 => 27,
            TaguchiArray::L32 => 32,
            TaguchiArray::L36 => 36,
        }
    }

    /// Each column's number of levels.
    pub fn levels(self) -> Vec<usize> {
        match self {
            TaguchiArray::L4 => vec![2; 3],
            TaguchiArray::L8 => vec![2; 7],
            TaguchiArray::L12 => vec![2; 11],
            TaguchiArray::L16 => vec![2; 15],
            TaguchiArray::L32 => vec![2; 31],
            TaguchiArray::L9 => vec![3; 4],
            TaguchiArray::L27 => vec![3; 13],
            TaguchiArray::L16Four => vec![4; 5],
            TaguchiArray::L25 => vec![5; 6],
            TaguchiArray::L18 => std::iter::once(2).chain(std::iter::repeat_n(3, 7)).collect(),
            TaguchiArray::L36 => std::iter::repeat_n(2, 11).chain(std::iter::repeat_n(3, 12)).collect(),
        }
    }

    pub fn columns(self) -> usize {
        self.levels().len()
    }

    /// Whether interactions are spread over every column rather than held by some.
    pub fn spread(self) -> bool {
        matches!(self, TaguchiArray::L12 | TaguchiArray::L18 | TaguchiArray::L36)
    }

    /// The array: each run's level in each column, from 0.
    pub fn table(self) -> Vec<Vec<u8>> {
        match self {
            TaguchiArray::L4 => two_level(2),
            TaguchiArray::L8 => two_level(3),
            TaguchiArray::L16 => two_level(4),
            TaguchiArray::L32 => two_level(5),
            TaguchiArray::L9 => galois(3, &[[1, 0, 0], [0, 1, 0], [1, 1, 0], [2, 1, 0]], 2),
            TaguchiArray::L27 => galois(
                3,
                &[
                    [1, 0, 0],
                    [0, 1, 0],
                    [1, 1, 0],
                    [2, 1, 0],
                    [0, 0, 1],
                    [1, 0, 1],
                    [2, 0, 1],
                    [0, 1, 1],
                    [1, 1, 1],
                    [2, 1, 1],
                    [0, 2, 1],
                    [1, 2, 1],
                    [2, 2, 1],
                ],
                3,
            ),
            TaguchiArray::L25 => galois(5, &[[1, 0, 0], [0, 1, 0], [1, 1, 0], [2, 1, 0], [3, 1, 0], [4, 1, 0]], 2),
            TaguchiArray::L12 => written(L12),
            TaguchiArray::L16Four => written(L16_FOUR),
            TaguchiArray::L18 => written(L18),
            TaguchiArray::L36 => written(L36),
        }
    }
}

/// The 2-level array of 2^m runs and 2^m − 1 columns: run r's level in column c is the parity of
/// the basic columns c names, the lowest binary digit of c the slowest-changing one (r's highest).
fn two_level(m: u32) -> Vec<Vec<u8>> {
    let runs = 1usize << m;
    (0..runs)
        .map(|r| {
            (1..runs)
                .map(|c| {
                    let named = (0..m).filter(|&j| c >> j & 1 == 1).filter(|&j| r >> (m - 1 - j) & 1 == 1).count();
                    (named % 2) as u8
                })
                .collect()
        })
        .collect()
}

/// The array over GF(p) whose runs are every value of `basic` digits (the first changing slowest)
/// and whose columns are the linear forms given, coefficients of the digits in order.
fn galois(p: usize, forms: &[[usize; 3]], basic: u32) -> Vec<Vec<u8>> {
    let runs = p.pow(basic);
    (0..runs)
        .map(|r| {
            let digits: Vec<usize> = (0..basic as usize).map(|j| r / p.pow(basic - 1 - j as u32) % p).collect();
            forms.iter().map(|form| (digits.iter().zip(form).map(|(d, u)| d * u).sum::<usize>() % p) as u8).collect()
        })
        .collect()
}

fn written(rows: &[&str]) -> Vec<Vec<u8>> {
    rows.iter().map(|row| row.bytes().map(|b| b - b'1').collect()).collect()
}

/// Taguchi's L12 (Phadke, table C.4; the e-Handbook's L36 repeats it in its first eleven columns).
const L12: &[&str] = &[
    "11111111111",
    "11111222222",
    "11222111222",
    "12122122112",
    "12212212121",
    "12221221211",
    "21221122121",
    "21212221112",
    "21122212211",
    "22211112212",
    "22121211122",
    "22112121221",
];

/// Taguchi's L16 of five 4-level columns.
const L16_FOUR: &[&str] = &[
    "11111", "12222", "13333", "14444", "21234", "22143", "23412", "24321", "31342", "32431", "33124", "34213", "41423", "42314", "43241",
    "44132",
];

/// Taguchi's L18: one 2-level column and seven 3-level ones, as the NIST/SEMATECH e-Handbook
/// prints it (section 5.3.3.10).
const L18: &[&str] = &[
    "11111111", "11222222", "11333333", "12112233", "12223311", "12331122", "13121323", "13232131", "13313212", "21133221", "21211332",
    "21322113", "22123132", "22231213", "22312321", "23132312", "23213123", "23321231",
];

/// The e-Handbook's L36: eleven 2-level columns (L12's, each run three times) and twelve 3-level ones.
const L36: &[&str] = &[
    "11111111111111111111111",
    "11111111111222222222222",
    "11111111111333333333333",
    "11111222222111122223333",
    "11111222222222233331111",
    "11111222222333311112222",
    "11222111222112312331223",
    "11222111222223123112331",
    "11222111222331231223112",
    "12122122112113213232132",
    "12122122112221321313213",
    "12122122112332132121321",
    "12212212121123132133212",
    "12212212121231213211323",
    "12212212121312321322131",
    "12221221211123211323321",
    "12221221211231322131132",
    "12221221211312133212213",
    "21221122121121333122123",
    "21221122121232111233231",
    "21221122121313222311312",
    "21212221112122331211332",
    "21212221112233112322113",
    "21212221112311223133221",
    "21122212211132123313122",
    "21122212211213231121233",
    "21122212211321312232311",
    "22211112212132221132313",
    "22211112212213332213121",
    "22211112212321113321232",
    "22121211122133323221211",
    "22121211122211131332322",
    "22121211122322212113133",
    "22112121221131232312231",
    "22112121221212313123312",
    "22112121221323121231123",
];

/// The other columns of `array` that hold the interaction of columns `a` and `b` (from 0): those
/// whose level is a function of the pair's.
pub fn interaction_columns(table: &[Vec<u8>], a: usize, b: usize) -> Vec<usize> {
    let columns = table.first().map_or(0, Vec::len);
    (0..columns)
        .filter(|&c| c != a && c != b)
        .filter(|&c| {
            let mut seen: Vec<((u8, u8), u8)> = Vec::new();
            table.iter().all(|run| {
                let key = (run[a], run[b]);
                match seen.iter().find(|(k, _)| *k == key) {
                    Some((_, level)) => *level == run[c],
                    None => {
                        seen.push((key, run[c]));
                        true
                    }
                }
            })
        })
        .collect()
}

/// The worksheet with the design's factors in new columns after its last used one, each
/// factor's level from its column of the array, in the array's order of runs.
pub fn add_taguchi_worksheet(worksheet: &Worksheet, table: &[Vec<u8>], factors: &[(String, Vec<Value>, usize)]) -> Worksheet {
    let columns: Vec<Column> = factors
        .iter()
        .map(|(name, levels, column)| {
            let kind = if levels.iter().any(|value| matches!(value, Value::Text(_))) { ColumnType::Text } else { ColumnType::Numeric };
            let values = table.iter().map(|run| levels.get(usize::from(run[*column])).cloned()).collect();
            Column { name: name.clone(), kind, values }
        })
        .collect();
    let at = used_column_count(worksheet);
    columns.into_iter().enumerate().fold(worksheet.clone(), |sheet, (j, column)| store_column(&sheet, at + j, column))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_array_is_orthogonal() {
        for array in TaguchiArray::ALL {
            let table = array.table();
            let levels = array.levels();
            assert_eq!(table.len(), array.runs(), "{}", array.label());
            assert!(table.iter().all(|run| run.len() == levels.len()));
            assert!(table[0].iter().all(|&level| level == 0), "{} starts with every column at level 1", array.label());
            for a in 0..levels.len() {
                for b in a + 1..levels.len() {
                    let each = array.runs() / (levels[a] * levels[b]);
                    for x in 0..levels[a] as u8 {
                        for y in 0..levels[b] as u8 {
                            let count = table.iter().filter(|run| run[a] == x && run[b] == y).count();
                            assert_eq!(count, each, "{} columns {} and {}", array.label(), a + 1, b + 1);
                        }
                    }
                }
            }
        }
    }
}
