//! What v1's TypeScript takes from JavaScript itself, so its translation gives the same text and
//! the same numbers: `String(number)`, `toPrecision`, `toFixed` and `toExponential` (whose exact
//! ties round up, away from zero), `Number(text)`, `Math.round` (ties toward +∞), `**`,
//! `Math.min` and `Math.max`, the whitespace `trim` and `\s` know, UTF-16 lengths and slices, and
//! the arithmetic of UTC `Date`s. Exponentials, logarithms and trigonometry come from the `libm`
//! crate, a port of the fdlibm that V8's `Math` also ports.

/// `String(x)`: the shortest digits that read back as `x`, laid out as ECMAScript's
/// Number::toString does (plain from 1e-6 up to 1e21, otherwise `1.5e-7`, `1e+21`).
pub fn number_to_string(x: f64) -> String {
    if x.is_nan() {
        return "NaN".to_owned();
    }
    if x == 0.0 {
        return "0".to_owned();
    }
    if x.is_infinite() {
        return if x > 0.0 { "Infinity" } else { "-Infinity" }.to_owned();
    }
    let (digits, exponent) = shortest(x.abs());
    let mut text = String::with_capacity(digits.len() + 8);
    if x < 0.0 {
        text.push('-');
    }
    lay_out(&mut text, &digits, exponent + 1);
    text
}

/// The shortest decimal digits of a positive finite `x`, and the power of ten of the first. When
/// two such digit strings are equally near `x`, the even one, as ECMAScript recommends and V8
/// does (`String(1000000000000000.2)`, whose double is …000.25); Rust's own pick may be the odd.
fn shortest(x: f64) -> (Vec<u8>, i32) {
    let (digits, exponent) = split_exponential(&format!("{x:e}"));
    let k = digits.len();
    // A tie needs `x` to be exactly the k digits and a 5. One more digit, rounded, shows whether
    // it may be; the exact digits settle it.
    let (near, near_exponent) = split_exponential(&format!("{x:.k$e}"));
    if near.last() != Some(&5) || near_exponent != exponent {
        return (digits, exponent);
    }
    let (exact, _) = split_exponential(&format!("{x:.1100e}"));
    let significant = exact.iter().rposition(|&d| d != 0).map_or(0, |last| last + 1);
    if significant != k + 1 || exact[k] != 5 {
        return (digits, exponent);
    }
    let below = exact[..k].to_vec();
    let mut above = below.clone();
    let mut i = k;
    while i > 0 && above[i - 1] == 9 {
        above[i - 1] = 0;
        i -= 1;
    }
    if i == 0 {
        return (digits, exponent);
    }
    above[i - 1] += 1;
    let even = if below[k - 1] % 2 == 0 { below } else { above };
    let text: String = even.iter().map(|d| char::from(b'0' + d)).collect();
    let reads_back = format!("{}.{}e{exponent}", &text[..1], &text[1..]).parse::<f64>().is_ok_and(|y| y == x);
    if reads_back {
        // Trailing zeros (from a carry) are not digits Number::toString writes.
        let last = even.iter().rposition(|&d| d != 0).map_or(1, |p| p + 1);
        (even[..last].to_vec(), exponent)
    } else {
        (digits, exponent)
    }
}

/// Digits and exponent of Rust's `d.ddde±x` text.
fn split_exponential(text: &str) -> (Vec<u8>, i32) {
    let (mantissa, exponent) = text.split_once('e').unwrap_or((text, "0"));
    let digits = mantissa.bytes().filter(u8::is_ascii_digit).map(|d| d - b'0').collect();
    (digits, exponent.parse().unwrap_or(0))
}

/// Number::toString's layout of `k` digits whose value is 0.d₁d₂…dₖ × 10ⁿ.
fn lay_out(text: &mut String, digits: &[u8], n: i32) {
    let k = digits.len() as i32;
    let push = |text: &mut String, ds: &[u8]| text.extend(ds.iter().map(|d| char::from(b'0' + d)));
    if k <= n && n <= 21 {
        push(text, digits);
        text.extend(std::iter::repeat_n('0', (n - k) as usize));
    } else if 0 < n && n <= 21 {
        push(text, &digits[..n as usize]);
        text.push('.');
        push(text, &digits[n as usize..]);
    } else if -6 < n && n <= 0 {
        text.push_str("0.");
        text.extend(std::iter::repeat_n('0', (-n) as usize));
        push(text, digits);
    } else {
        push(text, &digits[..1]);
        if k > 1 {
            text.push('.');
            push(text, &digits[1..]);
        }
        let e = n - 1;
        text.push('e');
        text.push(if e < 0 { '-' } else { '+' });
        text.push_str(&e.unsigned_abs().to_string());
    }
}

/// Round the exact decimal digits of `x`, written by `exact(precision)` with `keep + 25` digits
/// after the rounding place, to `keep` digits, an exact half rounding up as JavaScript's
/// `toPrecision` and `toFixed` do. `exact` gives Rust's correctly rounded digits; only when those
/// read as an exact half are the full digits (`exact(1100)`, past the 767 a double can have)
/// asked for, since rounding twice can make a half where there was none.
fn round_half_up(digits: &[u8], keep: usize, full: impl FnOnce() -> Vec<u8>) -> (Vec<u8>, bool) {
    let mut kept = digits[..keep].to_vec();
    let up = match digits.get(keep).copied().unwrap_or(0) {
        d if d > 5 => true,
        d if d < 5 => false,
        _ => {
            if digits[keep + 1..].iter().any(|&d| d != 0) {
                true
            } else {
                // Rust's rounding made this half either from exactly a half, which rounds up, or
                // from just below one, whose exact digit there is a 4.
                full().get(keep).is_some_and(|&d| d >= 5)
            }
        }
    };
    let mut carried = false;
    if up {
        let mut i = kept.len();
        loop {
            if i == 0 {
                kept.insert(0, 1);
                carried = true;
                break;
            }
            i -= 1;
            if kept[i] == 9 {
                kept[i] = 0;
            } else {
                kept[i] += 1;
                break;
            }
        }
    }
    (kept, carried)
}

/// `Number(x.toPrecision(p)).toString()`, for p from 1 to 15: the number rounded to `p`
/// significant digits, written as JavaScript writes it back.
///
/// When the shortest digits of a normal `x` number `p` or fewer, they are the answer without
/// rounding anything: they lie within half a unit in the last place of `x` (at most 2⁻⁵³·x), and
/// the `p`-digit values nearest `x` are more than 5·10⁻¹⁶·x away on either side, so those digits
/// are the one `p`-digit value `toPrecision` can give, and it reads back as `x`. This skips the
/// exact digits `to_precision` writes out, which made copying 100,000 rows take seconds.
pub fn to_precision_number(x: f64, p: usize) -> String {
    debug_assert!((1..=15).contains(&p));
    if x.is_finite() && x.abs() >= f64::MIN_POSITIVE {
        let (digits, exponent) = shortest(x.abs());
        if digits.len() <= p {
            let mut text = String::with_capacity(digits.len() + 8);
            if x < 0.0 {
                text.push('-');
            }
            lay_out(&mut text, &digits, exponent + 1);
            return text;
        }
    }
    number_to_string(number(&to_precision(x, p)))
}

/// `x.toPrecision(p)`, for p from 1 to 100.
pub fn to_precision(x: f64, p: usize) -> String {
    if !x.is_finite() {
        return number_to_string(x);
    }
    let sign = if x < 0.0 { "-" } else { "" };
    let ax = x.abs();
    let (digits, e) = if ax == 0.0 {
        (vec![0; p], 0)
    } else {
        let (digits, e) = split_exponential(&format!("{ax:.*e}", p - 1 + 25));
        let (mut kept, carried) = round_half_up(&digits, p, || {
            let (all, all_e) = split_exponential(&format!("{ax:.1100e}"));
            // The full digits start at the same power of ten unless Rust's shorter rounding
            // carried into a new digit, and then they are no half.
            if all_e == e { all } else { vec![0] }
        });
        if carried {
            kept.truncate(p);
        }
        (kept, e + i32::from(carried))
    };
    let mut text = String::from(sign);
    let p = p as i32;
    let push = |text: &mut String, ds: &[u8]| text.extend(ds.iter().map(|d| char::from(b'0' + d)));
    if e < -6 || e >= p {
        push(&mut text, &digits[..1]);
        if p > 1 {
            text.push('.');
            push(&mut text, &digits[1..]);
        }
        text.push('e');
        text.push(if e < 0 { '-' } else { '+' });
        text.push_str(&e.unsigned_abs().to_string());
    } else if e == p - 1 {
        push(&mut text, &digits);
    } else if e >= 0 {
        push(&mut text, &digits[..=e as usize]);
        text.push('.');
        push(&mut text, &digits[e as usize + 1..]);
    } else {
        text.push_str("0.");
        text.extend(std::iter::repeat_n('0', (-(e + 1)) as usize));
        push(&mut text, &digits);
    }
    text
}

/// `x.toFixed(f)`, for f from 0 to 100.
pub fn to_fixed(x: f64, f: usize) -> String {
    if x.is_nan() {
        return "NaN".to_owned();
    }
    if x.abs() >= 1e21 {
        return number_to_string(x);
    }
    let sign = if x < 0.0 { "-" } else { "" };
    let ax = x.abs();
    let split = |text: &str| -> (Vec<u8>, usize) {
        let (whole, fraction) = text.split_once('.').unwrap_or((text, ""));
        let digits = whole.bytes().chain(fraction.bytes()).map(|d| d - b'0').collect();
        (digits, whole.len())
    };
    let (digits, whole) = split(&format!("{ax:.*}", f + 25));
    let (mut kept, carried) = round_half_up(&digits, whole + f, || {
        let (all, all_whole) = split(&format!("{ax:.1100}"));
        if all_whole == whole { all } else { vec![0] }
    });
    let whole = whole + usize::from(carried);
    if carried {
        kept.truncate(whole + f);
    }
    let mut text = String::from(sign);
    text.extend(kept[..whole].iter().map(|d| char::from(b'0' + d)));
    if f > 0 {
        text.push('.');
        text.extend(kept[whole..].iter().map(|d| char::from(b'0' + d)));
    }
    text
}

/// `x.toExponential()`: the shortest digits, as `1.5e-7` or `2e+0`.
pub fn to_exponential(x: f64) -> String {
    if !x.is_finite() {
        return number_to_string(x);
    }
    let sign = if x < 0.0 { "-" } else { "" };
    let (digits, e) = if x == 0.0 { (vec![0], 0) } else { shortest(x.abs()) };
    let mut text = String::from(sign);
    text.push(char::from(b'0' + digits[0]));
    if digits.len() > 1 {
        text.push('.');
        text.extend(digits[1..].iter().map(|d| char::from(b'0' + d)));
    }
    text.push('e');
    text.push(if e < 0 { '-' } else { '+' });
    text.push_str(&e.unsigned_abs().to_string());
    text
}

/// `Number(text)` for decimal text: blank is 0, `Infinity` with a sign is infinite, and anything
/// else that is not a decimal number (with an optional exponent) is NaN.
pub fn number(text: &str) -> f64 {
    let s = trim(text);
    if s.is_empty() {
        return 0.0;
    }
    // 0x1F, 0o17 and 0b11, unsigned only.
    let radix = match s.get(..2) {
        Some("0x" | "0X") => 16,
        Some("0o" | "0O") => 8,
        Some("0b" | "0B") => 2,
        _ => 0,
    };
    if radix != 0 {
        return non_decimal(&s[2..], radix);
    }
    let unsigned = s.strip_prefix(['+', '-']).unwrap_or(s);
    if unsigned == "Infinity" {
        return if s.starts_with('-') { f64::NEG_INFINITY } else { f64::INFINITY };
    }
    if is_decimal(unsigned) { s.parse().unwrap_or(f64::NAN) } else { f64::NAN }
}

/// The digits of a hexadecimal, octal or binary literal, rounded to the nearest double (ties to
/// even), as `Number` reads them; NaN without digits or with a digit outside the radix.
pub(crate) fn non_decimal(digits: &str, radix: u32) -> f64 {
    if digits.is_empty() {
        return f64::NAN;
    }
    let width = radix.trailing_zeros();
    let mut bits: Vec<bool> = Vec::with_capacity(digits.len() * width as usize);
    for c in digits.chars() {
        let Some(digit) = c.to_digit(radix) else { return f64::NAN };
        bits.extend((0..width).rev().map(|k| digit >> k & 1 == 1));
    }
    let Some(first) = bits.iter().position(|&bit| bit) else { return 0.0 };
    let bits = &bits[first..];
    let exponent = bits.len() as i32 - 1;
    // The leading 53 bits, then round half to even on the rest.
    let mut mantissa: u64 = 0;
    for &bit in bits.iter().take(53) {
        mantissa = mantissa << 1 | u64::from(bit);
    }
    let kept = bits.len().min(53);
    if bits.len() > 53 {
        let half = bits[53];
        let rest = bits[54..].iter().any(|&bit| bit);
        if half && (rest || mantissa & 1 == 1) {
            mantissa += 1;
        }
    }
    mantissa as f64 * 2f64.powi(exponent + 1 - kept as i32)
}

/// Digits with an optional point (`1`, `1.`, `.5`, `1.5`) and an optional exponent.
fn is_decimal(s: &str) -> bool {
    let bytes = s.as_bytes();
    let mut i = 0;
    let digits = |i: &mut usize| {
        let start = *i;
        while *i < bytes.len() && bytes[*i].is_ascii_digit() {
            *i += 1;
        }
        *i - start
    };
    let mut count = digits(&mut i);
    if i < bytes.len() && bytes[i] == b'.' {
        i += 1;
        count += digits(&mut i);
    }
    if count == 0 {
        return false;
    }
    if i < bytes.len() && (bytes[i] == b'e' || bytes[i] == b'E') {
        i += 1;
        if i < bytes.len() && (bytes[i] == b'+' || bytes[i] == b'-') {
            i += 1;
        }
        if digits(&mut i) == 0 {
            return false;
        }
    }
    i == bytes.len()
}

/// `Math.round`: the nearest integer, halves toward +∞, keeping a negative zero.
pub fn round(x: f64) -> f64 {
    if !x.is_finite() || x == x.trunc() {
        return x;
    }
    let floor = x.floor();
    let rounded = if x - floor >= 0.5 { floor + 1.0 } else { floor };
    if rounded == 0.0 && x < 0.0 { -0.0 } else { rounded }
}

/// `Math.sign`.
pub fn sign(x: f64) -> f64 {
    if x.is_nan() || x == 0.0 {
        x
    } else if x > 0.0 {
        1.0
    } else {
        -1.0
    }
}

/// `Math.exp`: fdlibm's exp, as V8's, which returns `Math.E` itself at 1, where fdlibm is 1 ulp
/// high (V8's `base/ieee754.cc`).
pub fn exp(x: f64) -> f64 {
    if x == 1.0 { std::f64::consts::E } else { libm::exp(x) }
}

/// `x ** y` and `Math.pow`: fdlibm's pow, except that ±1 to an infinite power, and anything to
/// a NaN power, is NaN in JavaScript.
pub fn pow(x: f64, y: f64) -> f64 {
    if y.is_nan() || (x.abs() == 1.0 && y.is_infinite()) {
        return f64::NAN;
    }
    libm::pow(x, y)
}

/// `Math.min(a, b)`: NaN wins, and −0 is below +0.
pub fn min(a: f64, b: f64) -> f64 {
    if a.is_nan() || b.is_nan() {
        f64::NAN
    } else if a == b {
        if a.is_sign_negative() { a } else { b }
    } else if a < b {
        a
    } else {
        b
    }
}

/// `Math.max(a, b)`: NaN wins, and +0 is above −0.
pub fn max(a: f64, b: f64) -> f64 {
    if a.is_nan() || b.is_nan() {
        f64::NAN
    } else if a == b {
        if a.is_sign_negative() { b } else { a }
    } else if a > b {
        a
    } else {
        b
    }
}

/// `ToIntegerOrInfinity`: toward zero, with NaN as 0.
pub fn to_integer(x: f64) -> f64 {
    if x.is_nan() { 0.0 } else { x.trunc() + 0.0 }
}

/// The white space JavaScript's `trim` and `\s` know: its WhiteSpace (with U+FEFF and the Zs
/// spaces) and LineTerminator, which differ from Rust's `char::is_whitespace` at U+0085 and
/// U+FEFF.
pub fn is_space(c: char) -> bool {
    matches!(
        c,
        '\t' | '\n' | '\u{0B}' | '\u{0C}' | '\r' | ' ' | '\u{A0}' | '\u{1680}' | '\u{2000}'
            ..='\u{200A}' | '\u{2028}' | '\u{2029}' | '\u{202F}' | '\u{205F}' | '\u{3000}' | '\u{FEFF}'
    )
}

/// `text.trim()`.
pub fn trim(text: &str) -> &str {
    text.trim_matches(is_space)
}

/// A line terminator, which `.` in a JavaScript regular expression does not match.
pub fn is_line_terminator(c: char) -> bool {
    matches!(c, '\n' | '\r' | '\u{2028}' | '\u{2029}')
}

/// `text.length`: UTF-16 code units.
pub fn length(text: &str) -> usize {
    text.encode_utf16().count()
}

/// `text.slice(start, end)` with JavaScript's handling of negative, fractional and out-of-range
/// ends, in UTF-16 code units. A surrogate pair cut in half becomes U+FFFD, which Rust's strings
/// cannot hold otherwise.
pub fn slice(text: &str, start: f64, end: Option<f64>) -> String {
    let units: Vec<u16> = text.encode_utf16().collect();
    let len = units.len() as f64;
    let clamp = |x: f64| {
        let x = to_integer(x);
        if x < 0.0 { (len + x).max(0.0) } else { x.min(len) }
    };
    let from = clamp(start);
    let to = end.map_or(len, clamp);
    if from >= to {
        return String::new();
    }
    String::from_utf16_lossy(&units[from as usize..to as usize])
}

// ---- Dates ---------------------------------------------------------------------------

pub const DAY_MS: f64 = 86_400_000.0;
/// The largest time a JavaScript `Date` holds, ±100,000,000 days from 1970.
const MAX_TIME: f64 = 8.64e15;

/// A UTC `Date`'s parts, or none where JavaScript's is an Invalid Date (beyond ±8.64e15 ms).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct UtcDate {
    pub year: f64,
    /// 0 for January, as `getUTCMonth`.
    pub month: f64,
    pub day: f64,
    pub hours: f64,
    pub minutes: f64,
    pub seconds: f64,
    /// 0 for Sunday, as `getUTCDay`.
    pub weekday: f64,
    /// Days since 1970-01-01.
    pub days: f64,
}

/// `TimeClip`: the time a `Date` keeps, or none.
pub fn time_clip(time: f64) -> Option<f64> {
    if !time.is_finite() || time.abs() > MAX_TIME { None } else { Some(to_integer(time)) }
}

impl UtcDate {
    /// `new Date(time)` read with the `getUTC…` methods.
    pub fn new(time: f64) -> Option<Self> {
        let t = time_clip(time)?;
        let days = (t / DAY_MS).floor();
        let within = t - days * DAY_MS;
        let (year, month, day) = civil_from_days(days as i64);
        Some(Self {
            year: year as f64,
            month: (month - 1) as f64,
            day: day as f64,
            hours: (within / 3_600_000.0).floor(),
            minutes: (within / 60_000.0).floor() % 60.0,
            seconds: (within / 1000.0).floor() % 60.0,
            weekday: (days + 4.0).rem_euclid(7.0),
            days,
        })
    }
}

/// `new Date(time).toISOString()`, or none where it throws (an Invalid Date).
pub fn to_iso_string(time: f64) -> Option<String> {
    let date = UtcDate::new(time)?;
    let t = time_clip(time)?;
    let year = if (0.0..=9999.0).contains(&date.year) {
        pad(date.year, 4)
    } else {
        format!("{}{}", if date.year < 0.0 { '-' } else { '+' }, pad(date.year.abs(), 6))
    };
    let millis = t.rem_euclid(1000.0);
    Some(format!(
        "{year}-{}-{}T{}:{}:{}.{}Z",
        pad(date.month + 1.0, 2),
        pad(date.day, 2),
        pad(date.hours, 2),
        pad(date.minutes, 2),
        pad(date.seconds, 2),
        pad(millis, 3)
    ))
}

/// Year, month (1 to 12) and day of the `days`th day since 1970-01-01, in the proleptic
/// Gregorian calendar (Howard Hinnant's algorithm).
pub fn civil_from_days(days: i64) -> (i64, i64, i64) {
    let z = days + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z.rem_euclid(146_097);
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let day = doy - (153 * mp + 2) / 5 + 1;
    let month = if mp < 10 { mp + 3 } else { mp - 9 };
    (yoe + era * 400 + i64::from(month <= 2), month, day)
}

/// Days since 1970-01-01 of a year, month (1 to 12) and day.
pub fn days_from_civil(year: i64, month: i64, day: i64) -> i64 {
    let y = if month <= 2 { year - 1 } else { year };
    let era = y.div_euclid(400);
    let yoe = y.rem_euclid(400);
    let mp = (month + 9) % 12;
    let doy = (153 * mp + 2) / 5 + day - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    era * 146_097 + doe - 719_468
}

/// `MakeDay(year, month, date)`: the day number, month 0-based and either one allowed past its
/// range (month 12 is next January, date 0 the month's last day before), or none.
pub fn make_day(year: f64, month: f64, date: f64) -> Option<f64> {
    if !year.is_finite() || !month.is_finite() || !date.is_finite() {
        return None;
    }
    let (y, m, dt) = (to_integer(year), to_integer(month), to_integer(date));
    // V8's own bounds, past which a day is out of any Date's range anyway.
    if !(-1_000_000.0..=1_000_000.0).contains(&y) || !(-10_000_000.0..=10_000_000.0).contains(&m) {
        return None;
    }
    let ym = y + (m / 12.0).floor();
    let mn = m.rem_euclid(12.0);
    Some(days_from_civil(ym as i64, mn as i64 + 1, 1) as f64 + dt - 1.0)
}

/// `Date.UTC(year, month, date)`, whose years 0 to 99 mean 1900 to 1999.
pub fn date_utc(year: f64, month: f64, date: f64) -> Option<f64> {
    let y = to_integer(year);
    let year = if (0.0..=99.0).contains(&y) { 1900.0 + y } else { year };
    time_clip(make_day(year, month, date)? * DAY_MS)
}

/// A number padded as `String(n).padStart(width, '0')`.
pub fn pad(n: f64, width: usize) -> String {
    let text = number_to_string(n);
    let missing = width.saturating_sub(length(&text));
    let mut padded = "0".repeat(missing);
    padded.push_str(&text);
    padded
}
