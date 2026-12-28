//! Marking a learner's answers: what a typed number says, whether it is right, and what the page
//! tells them. Plain functions, which the page runs in WebAssembly (statlab-web's `learn` feature)
//! and the tests natively.

use statlab_data::js;

use crate::Lang;

/// The numbers a learner may mean by what they typed: "1.33", "1,33", "1 250", "12.5 %", "−0.4".
/// Plants in Spanish-speaking countries write decimals both ways, so a lone comma or point before
/// three digits ("1,250") reads both as a thousand and as a decimal, and either may be right.
pub fn readings(text: &str) -> Vec<f64> {
    let text: String = text
        .trim()
        .chars()
        .filter(|c| !c.is_whitespace() && !matches!(c, '\u{a0}' | '\u{202f}' | '$'))
        .map(|c| if matches!(c, '\u{2212}' | '\u{2013}') { '-' } else { c })
        .collect();
    // A unit after the number, such as % or mm, is not part of it.
    let end = text.find(|c: char| !(c.is_ascii_digit() || matches!(c, '-' | '+' | '.' | ','))).unwrap_or(text.len());
    let (number, unit) = text.split_at(end);
    if number.is_empty() || unit.chars().any(|c| c.is_ascii_digit()) {
        return Vec::new();
    }
    let (sign, digits) = match number.as_bytes()[0] {
        b'-' => (-1.0, &number[1..]),
        b'+' => (1.0, &number[1..]),
        _ => (1.0, number),
    };
    if digits.contains(['-', '+']) || !digits.bytes().any(|b| b.is_ascii_digit()) {
        return Vec::new();
    }
    let read = |decimal: Option<char>| -> Option<f64> {
        let (whole, fraction) = match decimal {
            Some(mark) => {
                let at = digits.rfind(mark)?;
                (&digits[..at], &digits[at + 1..])
            }
            None => (digits, ""),
        };
        if !fraction.bytes().all(|b| b.is_ascii_digit()) {
            return None;
        }
        // What separates thousands is the other mark, and leaves groups of three digits after the first.
        if decimal.is_some_and(|mark| whole.contains(mark)) {
            return None;
        }
        let mut groups = whole.split([',', '.']);
        let first = groups.next().unwrap_or("");
        let rest: Vec<&str> = groups.collect();
        if !rest.is_empty() && (first.is_empty() || first.len() > 3 || first.starts_with('0') || rest.iter().any(|group| group.len() != 3))
        {
            return None;
        }
        let value = js::number(&format!("{first}{}.{fraction}0", rest.concat()));
        value.is_finite().then_some(sign * value)
    };
    let mut found = Vec::new();
    let marks: &[Option<char>] = match (digits.contains(','), digits.contains('.')) {
        (true, true) => &[if digits.rfind(',') > digits.rfind('.') { Some(',') } else { Some('.') }],
        (true, false) => &[Some(','), None],
        (false, true) => &[Some('.'), None],
        (false, false) => &[None],
    };
    for mark in marks {
        if let Some(value) = read(*mark)
            && !found.contains(&value)
        {
            found.push(value);
        }
    }
    found
}

/// Whether a value is the answer, within its tolerance (and what a tolerance written in decimal
/// loses in binary).
pub fn is_answer(value: f64, answer: f64, tolerance: f64) -> bool {
    (value - answer).abs() <= tolerance * (1.0 + 1e-9) + answer.abs() * 1e-12
}

/// A number as a page writes it: JavaScript's shortest digits, with a true minus sign.
pub fn shown(value: f64) -> String {
    js::number_to_string(value).replace('-', "\u{2212}")
}

/// What the page says as it marks answers, by key, with `{n}` and `{of}` filled in.
pub fn word(key: &str, lang: Lang, n: usize, of: usize) -> String {
    let (en, es) = match key {
        "right" => ("Right.", "Correcto."),
        "wrong" => ("Not quite.", "No exactamente."),
        "again" => ("Choose again and check.", "Elige otra vez y revisa."),
        "againNumber" => ("Try again.", "Inténtalo de nuevo."),
        "choose" => ("Choose an answer first.", "Primero elige una respuesta."),
        "chooseSome" => ("Choose at least one answer first.", "Primero elige al menos una respuesta."),
        "write" => ("Write a number, such as 1.33 or 1,33.", "Escribe un número, por ejemplo 1.33 o 1,33."),
        "missingOne" => (
            "What you chose is right, but one more answer is right too.",
            "Lo que elegiste es correcto, pero falta otra respuesta correcta.",
        ),
        "missing" => (
            "What you chose is right, but {n} more answers are right too.",
            "Lo que elegiste es correcto, pero faltan otras {n} respuestas correctas.",
        ),
        "score" => ("{n} of {of} right so far.", "{n} de {of} correctas hasta ahora."),
        "all" => ("All {of} right: finished.", "Las {of} correctas: terminado."),
        "before" => ("You have finished this one before, on this computer.", "Ya terminaste este antes, en esta computadora."),
        "beforePart" => ("Last time, on this computer: {n} of {of} right.", "La última vez, en esta computadora: {n} de {of} correctas."),
        "notStarted" => ("Not started", "Sin empezar"),
        "part" => ("{n} of {of} right", "{n} de {of} correctas"),
        "done" => ("Done", "Hecho"),
        "steps" => ("{n} of {of} steps done", "{n} de {of} pasos hechos"),
        "pathDone" => ("All {of} steps done", "Los {of} pasos hechos"),
        "erased" => ("Progress erased on this computer.", "Avance borrado en esta computadora."),
        "undo" => ("Undo", "Deshacer"),
        _ => return key.to_owned(),
    };
    lang.pick(en, es).replace("{n}", &n.to_string()).replace("{of}", &of.to_string())
}

/// The verdict on a question with options, given which are right and which the learner chose.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Verdict {
    /// Nothing chosen yet.
    Empty,
    Right,
    /// Only right options, but not all of them: how many are missing.
    Missing(usize),
    /// The options chosen that are wrong, by position.
    Wrong(Vec<usize>),
}

pub fn mark(right: &[bool], chosen: &[bool]) -> Verdict {
    if !chosen.contains(&true) {
        return Verdict::Empty;
    }
    let wrong: Vec<usize> = chosen.iter().enumerate().filter(|(i, c)| **c && !right.get(*i).is_some_and(|r| *r)).map(|(i, _)| i).collect();
    if !wrong.is_empty() {
        return Verdict::Wrong(wrong);
    }
    let missing = right.iter().zip(chosen).filter(|(r, c)| **r && !**c).count();
    if missing == 0 { Verdict::Right } else { Verdict::Missing(missing) }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_numbers_with_a_decimal_point_or_a_decimal_comma() {
        for (text, expected) in [
            ("1.33", vec![1.33]),
            ("1,33", vec![1.33]),
            (" 12.5 % ", vec![12.5]),
            ("12,5%", vec![12.5]),
            ("-0.4", vec![-0.4]),
            ("\u{2212}0,4", vec![-0.4]),
            ("25", vec![25.0]),
            ("25.02 mm", vec![25.02]),
            ("1,250", vec![1.25, 1250.0]),
            ("1.250", vec![1.25, 1250.0]),
            ("1,234.5", vec![1234.5]),
            ("1.234,5", vec![1234.5]),
            ("1,234,567", vec![1234567.0]),
            ("1 250", vec![1250.0]),
            (".5", vec![0.5]),
            ("5.", vec![5.0]),
            ("0,005", vec![0.005]),
            ("+3", vec![3.0]),
        ] {
            assert_eq!(readings(text), expected, "{text}");
        }
    }

    #[test]
    fn does_not_guess_at_what_is_not_a_number() {
        for text in ["", "  ", "abc", "-", ".", "1-2", "1.2.3", "12 of 25", "mm 3", "--4", "1,23,4"] {
            assert_eq!(readings(text), Vec::<f64>::new(), "{text}");
        }
    }

    #[test]
    fn takes_an_answer_within_its_tolerance() {
        assert!(is_answer(1.34, 1.33, 0.01));
        assert!(is_answer(1.32, 1.33, 0.01));
        assert!(!is_answer(1.35, 1.33, 0.01));
        assert!(is_answer(0.3, 0.1 + 0.2, 0.0));
        assert!(!is_answer(f64::NAN, 1.0, 1.0));
    }

    #[test]
    fn marks_options() {
        assert_eq!(mark(&[true, false], &[false, false]), Verdict::Empty);
        assert_eq!(mark(&[true, false], &[true, false]), Verdict::Right);
        assert_eq!(mark(&[true, false, true], &[true, false, false]), Verdict::Missing(1));
        assert_eq!(mark(&[true, false, true], &[true, true, false]), Verdict::Wrong(vec![1]));
        assert_eq!(mark(&[true, false, true], &[true, false, true]), Verdict::Right);
    }

    #[test]
    fn says_it_in_both_languages() {
        assert_eq!(word("score", Lang::En, 2, 4), "2 of 4 right so far.");
        assert_eq!(word("score", Lang::Es, 2, 4), "2 de 4 correctas hasta ahora.");
    }
}
