//! JavaScript's own number text, checked against what Node prints for the same calls.

use statlab_data::js;

const XS: [f64; 23] = [
    0.5,
    2.5,
    1.005,
    1.45,
    0.125,
    123.456,
    1e21,
    1e-7,
    1.5e-7,
    -0.0001,
    5e-324,
    1.7976931348623157e308,
    0.1,
    0.3,
    1.0 / 3.0,
    -1.0 / 3.0,
    25.0,
    0.000001,
    0.0000012345,
    123456789012345680000.0,
    9007199254740993.0,
    9.995,
    99.95,
];

fn check(name: &str, got: impl Fn(f64) -> String, want: &str) {
    let want: Vec<String> = serde_json::from_str(want).unwrap();
    for (x, want) in XS.iter().zip(want) {
        assert_eq!(got(*x), want, "{name}({x:e})");
    }
}

#[test]
fn writes_numbers_as_node_does() {
    check(
        "String",
        js::number_to_string,
        r#"["0.5","2.5","1.005","1.45","0.125","123.456","1e+21","1e-7","1.5e-7","-0.0001","5e-324","1.7976931348623157e+308","0.1","0.3","0.3333333333333333","-0.3333333333333333","25","0.000001","0.0000012345","123456789012345680000","9007199254740992","9.995","99.95"]"#,
    );
    check(
        "toPrecision1",
        |x| js::to_precision(x, 1),
        r#"["0.5","3","1","1","0.1","1e+2","1e+21","1e-7","1e-7","-0.0001","5e-324","2e+308","0.1","0.3","0.3","-0.3","3e+1","0.000001","0.000001","1e+20","9e+15","1e+1","1e+2"]"#,
    );
    check(
        "toPrecision2",
        |x| js::to_precision(x, 2),
        r#"["0.50","2.5","1.0","1.4","0.13","1.2e+2","1.0e+21","1.0e-7","1.5e-7","-0.00010","4.9e-324","1.8e+308","0.10","0.30","0.33","-0.33","25","0.0000010","0.0000012","1.2e+20","9.0e+15","10","1.0e+2"]"#,
    );
    check(
        "toPrecision12",
        |x| js::to_precision(x, 12),
        r#"["0.500000000000","2.50000000000","1.00500000000","1.45000000000","0.125000000000","123.456000000","1.00000000000e+21","1.00000000000e-7","1.50000000000e-7","-0.000100000000000","4.94065645841e-324","1.79769313486e+308","0.100000000000","0.300000000000","0.333333333333","-0.333333333333","25.0000000000","0.00000100000000000","0.00000123450000000","1.23456789012e+20","9.00719925474e+15","9.99500000000","99.9500000000"]"#,
    );
    check(
        "toPrecision15",
        |x| js::to_precision(x, 15),
        r#"["0.500000000000000","2.50000000000000","1.00500000000000","1.45000000000000","0.125000000000000","123.456000000000","1.00000000000000e+21","1.00000000000000e-7","1.50000000000000e-7","-0.000100000000000000","4.94065645841247e-324","1.79769313486232e+308","0.100000000000000","0.300000000000000","0.333333333333333","-0.333333333333333","25.0000000000000","0.00000100000000000000","0.00000123450000000000","1.23456789012346e+20","9.00719925474099e+15","9.99500000000000","99.9500000000000"]"#,
    );
    check(
        "toFixed0",
        |x| js::to_fixed(x, 0),
        r#"["1","3","1","1","0","123","1e+21","0","0","-0","0","1.7976931348623157e+308","0","0","0","-0","25","0","0","123456789012345683968","9007199254740992","10","100"]"#,
    );
    check(
        "toFixed2",
        |x| js::to_fixed(x, 2),
        r#"["0.50","2.50","1.00","1.45","0.13","123.46","1e+21","0.00","0.00","-0.00","0.00","1.7976931348623157e+308","0.10","0.30","0.33","-0.33","25.00","0.00","0.00","123456789012345683968.00","9007199254740992.00","9.99","99.95"]"#,
    );
    check(
        "toExponential",
        js::to_exponential,
        r#"["5e-1","2.5e+0","1.005e+0","1.45e+0","1.25e-1","1.23456e+2","1e+21","1e-7","1.5e-7","-1e-4","5e-324","1.7976931348623157e+308","1e-1","3e-1","3.333333333333333e-1","-3.333333333333333e-1","2.5e+1","1e-6","1.2345e-6","1.2345678901234568e+20","9.007199254740992e+15","9.995e+0","9.995e+1"]"#,
    );
}

#[test]
fn reads_and_rounds_as_javascript_does() {
    assert_eq!(js::number(" 1.5e3 "), 1500.0);
    assert_eq!(js::number("1."), 1.0);
    assert_eq!(js::number(".5"), 0.5);
    assert_eq!(js::number(""), 0.0);
    assert_eq!(js::number("-Infinity"), f64::NEG_INFINITY);
    // At a tie between two shortest digit strings, the even one, as V8 writes it.
    assert_eq!(js::number_to_string(1_000_000_000_000_000.2), "1000000000000000.2");
    assert_eq!(js::number_to_string(1_000_000_000_000_000.4), "1000000000000000.4");
    assert_eq!(js::number_to_string(0.3), "0.3");
    // Number("0x1F") and its octal and binary kin, unsigned only, rounded half to even.
    assert_eq!(js::number(" 0x1F "), 31.0);
    assert_eq!(js::number("0O17"), 15.0);
    assert_eq!(js::number("0b101"), 5.0);
    assert!(js::number("-0x10").is_nan() && js::number("0x").is_nan() && js::number("0b2").is_nan());
    assert_eq!(js::number("0x20000000000001"), 9_007_199_254_740_992.0);
    assert_eq!(js::number("0x20000000000003"), 9_007_199_254_740_996.0);
    assert_eq!(js::number("0x200000000000011"), 144_115_188_075_855_904.0);
    assert_eq!(js::number(&format!("0x1{}", "0".repeat(256))), f64::INFINITY);
    assert!(js::number("inf").is_nan() && js::number("1e").is_nan() && js::number("1.5e1e+21").is_nan());
    assert_eq!(js::number("1e400"), f64::INFINITY);
    assert_eq!(js::round(2.5), 3.0);
    assert_eq!(js::round(-2.5), -2.0);
    assert!(js::round(-0.4).is_sign_negative());
    assert_eq!(js::round(0.49999999999999994), 0.0);
    assert!(js::pow(1.0, f64::INFINITY).is_nan() && js::pow(2.0, f64::NAN).is_nan());
    assert_eq!(js::pow(f64::NAN, 0.0), 1.0);
    assert_eq!(js::exp(1.0), std::f64::consts::E); // V8 returns Math.E; fdlibm alone is 1 ulp high.
    assert_eq!(libm::exp(1.0).to_bits(), std::f64::consts::E.to_bits() + 1);
    assert!(js::min(0.0, -0.0).is_sign_negative() && !js::max(-0.0, 0.0).is_sign_negative());
    assert_eq!(js::trim("\u{FEFF}\u{3000} a \u{2029}"), "a");
    assert_eq!(js::trim("\u{85}a"), "\u{85}a");
    assert_eq!(js::length("a😀"), 3);
    assert_eq!(js::slice("abc", -0.5, None), "abc");
    assert_eq!(js::slice("abcdef", 1.9, Some(-2.0)), "bcd");
}

#[test]
fn counts_days_as_javascript_dates_do() {
    // new Date(Date.UTC(2026, 11, 2, 14, 30, 5))
    let date = js::UtcDate::new(1_796_221_805_000.0).unwrap();
    assert_eq!(
        (date.year, date.month, date.day, date.hours, date.minutes, date.seconds, date.weekday),
        (2026.0, 11.0, 2.0, 14.0, 30.0, 5.0, 3.0)
    );
    // new Date(-1.5) is 1969-12-31 23:59:59.999, truncated toward zero.
    let before = js::UtcDate::new(-1.5).unwrap();
    assert_eq!((before.year, before.day, before.seconds), (1969.0, 31.0, 59.0));
    assert!(js::UtcDate::new(8.64e15 + 1.0).is_none());
    assert_eq!(js::date_utc(26.0, 0.0, 1.0), Some(-1_388_534_400_000.0)); // 1926-01-01
    assert_eq!(js::make_day(2026.0, 13.0, 0.0), Some(js::days_from_civil(2027, 1, 31) as f64));
    assert_eq!(js::pad(-5.0, 4), "00-5");
}

/// The shortcut in `to_precision_number` gives what rounding the exact digits gives, on doubles
/// of every shape: random bits, short decimals, values beside powers of ten and the smallest normal.
#[test]
fn to_precision_number_matches_the_exact_rounding() {
    let mut state = 0x9E37_79B9_7F4A_7C15_u64;
    let mut next = move || {
        state ^= state << 13;
        state ^= state >> 7;
        state ^= state << 17;
        state
    };
    let mut xs: Vec<f64> = XS.to_vec();
    xs.extend([f64::MIN_POSITIVE, -f64::MIN_POSITIVE, f64::MIN_POSITIVE * 1.5, 1e-308, 0.0, -0.0, f64::NAN, f64::INFINITY]);
    for _ in 0..5_000 {
        let bits = next();
        xs.push(f64::from_bits(bits));
        let digits = (next() % 18) as i32;
        let whole = (next() % 10_u64.pow(9)) as f64;
        xs.push(whole / 10f64.powi(digits));
        let power = 10f64.powi((next() % 600) as i32 - 300);
        let near = f64::from_bits(power.to_bits().wrapping_add(next() % 5).wrapping_sub(2));
        xs.push(if bits & 1 == 0 { near } else { -near });
        xs.push((next() % 2_000_001) as f64 * 0.001 - 1000.0);
    }
    for x in xs {
        for p in 1..=15 {
            let exact = js::number_to_string(js::number(&js::to_precision(x, p)));
            assert_eq!(js::to_precision_number(x, p), exact, "{x:e} at {p} digits");
        }
    }
}
