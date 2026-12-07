//! `new Intl.NumberFormat('en-US' | 'es-MX').format(value)`, as the file for AI assistants writes
//! its limits: the shortest digits that read back as the value (as ICU takes a double), rounded
//! half away from zero to at most three decimals, thousands grouped by three. US English and
//! Mexican Spanish write numbers alike: a comma between groups of three, from 1,000 on, and a
//! point before the decimals; the infinities are ∞ with their sign. The differential test holds
//! this to Node's `Intl`.

use statlab_data::js;

use crate::i18n::Lang;

/// The most decimals the default number format shows.
const MAX_FRACTION: usize = 3;

struct Symbols {
    group: char,
    decimal: char,
}

fn symbols(lang: Lang) -> Symbols {
    match lang {
        // en-US and es-MX
        Lang::En | Lang::Es => Symbols { group: ',', decimal: '.' },
    }
}

/// The shortest decimal digits of a finite `x`, without sign, and the power of ten of the first.
fn digits(x: f64) -> (Vec<u8>, i32) {
    let text = js::to_exponential(x.abs());
    let (mantissa, exponent) = text.split_once('e').unwrap_or((&text, "0"));
    let digits = mantissa.bytes().filter(u8::is_ascii_digit).map(|b| b - b'0').collect();
    (digits, exponent.parse().unwrap_or(0))
}

/// `Intl.NumberFormat(locale).format(value)` for the example's locale of `lang`.
pub fn format_number(value: f64, lang: Lang) -> String {
    let Symbols { group, decimal } = symbols(lang);
    let sign = if value.is_sign_negative() && !value.is_nan() { "-" } else { "" };
    if value.is_nan() {
        return "NaN".to_owned();
    }
    if value.is_infinite() {
        return format!("{sign}∞");
    }
    // The digits as a whole part and a fraction of at most MAX_FRACTION decimals, rounded half up in magnitude.
    let (whole, fraction) = if value == 0.0 {
        (vec![0], Vec::new())
    } else {
        let (digits, exponent) = digits(value);
        // The value is 0.d1d2… × 10^(exponent + 1): place every digit at its power of ten.
        let point = exponent + 1;
        let mut whole: Vec<u8> = Vec::new();
        let mut fraction: Vec<u8> = Vec::new();
        if point > 0 {
            for i in 0..point as usize {
                whole.push(*digits.get(i).unwrap_or(&0));
            }
            fraction.extend(digits.iter().skip(point as usize));
        } else {
            whole.push(0);
            fraction.extend(std::iter::repeat_n(0, (-point) as usize));
            fraction.extend(&digits);
        }
        let round_up = fraction.get(MAX_FRACTION).is_some_and(|&d| d >= 5);
        fraction.truncate(MAX_FRACTION);
        if round_up {
            // Carry through the fraction, then the whole part.
            let mut carry = true;
            for d in fraction.iter_mut().rev() {
                if *d == 9 {
                    *d = 0;
                } else {
                    *d += 1;
                    carry = false;
                    break;
                }
            }
            if carry {
                for d in whole.iter_mut().rev() {
                    if *d == 9 {
                        *d = 0;
                    } else {
                        *d += 1;
                        carry = false;
                        break;
                    }
                }
                if carry {
                    whole.insert(0, 1);
                }
            }
        }
        while fraction.last() == Some(&0) {
            fraction.pop();
        }
        (whole, fraction)
    };
    let mut out = String::from(sign);
    for (i, d) in whole.iter().enumerate() {
        if i > 0 && (whole.len() - i) % 3 == 0 {
            out.push(group);
        }
        out.push(char::from(b'0' + d));
    }
    if !fraction.is_empty() {
        out.push(decimal);
        out.extend(fraction.iter().map(|d| char::from(b'0' + d)));
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn writes_numbers_as_intl_does() {
        for lang in [Lang::En, Lang::Es] {
            assert_eq!(format_number(1000.0, lang), "1,000");
            assert_eq!(format_number(2_000_000.0, lang), "2,000,000");
            assert_eq!(format_number(12345.6789, lang), "12,345.679");
            assert_eq!(format_number(1.0005, lang), "1.001");
            assert_eq!(format_number(999_999.999_5, lang), "1,000,000");
            assert_eq!(format_number(-0.0001, lang), "-0");
            assert_eq!(format_number(-0.0, lang), "-0");
            assert_eq!(format_number(1e-7, lang), "0");
            assert_eq!(format_number(1e21, lang), "1,000,000,000,000,000,000,000");
            assert_eq!(format_number(f64::NEG_INFINITY, lang), "-∞");
            assert_eq!(format_number(f64::NAN, lang), "NaN");
        }
    }
}
