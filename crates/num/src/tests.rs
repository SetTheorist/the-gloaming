use crate::{num,ParseNumError};

const S: i64 = num::SCALE;

fn fx(s:&str) -> num { s.parse().unwrap() }
fn ratio(n:i32,d:i32) -> num { num::from(n)/d }

// A deterministic stream of values spread over all magnitudes.
fn samples() -> impl Iterator<Item = num> {
  let mut state = 0x9E37_79B9_7F4A_7C15_u64;
  (0..10_000).map(move |_| {
    state ^= state << 13;
    state ^= state >> 7;
    state ^= state << 17;
    num::from_raw(state as i64 >> (state % 60))
  })
}

fn assert_close(x:num, expected:f64) {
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
    let x = num::from_raw(raw);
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
    assert_eq!(format!("{:.7}", num::from_raw(1)), "0.0000002");
    assert_eq!(format!("{:.3}", num::from(7)), "7.000");
    assert_eq!(format!("{:>8}|{:<8}|{:^8}", third, third, third), "     0.⅓|0.⅓     |  0.⅓   ");
    assert_eq!(format!("{:+}", third), "+0.⅓");
    assert_eq!(format!("{:08.3}", -third), "-000.333");
    assert_eq!(format!("{:>9.2}", num::from(-5) / 2), "    -2.50");
}

#[test]
fn test_parse() {
  assert_eq!(fx("12"), num::from(12));
  assert_eq!(fx("+12."), num::from(12));
  assert_eq!(fx("-0.75"), num::from(-3) / 4);
  assert_eq!(fx("0.0:1"), ratio(1, 60));
  assert_eq!(fx("0.0:2"), ratio(1, 30));
  assert_eq!(fx("0.0:4"), ratio(2, 30));
  assert_eq!(fx("0.0:5"), ratio(1, 12));
  assert_eq!(fx("0.:3"), ratio(1, 2));
  assert_eq!(fx("0.:2/6"), ratio(1, 3));
  assert_eq!(fx("0.:1/2"), ratio(1, 2));
  assert_eq!(fx("0.2½"), ratio(1, 4));
  assert_eq!(fx("3.:0"), num::from(3));
  assert_eq!(fx("0.1⅔"), ratio(1, 6));
  assert_eq!(fx("0.08⅓"), ratio(1, 12));
  assert_eq!(fx("0.2:3"), ratio(1, 4));
  // rounding of decimals beyond the resolution
  assert_eq!(fx("0.0000005"), num::from_raw(3));
  assert_eq!(fx("0.33333333333333333333333333333333333"), ratio(1, 3));
  assert_eq!(fx("0.66666666666666666666666666666666667"), ratio(2, 3));
  assert_eq!(fx("0.99999999"), num::ONE);
  assert_eq!(fx("-0.00000008"), num::ZERO);
  assert_eq!(fx("-0.00000009"), -num::EPSILON);
  assert_eq!(fx("0.0000001⅓"), num::EPSILON);
  // saturation
  assert_eq!(fx("1537228672809.2"), num::MAX);
  assert_eq!(fx("-99999999999999999999999999999999999999999999999"), num::MIN);
  for bad in [
    "", "-", ".", ".5", "1e3", "1.2.3", "1,5", "0.:", "0.:6", "0.:1/4", "0.:3/3", "0.:/3", "0.:1/", "0.⅓3", "1⅓",
    "0.:+1", " 1", "0.½½", "1:2",
  ] {
    assert_eq!(bad.parse::<num>(), Err(ParseNumError), "{bad:?}");
  }
}

#[test]
fn test_text_round_trip() {
  for x in samples().chain([num::MIN, num::MAX, num::ZERO, num::ONE, num::ONE/60]) {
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
  assert_eq!(num::MAX + num::EPSILON, num::MAX);
  assert_eq!(num::MAX + num::MAX,     num::MAX);
  assert_eq!(num::MIN - num::EPSILON, num::MIN);
  assert_eq!(num::MIN - num::MAX,     num::MIN);
  assert_eq!(-num::MIN, num::MAX);
  assert_eq!(num::MIN.abs(), num::MAX);
  assert_eq!(num::MAX.abs(), num::MAX);
}

#[test]
fn test_mul() {
  assert_eq!(ratio(1, 3) * 3, num::ONE);
  assert_eq!(ratio(1, 6) * ratio(1, 10), ratio(1, 60));
  assert_eq!(fx("-1.5") * fx("2.5"), fx("-3.75"));
  assert_eq!(num::from(1_000_000) * num::from(1_000_000), num::from(1_000_000) * 1_000_000);
  assert_eq!(num::from(123_456) * num::from(-7_654_321), fx("-944971853376"));
  // rounding to nearest, ties away from zero
  let (e, half) = (num::EPSILON, fx("0.5"));
  assert_eq!(e * half, e);
  assert_eq!(-e * half, -e);
  assert_eq!(e * fx("0.49"), num::ZERO);
  assert_eq!(e * 3 * half, e * 2);
  // saturation
  assert_eq!(num::MAX * 2, num::MAX);
  assert_eq!(num::MAX * -2, num::MIN);
  assert_eq!(num::MIN * num::MIN, num::MAX);
  assert_eq!(num::MAX * num::ONE, num::MAX);
  assert_eq!(num::MIN * num::ONE, num::MIN);
  assert_eq!(num::MIN * -1, num::MAX);
  for x in samples() {
    let y = num::from_raw(x.raw().rotate_left(17) >> 20);
    let exact = x.raw() as i128 * y.raw() as i128;
    let rounded = (exact + (S as i128 / 2) * exact.signum()) / S as i128;
    let expected = rounded.clamp(i64::MIN as i128, i64::MAX as i128) as i64;
    assert_eq!((x * y).raw(), expected, "{x} * {y}");
  }
}

#[test]
fn test_div() {
  assert_eq!(num::ONE / 3, num::from_raw(S / 3));
  assert_eq!(num::from(2) / 3, num::from_raw(S * 2 / 3));
  assert_eq!(num::from(-7) / 2, fx("-3.5"));
  assert_eq!(num::ONE / 7, num::from_raw(857_143));
  assert_eq!(num::from(-1) / 7, num::from_raw(-857_143));
  assert_eq!(num::EPSILON / 2, num::EPSILON);
  assert_eq!(num::EPSILON / -2, -num::EPSILON);
  assert_eq!(num::EPSILON / 3, num::ZERO);
  assert_eq!(num::MAX / fx("0.5"), num::MAX);
  assert_eq!(num::MIN / fx("-0.5"), num::MAX);
  assert_eq!(num::MIN / num::ONE, num::MIN);
  assert_eq!(num::MAX / num::MAX, num::ONE);
  assert_eq!(num::MIN / num::MIN, num::ONE);
  assert_eq!(num::from(5).recip(), fx("0.2"));
  assert_eq!(num::from(-3).recip(), ratio(-1, 3));
  assert_eq!(num::EPSILON.recip(), num::from(6_000_000));
  assert_eq!((num::EPSILON / 7).recip(), num::MAX);
  // division by zero saturates
  assert_eq!(num::ONE / 0, num::MAX);
  assert_eq!(-num::ONE / 0, num::MIN);
  assert_eq!(num::ZERO / 0, num::ZERO);
  assert_eq!(num::ZERO.recip(), num::MAX);
  // large quotients, up to saturation
  assert_eq!(num::from(1_000_000) / fx("0.000001"), fx("1000000000000"));
  assert_eq!(num::from(-1_000_000) / fx("0.000000:1"), num::MIN);
  assert_eq!(num::MAX / num::ONE, num::MAX);
  assert_eq!(num::MAX / -num::ONE, -num::MAX);
  assert_eq!(fx("1000000000000") / 3, fx("333333333333.⅓"));
  assert_eq!(fx("1000000000000.000000⅙") / 2, fx("500000000000.000000⅙")); // a tie
  assert_eq!(fx("-1000000000000.000000⅙") / 2, fx("-500000000000.000000⅙"));
  assert_eq!(num::MAX / fx("0.999999:5"), num::MAX);
  // against 128-bit arithmetic, for small divisors (large quotients) and large ones
  for x in samples() {
    for shift in [30, 45, 58] {
      let y = num::from_raw(x.raw().rotate_left(29) >> shift);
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
  let (a, b) = (fx("7.5"), num::from(2));
  assert_eq!(a % b, fx("1.5"));
  assert_eq!(-a % b, fx("-1.5"));
  assert_eq!(a % -b, fx("1.5"));
  assert_eq!(a.rem_euclid(b), fx("1.5"));
  assert_eq!((-a).rem_euclid(b), fx("0.5"));
  assert_eq!((-a).rem_euclid(-b), fx("0.5"));
  assert_eq!(a.div_euclid(b), num::from(3));
  assert_eq!((-a).div_euclid(b), num::from(-4));
  assert_eq!(a.div_euclid(-b), num::from(-3));
  assert_eq!((-a).div_euclid(-b), num::from(4));
  assert_eq!(num::ONE % ratio(1, 3), num::ZERO);
  assert_eq!(num::from(10).rem_euclid(ratio(1, 3)), num::ZERO);
  assert_eq!(num::from(10).div_euclid(ratio(1, 3)), num::from(30));
  // zero divisors and overflow
  assert_eq!(a % 0, num::ZERO);
  assert_eq!(a.rem_euclid(num::ZERO), num::ZERO);
  assert_eq!(a.div_euclid(num::ZERO), num::MAX);
  assert_eq!((-a).div_euclid(num::ZERO), num::MIN);
  assert_eq!(num::MIN % -num::EPSILON, num::ZERO);
  assert_eq!(num::MIN.rem_euclid(-num::EPSILON), num::ZERO);
  assert_eq!(num::MIN.div_euclid(-num::EPSILON), num::MAX);
  assert_eq!(num::MAX.div_euclid(num::EPSILON), num::MAX);
  for x in samples() {
    let y = num::from_raw(x.raw().rotate_left(29) >> 30);
    let (q, r) = (x.div_euclid(y), x.rem_euclid(y));
    if y != 0 && q.abs() < num::from(1000) {
      assert_eq!(q * y + r, x);
      assert_eq!(q.frac(), num::ZERO);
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
  assert_eq!(num::MAX.trunc(), fx("1537228672809"));
  assert_eq!(num::MAX.floor(), fx("1537228672809"));
  assert_eq!(num::MAX.round(), fx("1537228672809"));
  assert_eq!(num::MAX.ceil(), num::MAX);
  assert_eq!(num::MIN.trunc(), fx("-1537228672809"));
  assert_eq!(num::MIN.ceil(), fx("-1537228672809"));
  assert_eq!(num::MIN.round(), fx("-1537228672809"));
  assert_eq!(num::MIN.floor(), num::MIN);
  for x in samples() {
    assert_eq!(x.trunc() + x.frac(), x);
    assert!(x.floor() <= x && x <= x.ceil());
  }
}

#[test]
fn test_sign_and_order() {
  let (a, b) = (fx("1.5"), fx("-2.25"));
  assert_eq!(b.abs(), fx("2.25"));
  assert_eq!((a.signum(), b.signum(), num::ZERO.signum()), (num::ONE, -num::ONE, num::ZERO));
  assert_eq!(a.copysign(b), fx("-1.5"));
  assert_eq!(b.copysign(a), fx("2.25"));
  assert_eq!(b.copysign(b), b);
  assert_eq!(b.copysign(num::ZERO), fx("2.25"));
  assert_eq!(num::MIN.copysign(b), num::MIN);
  assert_eq!(num::MIN.copysign(a), num::MAX);
  assert_eq!(a.fdim(b), fx("3.75"));
  assert_eq!(b.fdim(a), num::ZERO);
  assert_eq!(num::MAX.fdim(num::MIN), num::MAX);
  assert_eq!(a.max(b), a);
  assert_eq!(a.min(b), b);
  assert_eq!(fx("5").clamp(b, a), a);
  assert_eq!(fx("-5").clamp(b, a), b);
  assert_eq!(fx("0.⅓").clamp(b, a), fx("0.⅓"));
  assert!(a > 1 && a < 2 && b < -2 && num::from(3) == 3 && a != 1);
}

#[test]
fn test_ldexp() {
  assert_eq!(fx("0.75").ldexp(2), num::from(3));
  assert_eq!(fx("-3").ldexp(-2), fx("-0.75"));
  assert_eq!(ratio(1, 3).ldexp(0), ratio(1, 3));
  assert_eq!(num::EPSILON.ldexp(-1), num::EPSILON);
  assert_eq!((-num::EPSILON).ldexp(-1), -num::EPSILON);
  assert_eq!(num::EPSILON.ldexp(-2), num::ZERO);
  assert_eq!((num::EPSILON * 3).ldexp(-1), num::EPSILON * 2);
  assert_eq!(num::EPSILON.ldexp(62), num::from_raw(1 << 62));
  assert_eq!(num::EPSILON.ldexp(63), num::MAX);
  assert_eq!((-num::EPSILON).ldexp(63), num::MIN);
  assert_eq!(num::ONE.ldexp(i32::MAX), num::MAX);
  assert_eq!((-num::ONE).ldexp(i32::MAX), num::MIN);
  assert_eq!(num::ZERO.ldexp(i32::MAX), num::ZERO);
  assert_eq!(num::MAX.ldexp(-62), num::EPSILON * 2);
  assert_eq!(num::MAX.ldexp(-63), num::EPSILON);
  assert_eq!(num::MAX.ldexp(-64), num::ZERO);
  assert_eq!(num::MIN.ldexp(-64), -num::EPSILON);
  assert_eq!(num::MIN.ldexp(-65), num::ZERO);
  assert_eq!(num::MIN.ldexp(i32::MIN), num::ZERO);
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
  assert_eq!(x * f64::INFINITY, num::MAX);
  assert_eq!(x + f64::NAN, x);
  let mut y = x;
  y += 1; y -= 0.5; y *= 3;
  y /= 4; y %= 1; y += x;
  y -= num::ONE;
  y *= x; y /= x; y %= x;
  assert_eq!(y, fx("1"));
}

#[test]
fn test_roots() {
  assert_eq!(num::from(144).sqrt(), num::from(12));
  assert_eq!(fx("2.25").sqrt(), fx("1.5"));
  assert_eq!(fx("0.0625").sqrt(), fx("0.25"));
  assert_eq!(num::from(2).sqrt(), fx("1.414213:3")); // 1.41421356...
  assert_eq!(num::from(-4).sqrt(), num::ZERO);
  assert_eq!(num::EPSILON.sqrt(), num::from_raw(2449)); // sqrt(6e6) = 2449.49
  assert_eq!(num::from(27).cbrt(), num::from(3));
  assert_eq!(num::from(-27).cbrt(), num::from(-3));
  assert_eq!(fx("0.001").cbrt(), fx("0.1"));
  assert_eq!(fx("-0.125").cbrt(), fx("-0.5"));
  assert_eq!(num::ZERO.cbrt(), num::ZERO);
  assert_eq!(num::EPSILON.cbrt(), num::from_raw(33019)); // cbrt(3.6e13) = 33019.27
  assert_eq!(num::from(3).hypot(num::from(-4)), num::from(5));
  assert_eq!(num::MAX.hypot(num::ZERO), num::MAX);
  assert_eq!(num::MAX.hypot(num::MIN), num::MAX);
  let big = num::from(1_000_000_000);
  assert_eq!((big * 3).hypot(big * 4), big * 5);
  // correct rounding: the result is the closest value to the exact root
  for (x, y) in samples().zip(samples().skip(1)) {
    for (x, y) in [(x, y), (x, num::from_raw(y.raw() >> 12)), (x.ldexp(-11), y.ldexp(-11))] {
      let r = x.hypot(y).raw() as u128;
      let n = (x.raw() as i128).pow(2) as u128 + (y.raw() as i128).pow(2) as u128;
      let saturated = r == i64::MAX as u128 && n > r * r;
      assert!(saturated || (n == 0 && r == 0) || (r * r - r < n && n <= r * r + r), "hypot {x} {y}");
    }
  }
  for x in samples().chain([num::MAX, num::MIN]) {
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
  assert_eq!(num::from(3).powi(25), fx("847288609443"));
  assert_eq!(num::from(-2).powi(11), num::from(-2048));
  assert_eq!(fx("1.5").powi(2), fx("2.25"));
  assert_eq!(num::from(2).powi(-2), fx("0.25"));
  assert_eq!(ratio(1, 3).powi(0), num::ONE);
  assert_eq!(num::MAX.powi(1), num::MAX);
  assert_eq!(num::from(10).powi(13), num::MAX);
  assert_eq!(num::from(-10).powi(13), num::MIN);
  assert_eq!(num::ZERO.powi(-1), num::MAX);
  assert_close(fx("1.1").powi(50), 1.1f64.powi(50));
  assert_eq!(num::from(2).powf(fx("0.5")), num::from(2).sqrt());
  assert_eq!(num::from(8).powf(ratio(1, 3)), num::from(2));
  assert_eq!(num::from(4).powf(fx("-1.5")), fx("0.125"));
  assert_eq!(num::from(-8).powf(num::from(3)), num::from(-512));
  assert_eq!(num::from(-8).powf(fx("0.5")), num::ZERO);
  assert_eq!(num::from(10).powf(num::from(100)), num::MAX);
}

#[test]
fn test_exponentials() {
  assert_eq!(num::ZERO.exp(), num::ONE);
  assert_eq!(num::ONE.exp(), fx("2.718281⅚")); // 2.7182818284...
  assert_eq!(num::from(100).exp(), num::MAX);
  assert_eq!(num::from(-100).exp(), num::ZERO);
  assert_eq!(num::ONE.ln(), num::ZERO);
  assert_eq!(num::from(2).ln(), fx("0.693147:1")); // 0.69314718...
  assert_eq!(num::ZERO.ln(), num::MIN);
  assert_eq!(num::from(-1).ln(), num::ZERO);
  assert_close(num::MAX.ln(), (i64::MAX as f64 / S as f64).ln());
  assert_eq!(num::ZERO.tanh(), num::ZERO);
  assert_eq!(num::from(20).tanh(), num::ONE);
  assert_eq!(num::from(-20).tanh(), -num::ONE);
  assert_eq!(num::ONE.atanh(), num::MAX);
  assert_eq!((-num::ONE).atanh(), num::MIN);
  assert_eq!(num::from(2).atanh(), num::ZERO);
  for x in samples().map(|x| x % 20) {
    let f = x.to_f64();
    assert_close(x.exp(), f.exp());
    assert_close(x.abs().ln(), if x == 0 { num::MIN.to_f64() } else { f.abs().ln() });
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
    assert_eq!(x.erf(), num::from_f64(expected), "erf {x}");
    assert_eq!((-x).erf(), num::from_f64(-expected), "erf -{x}");
    assert_eq!(x.erfc(), num::from_f64(1.0 - expected), "erfc {x}");
    assert_eq!((-x).erfc(), num::from_f64(1.0 + expected), "erfc -{x}");
  }
  assert_eq!(num::MAX.erf(), num::ONE);
  assert_eq!(num::MIN.erfc(), num::from(2));

  assert_eq!(num::ZERO.inverf(), num::ZERO);
  assert_eq!(fx("0.5").inverf(), num::from_f64(0.4769362762044699));
  assert_eq!(fx("-0.9").inverf(), num::from_f64(-1.163087153676674));
  assert_eq!(fx("0.999").inverf(), num::from_f64(2.326753765513525));
  assert_eq!(num::ONE.inverf(), num::MAX);
  assert_eq!((-num::ONE).inverf(), num::MIN);
  assert_eq!(fx("1.5").inverf(), num::ZERO);
  // inverf inverts erf, up to the resolution of its argument
  for y in samples().map(|x| x.frac()).chain([num::ONE - num::EPSILON]) {
    let x = y.inverf();
    let slope = std::f64::consts::FRAC_2_SQRT_PI * (-x.to_f64().powi(2)).exp();
    let error = (x.erf() - y).to_f64().abs();
    assert!(error <= (1.0 + slope / 2.0) / S as f64, "inverf {y} = {x}, erf = {}", x.erf());
  }
}

