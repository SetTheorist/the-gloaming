use super::*;

const S: i64 = fix::SCALE;

fn fx(s:&str) -> fix { s.parse().unwrap() }
fn ratio(n:i32,d:i32) -> fix { fix::from(n)/d }

// A deterministic stream of values spread over all magnitudes.
fn samples() -> impl Iterator<Item = fix> {
  let mut state = 0x9E37_79B9_7F4A_7C15_u64;
  (0..10_000).map(move |_| {
    state ^= state << 13;
    state ^= state >> 7;
    state ^= state << 17;
    fix::from_raw(state as i64 >> (state % 60))
  })
}

fn assert_close(x:fix, expected:f64) {
  let tolerance = 1.0 / (S as f64) + expected.abs() * 1e-14;
  assert!((x.to_f64() - expected).abs() <= tolerance, "{x} is not {expected}");
}

#[test]
fn test_display() {
  let cases = [
    (0, "0", "0"),
    (S, "1", "1"),
    (-S * 42, "-42", "-42"),
    (S / 3, "0.⅓", "0.:1/3"),
    (S / 30, "0.0⅓", "0.0:1/3"),
    (S / 60, "0.0⅙", "0.0:1/6"),
    (S / 15, "0.0⅔", "0.0:2/3"),
    (S / 12, "0.0⅚", "0.0:5/6"),
    (S / 6, "0.⅙", "0.:1/6"),
    (S * 2 / 3, "0.⅔", "0.:2/3"),
    (S * 5 / 6, "0.⅚", "0.:5/6"),
    (S / 2, "0.5", "0.5"),
    (S / 4, "0.25", "0.25"),
    (S / 10, "0.1", "0.1"),
    (-S * 7 / 3, "-2.⅓", "-2.:1/3"),
    (S * 5 / 4, "1.25", "1.25"),
    (S / 7 + 1, "0.142857⅙", "0.142857:1/6"),
    (6, "0.000001", "0.000001"),
    (1, "0.000000⅙", "0.000000:1/6"),
    (3, "0.000000½", "0.000000:1/2"),
    (-5, "-0.000000⅚", "-0.000000:5/6"),
    (i64::MAX, "1537228672809.129301⅙", "1537228672809.129301:1/6"),
    (i64::MIN, "-1537228672809.129301⅓", "-1537228672809.129301:1/3"),
  ];
  for (raw, unicode, ascii) in cases {
    let x = fix::from_raw(raw);
    assert_eq!(x.to_string(), unicode);
    assert_eq!(format!("{x:#}"), ascii);
    assert_eq!(format!("{x:?}"), unicode);
    assert_eq!(fx(unicode), x);
    assert_eq!(fx(ascii), x);
  }
}

#[test]
fn test_display_precision_and_padding() {
    let third = ratio(1, 3);
    assert_eq!(format!("{third:.0}"), "0");
    assert_eq!(format!("{third:.3}"), "0.333");
    assert_eq!(format!("{:.3}", -third * 2), "-0.667");
    assert_eq!(format!("{:.10}", third * 2), "0.6666666667");
    assert_eq!(format!("{:.30}", third), format!("0.{}", "3".repeat(30)));
    assert_eq!(format!("{:.2}", fx("9.995")), "10.00");
    assert_eq!(format!("{:.0}", fx("99.5")), "100");
    assert_eq!(format!("{:.0}", fx("0.5")), "1");
    assert_eq!(format!("{:.1}", fx("0.25")), "0.3");
    assert_eq!(format!("{:.7}", fix::from_raw(1)), "0.0000002");
    assert_eq!(format!("{:.3}", fix::from(7)), "7.000");
    assert_eq!(format!("{:>8}|{:<8}|{:^8}", third, third, third), "     0.⅓|0.⅓     |  0.⅓   ");
    assert_eq!(format!("{:+}", third), "+0.⅓");
    assert_eq!(format!("{:08.3}", -third), "-000.333");
    assert_eq!(format!("{:>9.2}", fix::from(-5) / 2), "    -2.50");
}

#[test]
fn test_parse() {
  assert_eq!(fx("12"), fix::from(12));
  assert_eq!(fx("+12."), fix::from(12));
  assert_eq!(fx("-0.75"), fix::from(-3) / 4);
  assert_eq!(fx("0.0:1"), ratio(1, 60));
  assert_eq!(fx("0.0:2"), ratio(1, 30));
  assert_eq!(fx("0.0:4"), ratio(2, 30));
  assert_eq!(fx("0.0:5"), ratio(1, 12));
  assert_eq!(fx("0.:3"), ratio(1, 2));
  assert_eq!(fx("0.:2/6"), ratio(1, 3));
  assert_eq!(fx("0.:1/2"), ratio(1, 2));
  assert_eq!(fx("0.2½"), ratio(1, 4));
  assert_eq!(fx("3.:0"), fix::from(3));
  assert_eq!(fx("0.1⅔"), ratio(1, 6));
  assert_eq!(fx("0.08⅓"), ratio(1, 12));
  assert_eq!(fx("0.2:3"), ratio(1, 4));
  // rounding of decimals beyond the resolution
  assert_eq!(fx("0.0000005"), fix::from_raw(3));
  assert_eq!(fx("0.33333333333333333333333333333333333"), ratio(1, 3));
  assert_eq!(fx("0.66666666666666666666666666666666667"), ratio(2, 3));
  assert_eq!(fx("0.99999999"), fix::ONE);
  assert_eq!(fx("-0.00000008"), fix::ZERO);
  assert_eq!(fx("-0.00000009"), -fix::EPSILON);
  assert_eq!(fx("0.0000001⅓"), fix::EPSILON);
  // saturation
  assert_eq!(fx("1537228672809.2"), fix::MAX);
  assert_eq!(fx("-99999999999999999999999999999999999999999999999"), fix::MIN);
  for bad in [
    "", "-", ".", ".5", "1e3", "1.2.3", "1,5", "0.:", "0.:6", "0.:1/4", "0.:3/3", "0.:/3", "0.:1/", "0.⅓3", "1⅓",
    "0.:+1", " 1", "0.½½", "1:2",
  ] {
    assert_eq!(bad.parse::<fix>(), Err(ParseNumError), "{bad:?}");
  }
}

#[test]
fn test_text_round_trip() {
  for x in samples().chain([fix::MIN, fix::MAX, fix::ZERO, fix::ONE, fix::ONE/60]) {
    assert_eq!(fx(&x.to_string()), x);
    assert_eq!(fx(&format!("{x:#}")), x);
    assert_eq!(fx(&format!("{x:.7}")), x);
  }
}


#[test]
fn test_add_sub_neg() {
  assert_eq!(ratio(1, 3) + ratio(1, 6), ratio(1, 2));
  assert_eq!(ratio(1, 3) - ratio(1, 2), ratio(-1, 6));
  assert_eq!(-ratio(1, 3), ratio(-1, 3));
  assert_eq!(fix::MAX + fix::EPSILON, fix::MAX);
  assert_eq!(fix::MAX + fix::MAX,     fix::MAX);
  assert_eq!(fix::MIN - fix::EPSILON, fix::MIN);
  assert_eq!(fix::MIN - fix::MAX,     fix::MIN);
  assert_eq!(-fix::MIN, fix::MAX);
  assert_eq!(fix::MIN.abs(), fix::MAX);
  assert_eq!(fix::MAX.abs(), fix::MAX);
}

#[test]
fn test_mul() {
  assert_eq!(ratio(1, 3) * 3, fix::ONE);
  assert_eq!(ratio(1, 6) * ratio(1, 10), ratio(1, 60));
  assert_eq!(fx("-1.5") * fx("2.5"), fx("-3.75"));
  assert_eq!(fix::from(1_000_000) * fix::from(1_000_000), fix::from(1_000_000) * 1_000_000);
  assert_eq!(fix::from(123_456) * fix::from(-7_654_321), fx("-944971853376"));
  // rounding to nearest, ties away from zero
  let (e, half) = (fix::EPSILON, fx("0.5"));
  assert_eq!(e * half, e);
  assert_eq!(-e * half, -e);
  assert_eq!(e * fx("0.49"), fix::ZERO);
  assert_eq!(e * 3 * half, e * 2);
  // saturation
  assert_eq!(fix::MAX * 2, fix::MAX);
  assert_eq!(fix::MAX * -2, fix::MIN);
  assert_eq!(fix::MIN * fix::MIN, fix::MAX);
  assert_eq!(fix::MAX * fix::ONE, fix::MAX);
  assert_eq!(fix::MIN * fix::ONE, fix::MIN);
  assert_eq!(fix::MIN * -1, fix::MAX);
  for x in samples() {
    let y = fix::from_raw(x.raw().rotate_left(17) >> 20);
    let exact = x.raw() as i128 * y.raw() as i128;
    let rounded = (exact + (S as i128 / 2) * exact.signum()) / S as i128;
    let expected = rounded.clamp(i64::MIN as i128, i64::MAX as i128) as i64;
    assert_eq!((x * y).raw(), expected, "{x} * {y}");
  }
}

#[test]
fn test_div() {
  assert_eq!(fix::ONE / 3, fix::from_raw(S / 3));
  assert_eq!(fix::from(2) / 3, fix::from_raw(S * 2 / 3));
  assert_eq!(fix::from(-7) / 2, fx("-3.5"));
  assert_eq!(fix::ONE / 7, fix::from_raw(857_143));
  assert_eq!(fix::from(-1) / 7, fix::from_raw(-857_143));
  assert_eq!(fix::EPSILON / 2, fix::EPSILON);
  assert_eq!(fix::EPSILON / -2, -fix::EPSILON);
  assert_eq!(fix::EPSILON / 3, fix::ZERO);
  assert_eq!(fix::MAX / fx("0.5"), fix::MAX);
  assert_eq!(fix::MIN / fx("-0.5"), fix::MAX);
  assert_eq!(fix::MIN / fix::ONE, fix::MIN);
  assert_eq!(fix::MAX / fix::MAX, fix::ONE);
  assert_eq!(fix::MIN / fix::MIN, fix::ONE);
  assert_eq!(fix::from(5).recip(), fx("0.2"));
  assert_eq!(fix::from(-3).recip(), ratio(-1, 3));
  assert_eq!(fix::EPSILON.recip(), fix::from(6_000_000));
  assert_eq!((fix::EPSILON / 7).recip(), fix::MAX);
  // division by zero saturates
  assert_eq!(fix::ONE / 0, fix::MAX);
  assert_eq!(-fix::ONE / 0, fix::MIN);
  assert_eq!(fix::ZERO / 0, fix::ZERO);
  assert_eq!(fix::ZERO.recip(), fix::MAX);
  // large quotients, up to saturation
  assert_eq!(fix::from(1_000_000) / fx("0.000001"), fx("1000000000000"));
  assert_eq!(fix::from(-1_000_000) / fx("0.000000:1"), fix::MIN);
  assert_eq!(fix::MAX / fix::ONE, fix::MAX);
  assert_eq!(fix::MAX / -fix::ONE, -fix::MAX);
  assert_eq!(fx("1000000000000") / 3, fx("333333333333.⅓"));
  assert_eq!(fx("1000000000000.000000⅙") / 2, fx("500000000000.000000⅙")); // a tie
  assert_eq!(fx("-1000000000000.000000⅙") / 2, fx("-500000000000.000000⅙"));
  assert_eq!(fix::MAX / fx("0.999999:5"), fix::MAX);
  // against 128-bit arithmetic, for small divisors (large quotients) and large ones
  for x in samples() {
    for shift in [30, 45, 58] {
      let y = fix::from_raw(x.raw().rotate_left(29) >> shift);
      if y != 0 {
        let (n, d) = (x.raw() as i128 * S as i128, y.raw() as i128);
        let rounded = (n.abs() + d.abs() / 2) / d.abs() * (n.signum() * d.signum());
        let expected = rounded.clamp(i64::MIN as i128, i64::MAX as i128) as i64;
        assert_eq!((x / y).raw(), expected, "{x} / {y}");
      }
    }
  }
}

#[test]
fn test_remainders() {
  let (a, b) = (fx("7.5"), fix::from(2));
  assert_eq!(a % b, fx("1.5"));
  assert_eq!(-a % b, fx("-1.5"));
  assert_eq!(a % -b, fx("1.5"));
  assert_eq!(a.rem_euclid(b), fx("1.5"));
  assert_eq!((-a).rem_euclid(b), fx("0.5"));
  assert_eq!((-a).rem_euclid(-b), fx("0.5"));
  assert_eq!(a.div_euclid(b), fix::from(3));
  assert_eq!((-a).div_euclid(b), fix::from(-4));
  assert_eq!(a.div_euclid(-b), fix::from(-3));
  assert_eq!((-a).div_euclid(-b), fix::from(4));
  assert_eq!(fix::ONE % ratio(1, 3), fix::ZERO);
  assert_eq!(fix::from(10).rem_euclid(ratio(1, 3)), fix::ZERO);
  assert_eq!(fix::from(10).div_euclid(ratio(1, 3)), fix::from(30));
  // zero divisors and overflow
  assert_eq!(a % 0, fix::ZERO);
  assert_eq!(a.rem_euclid(fix::ZERO), fix::ZERO);
  assert_eq!(a.div_euclid(fix::ZERO), fix::MAX);
  assert_eq!((-a).div_euclid(fix::ZERO), fix::MIN);
  assert_eq!(fix::MIN % -fix::EPSILON, fix::ZERO);
  assert_eq!(fix::MIN.rem_euclid(-fix::EPSILON), fix::ZERO);
  assert_eq!(fix::MIN.div_euclid(-fix::EPSILON), fix::MAX);
  assert_eq!(fix::MAX.div_euclid(fix::EPSILON), fix::MAX);
  for x in samples() {
    let y = fix::from_raw(x.raw().rotate_left(29) >> 30);
    let (q, r) = (x.div_euclid(y), x.rem_euclid(y));
    if y != 0 && q.abs() < fix::from(1000) {
      assert_eq!(q * y + r, x);
      assert_eq!(q.frac(), fix::ZERO);
      assert!(r >= 0 && r < y.abs());
    }
  }
}

#[test]
fn test_rounding() {
  // x, trunc, floor, ceil, round, frac
  let cases = [
    ("2.5", "2", "2", "3", "3", "0.5"),
    ("-2.5", "-2", "-3", "-2", "-3", "-0.5"),
    ("2.4", "2", "2", "3", "2", "0.4"),
    ("-2.4", "-2", "-3", "-2", "-2", "-0.4"),
    ("0.⅔", "0", "0", "1", "1", "0.⅔"),
    ("-0.⅓", "0", "-1", "0", "0", "-0.⅓"),
    ("7", "7", "7", "7", "7", "0"),
    ("-7", "-7", "-7", "-7", "-7", "0"),
    ("0.499999⅚", "0", "0", "1", "0", "0.499999⅚"),
  ];
  for (x, trunc, floor, ceil, round, frac) in cases {
    let x = fx(x);
    assert_eq!(x.trunc(), fx(trunc));
    assert_eq!(x.floor(), fx(floor));
    assert_eq!(x.ceil(), fx(ceil));
    assert_eq!(x.round(), fx(round));
    assert_eq!(x.frac(), fx(frac));
  }
  assert_eq!(fix::MAX.trunc(), fx("1537228672809"));
  assert_eq!(fix::MAX.floor(), fx("1537228672809"));
  assert_eq!(fix::MAX.round(), fx("1537228672809"));
  assert_eq!(fix::MAX.ceil(), fix::MAX);
  assert_eq!(fix::MIN.trunc(), fx("-1537228672809"));
  assert_eq!(fix::MIN.ceil(), fx("-1537228672809"));
  assert_eq!(fix::MIN.round(), fx("-1537228672809"));
  assert_eq!(fix::MIN.floor(), fix::MIN);
  for x in samples() {
    assert_eq!(x.trunc() + x.frac(), x);
    assert!(x.floor() <= x && x <= x.ceil());
  }
}

#[test]
fn test_sign_and_order() {
  let (a, b) = (fx("1.5"), fx("-2.25"));
  assert_eq!(b.abs(), fx("2.25"));
  assert_eq!((a.signum(), b.signum(), fix::ZERO.signum()), (fix::ONE, -fix::ONE, fix::ZERO));
  assert_eq!(a.copysign(b), fx("-1.5"));
  assert_eq!(b.copysign(a), fx("2.25"));
  assert_eq!(b.copysign(b), b);
  assert_eq!(b.copysign(fix::ZERO), fx("2.25"));
  assert_eq!(fix::MIN.copysign(b), fix::MIN);
  assert_eq!(fix::MIN.copysign(a), fix::MAX);
  assert_eq!(a.fdim(b), fx("3.75"));
  assert_eq!(b.fdim(a), fix::ZERO);
  assert_eq!(fix::MAX.fdim(fix::MIN), fix::MAX);
  assert_eq!(a.max(b), a);
  assert_eq!(a.min(b), b);
  assert_eq!(fx("5").clamp(b, a), a);
  assert_eq!(fx("-5").clamp(b, a), b);
  assert_eq!(fx("0.⅓").clamp(b, a), fx("0.⅓"));
  assert!(a > 1 && a < 2 && b < -2 && fix::from(3) == 3 && a != 1);
}

#[test]
fn test_ldexp() {
  assert_eq!(fx("0.75").ldexp(2), fix::from(3));
  assert_eq!(fx("-3").ldexp(-2), fx("-0.75"));
  assert_eq!(ratio(1, 3).ldexp(0), ratio(1, 3));
  assert_eq!(fix::EPSILON.ldexp(-1), fix::EPSILON);
  assert_eq!((-fix::EPSILON).ldexp(-1), -fix::EPSILON);
  assert_eq!(fix::EPSILON.ldexp(-2), fix::ZERO);
  assert_eq!((fix::EPSILON * 3).ldexp(-1), fix::EPSILON * 2);
  assert_eq!(fix::EPSILON.ldexp(62), fix::from_raw(1 << 62));
  assert_eq!(fix::EPSILON.ldexp(63), fix::MAX);
  assert_eq!((-fix::EPSILON).ldexp(63), fix::MIN);
  assert_eq!(fix::ONE.ldexp(i32::MAX), fix::MAX);
  assert_eq!((-fix::ONE).ldexp(i32::MAX), fix::MIN);
  assert_eq!(fix::ZERO.ldexp(i32::MAX), fix::ZERO);
  assert_eq!(fix::MAX.ldexp(-62), fix::EPSILON * 2);
  assert_eq!(fix::MAX.ldexp(-63), fix::EPSILON);
  assert_eq!(fix::MAX.ldexp(-64), fix::ZERO);
  assert_eq!(fix::MIN.ldexp(-64), -fix::EPSILON);
  assert_eq!(fix::MIN.ldexp(-65), fix::ZERO);
  assert_eq!(fix::MIN.ldexp(i32::MIN), fix::ZERO);
}

#[test]
fn test_mixed_operands() {
  let x = fx("1.5");
  assert_eq!(x + 1, fx("2.5"));
  assert_eq!(1 + x, fx("2.5"));
  assert_eq!(x - 2, fx("-0.5"));
  assert_eq!(2 - x, fx("0.5"));
  assert_eq!(x * 3, fx("4.5"));
  assert_eq!(3 * x, fx("4.5"));
  assert_eq!(x / 3, fx("0.5"));
  assert_eq!(3 / x, fx("2"));
  assert_eq!(x % 2, fx("1.5"));
  assert_eq!(5 % x, fx("0.5"));
  assert_eq!(x + 0.25, fx("1.75"));
  assert_eq!(0.25 + x, fx("1.75"));
  assert_eq!(x - 0.1, fx("1.4"));
  assert_eq!(0.1 - x, fx("-1.4"));
  assert_eq!(x * 0.1, fx("0.15"));
  assert_eq!(0.1 * x, fx("0.15"));
  assert_eq!(x / 0.1, fx("15"));
  assert_eq!(0.3 / x, fx("0.2"));
  assert_eq!(x % 0.4, fx("0.3"));
  assert_eq!(2.0 % x, fx("0.5"));
  assert_eq!(x * f64::INFINITY, fix::MAX);
  assert_eq!(x + f64::NAN, x);
  let mut y = x;
  y += 1; y -= 0.5; y *= 3;
  y /= 4; y %= 1; y += x;
  y -= fix::ONE;
  y *= x; y /= x; y %= x;
  assert_eq!(y, fx("1"));
}

#[test]
fn test_roots() {
  assert_eq!(fix::from(144).sqrt(), fix::from(12));
  assert_eq!(fx("2.25").sqrt(), fx("1.5"));
  assert_eq!(fx("0.0625").sqrt(), fx("0.25"));
  assert_eq!(fix::from(2).sqrt(), fx("1.414213:3")); // 1.41421356...
  assert_eq!(fix::from(-4).sqrt(), fix::ZERO);
  assert_eq!(fix::EPSILON.sqrt(), fix::from_raw(2449)); // sqrt(6e6) = 2449.49
  assert_eq!(fix::from(27).cbrt(), fix::from(3));
  assert_eq!(fix::from(-27).cbrt(), fix::from(-3));
  assert_eq!(fx("0.001").cbrt(), fx("0.1"));
  assert_eq!(fx("-0.125").cbrt(), fx("-0.5"));
  assert_eq!(fix::ZERO.cbrt(), fix::ZERO);
  assert_eq!(fix::EPSILON.cbrt(), fix::from_raw(33019)); // cbrt(3.6e13) = 33019.27
  assert_eq!(fix::from(3).hypot(fix::from(-4)), fix::from(5));
  assert_eq!(fix::MAX.hypot(fix::ZERO), fix::MAX);
  assert_eq!(fix::MAX.hypot(fix::MIN), fix::MAX);
  let big = fix::from(1_000_000_000);
  assert_eq!((big * 3).hypot(big * 4), big * 5);
  // correct rounding: the result is the closest value to the exact root
  for (x, y) in samples().zip(samples().skip(1)) {
    for (x, y) in [(x, y), (x, fix::from_raw(y.raw() >> 12)), (x.ldexp(-11), y.ldexp(-11))] {
      let r = x.hypot(y).raw() as u128;
      let n = (x.raw() as i128).pow(2) as u128 + (y.raw() as i128).pow(2) as u128;
      let saturated = r == i64::MAX as u128 && n > r * r;
      assert!(saturated || (n == 0 && r == 0) || (r * r - r < n && n <= r * r + r), "hypot {x} {y}");
    }
  }
  for x in samples().chain([fix::MAX, fix::MIN]) {
    let r = x.abs().sqrt().raw() as i128;
    let n = x.abs().raw() as i128 * S as i128;
    assert!((r == 0 || (2 * r - 1).pow(2) <= 4 * n) && 4 * n < (2 * r + 1).pow(2), "sqrt {x}");
    let r = x.cbrt().raw() as i128;
    let n = x.raw() as i128 * S as i128 * S as i128;
    assert!((2 * r - 1).pow(3) <= 8 * n && 8 * n < (2 * r + 1).pow(3), "cbrt {x}");
  }
}

#[test]
fn test_powers() {
  assert_eq!(fix::from(3).powi(25), fx("847288609443"));
  assert_eq!(fix::from(-2).powi(11), fix::from(-2048));
  assert_eq!(fx("1.5").powi(2), fx("2.25"));
  assert_eq!(fix::from(2).powi(-2), fx("0.25"));
  assert_eq!(ratio(1, 3).powi(0), fix::ONE);
  assert_eq!(fix::MAX.powi(1), fix::MAX);
  assert_eq!(fix::from(10).powi(13), fix::MAX);
  assert_eq!(fix::from(-10).powi(13), fix::MIN);
  assert_eq!(fix::ZERO.powi(-1), fix::MAX);
  assert_close(fx("1.1").powi(50), 1.1f64.powi(50));
  assert_eq!(fix::from(2).powf(fx("0.5")), fix::from(2).sqrt());
  assert_eq!(fix::from(8).powf(ratio(1, 3)), fix::from(2));
  assert_eq!(fix::from(4).powf(fx("-1.5")), fx("0.125"));
  assert_eq!(fix::from(-8).powf(fix::from(3)), fix::from(-512));
  assert_eq!(fix::from(-8).powf(fx("0.5")), fix::ZERO);
  assert_eq!(fix::from(10).powf(fix::from(100)), fix::MAX);
}

#[test]
fn test_exponentials() {
  assert_eq!(fix::ZERO.exp(), fix::ONE);
  assert_eq!(fix::ONE.exp(), fx("2.718281⅚")); // 2.7182818284...
  assert_eq!(fix::from(100).exp(), fix::MAX);
  assert_eq!(fix::from(-100).exp(), fix::ZERO);
  assert_eq!(fix::ONE.ln(), fix::ZERO);
  assert_eq!(fix::from(2).ln(), fx("0.693147:1")); // 0.69314718...
  assert_eq!(fix::ZERO.ln(), fix::MIN);
  assert_eq!(fix::from(-1).ln(), fix::ZERO);
  assert_close(fix::MAX.ln(), (i64::MAX as f64 / S as f64).ln());
  assert_eq!(fix::ZERO.tanh(), fix::ZERO);
  assert_eq!(fix::from(20).tanh(), fix::ONE);
  assert_eq!(fix::from(-20).tanh(), -fix::ONE);
  assert_eq!(fix::ONE.atanh(), fix::MAX);
  assert_eq!((-fix::ONE).atanh(), fix::MIN);
  assert_eq!(fix::from(2).atanh(), fix::ZERO);
  for x in samples().map(|x| x % 20) {
    let f = x.to_f64();
    assert_close(x.exp(), f.exp());
    assert_close(x.abs().ln(), if x == 0 { fix::MIN.to_f64() } else { f.abs().ln() });
    assert_close(x.tanh(), f.tanh());
    assert_close(x.frac().atanh(), x.frac().to_f64().atanh());
  }
}

#[test]
fn test_error_functions() {
  // reference values to 16 digits
  let erf = [
    ("0", 0.0),
    ("0.000001", 1.128379167094293e-6),
    ("0.1", 0.1124629160182849),
    ("0.5", 0.5204998778130465),
    ("1", 0.8427007929497149),
    ("1.5", 0.9661051464753108),
    ("2", 0.9953222650189527),
    ("3", 0.9999779095030014),
    ("4", 0.9999999845827421),
    ("5", 0.9999999999984626),
    ("10", 1.0),
  ];
  for (x, expected) in erf {
    let x = fx(x);
    assert_eq!(x.erf(), fix::from_f64(expected), "erf {x}");
    assert_eq!((-x).erf(), fix::from_f64(-expected), "erf -{x}");
    assert_eq!(x.erfc(), fix::from_f64(1.0 - expected), "erfc {x}");
    assert_eq!((-x).erfc(), fix::from_f64(1.0 + expected), "erfc -{x}");
  }
  assert_eq!(fix::MAX.erf(), fix::ONE);
  assert_eq!(fix::MIN.erfc(), fix::from(2));

  assert_eq!(fix::ZERO.inverf(), fix::ZERO);
  assert_eq!(fx("0.5").inverf(), fix::from_f64(0.4769362762044699));
  assert_eq!(fx("-0.9").inverf(), fix::from_f64(-1.163087153676674));
  assert_eq!(fx("0.999").inverf(), fix::from_f64(2.326753765513525));
  assert_eq!(fix::ONE.inverf(), fix::MAX);
  assert_eq!((-fix::ONE).inverf(), fix::MIN);
  assert_eq!(fx("1.5").inverf(), fix::ZERO);
  // inverf inverts erf, up to the resolution of its argument
  for y in samples().map(|x| x.frac()).chain([fix::ONE - fix::EPSILON]) {
    let x = y.inverf();
    let slope = std::f64::consts::FRAC_2_SQRT_PI * (-x.to_f64().powi(2)).exp();
    let error = (x.erf() - y).to_f64().abs();
    assert!(error <= (1.0 + slope / 2.0) / S as f64, "inverf {y} = {x}, erf = {}", x.erf());
  }
}

