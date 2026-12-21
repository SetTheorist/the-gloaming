use crate::num;

impl num {
  // TODO: nth_root(n:i32)

  #[inline(always)]
  fn map(self, f: impl FnOnce(f64) -> f64) -> Self {
    Self::from_f64(f(self.to_f64()))
  }

  #[inline]
  pub fn sqrt(self) -> Self {
    if self.0<=0 {
      Self::ZERO
    } else {
      let n = (self.0 as u64).wrapping_mul(Self::SCALE as u64);
      num(isqrt_round(n, (self.0 as f64 * Self::SCALE as f64).sqrt()) as i64)
    }
  }
  pub fn cbrt(self) -> Self {
    if self.0 == 0 {
          return Self::ZERO;
      }
      const S2: u128 = (num::SCALE * num::SCALE) as u128;
      let n = self.0.unsigned_abs() as u128 * S2;
      let x = (self.0 as f64).abs() * S2 as f64;
      // Dividing the bits of an f64 by 3 divides its exponent by 3: with the right offset this is the cube root within 4% (the estimate of FreeBSD's `cbrt`).
      // A Halley step cubes the error, so two of them leave 1e-14 of it: the root is off by far less than one.
      let mut y = f64::from_bits(x.to_bits() / 3 + 0x2A9F_7893_0000_0000);
      for _ in 0..2 {
          let cube = y * y * y;
          y *= (cube + 2.0 * x) / (2.0 * cube + x);
      }
      // Correct it to the integer r with (r - ½)^3 <= n < (r + ½)^3.
      let mut r = (y + 0.5) as i64 as u64;
      let cube = |x: u64| x as u128 * x as u128 * x as u128;
      if cube(2 * r + 1) <= 8 * n {
          r += 1;
      } else if cube(2 * r - 1) > 8 * n {
          r -= 1;
      }
      Self::from_sign_mag(self.0 < 0, r as u128)
  }

  // `sqrt(self^2 + other^2)`, correctly rounded and without intermediate overflow.
  #[inline]
  pub fn hypot(self, other: Self) -> Self {
    let (a, b) = (self.0.unsigned_abs() as u128, other.0.unsigned_abs() as u128);
    let n = a * a + b * b;
    let (x, y) = (self.0 as f64, other.0 as f64);
    let estimate = (x * x + y * y).sqrt();
    let root = if estimate < (1u64 << 51) as f64 { isqrt_round(n as u64, estimate) as u128 } else { isqrt_wide(n) };
    Self::from_sign_mag(false, root)
  }

  #[inline]
  pub fn powi(self, n: i32) -> Self {
    match n {
    0 => Self::ONE,
    1 => self,
    2 => self*self,
    -1 => self.recip(),
    -2 => (self*self).recip(),
    _ => self.map(|x| x.powi(n))
    }
  }

  #[inline]
  pub fn powf(self, exp: Self) -> Self {
    self.map(|x| x.powf(exp.to_f64()))
  }

  #[inline]
  pub fn exp(self) -> Self {
    self.map(f64::exp)
  }

  // Natural logarithm; `MIN` at zero, zero for negative values.
  #[inline]
  pub fn ln(self) -> Self {
    self.map(f64::ln)
  }

  #[inline]
  pub fn tanh(self) -> Self {
    self.map(f64::tanh)
  }

  // `MAX` at 1, `MIN` at -1, zero outside of [-1, 1].
  #[inline]
  pub fn atanh(self) -> Self {
    self.map(f64::atanh)
  }

  #[inline]
  pub fn erf(self) -> Self {
    self.map(erf)
  }

  #[inline]
  pub fn erfc(self) -> Self {
    self.map(|x| 1.0 - erf(x))
  }

  // `MAX` at 1, `MIN` at -1, zero outside of [-1, 1].
  #[inline]
  pub fn inverf(self) -> Self {
    self.map(inverf)
  }

  #[inline]
  pub fn cos(self) -> Self {
    self.map(f64::cos)
  }
  #[inline]
  pub fn cosh(self) -> Self {
    self.map(f64::cosh)
  }
  #[inline]
  pub fn sin(self) -> Self {
    self.map(f64::sin)
  }
  #[inline]
  pub fn sinh(self) -> Self {
    self.map(f64::sinh)
  }
  #[inline]
  pub fn tan(self) -> Self {
    self.map(f64::tan)
  }
}


// The square root of n rounded to the nearest integer, (ie the r with r^2 - r < n <= r^2 + r),
// given the low 64 bits of n and an `estimate` of the root that is below 2^51 and within 3/4 of it.
// (The relative error of the `f64` estimates is 2^-52 at most.)
#[inline]
fn isqrt_round(n: u64, estimate: f64) -> u64 {
  // This is off by one at most, so n - r^2 is small: wrapping arithmetic gives it exactly.
  let r = (estimate + 0.5) as i64;
  let d = n.wrapping_sub((r as u64).wrapping_mul(r as u64)) as i64;
  (r + ((d > r) as i64) - ((r > 0 && d <= -r) as i64)) as u64
}

// The same for roots of any size, in integer arithmetic: several times slower.
#[inline(never)]
fn isqrt_wide(n: u128) -> u128 {
  let r = n.isqrt();
  r + (n - r * r > r) as u128
}


// \erf(x) = 2/\sqrt{\pi} \cdot e^{-x^2} \cdot \sum_n 2^n x^{2n+1} / (1.3.5...(2n+1))
// All terms have the same sign, so the sum is accurate to a few ulps.
fn erf(x: f64) -> f64 {
  if x.abs() > 6.0 {
    return x.signum(); // 1 - erf(6) = 2e-17
  }
  let (mut term, mut sum, mut k) = (x, x, 1.0);
  while term.abs() > sum.abs() * 1e-17 {
    k += 2.0;
    term *= 2.0 * x * x / k;
    sum += term;
  }
  core::f64::consts::FRAC_2_SQRT_PI * (-x * x).exp() * sum
}

fn inverf(y: f64) -> f64 {
  if y.abs() == 1.0 {
    return y * f64::INFINITY;
  }
  // Winitzki's approximation (relative error < 4e-3; NaN outside of [-1, 1]) ...
  const A: f64 = 0.147;
  let ln = (1.0 - y * y).ln();
  let t = 2.0 / (core::f64::consts::PI * A) + ln / 2.0;
  let mut x = ((t * t - ln / A).sqrt() - t).sqrt().copysign(y);
  // ... refined by two Halley steps (cubic convergence) on erf(x) - y = 0.
  for _ in 0..2 {
    let newton = (erf(x) - y) / (core::f64::consts::FRAC_2_SQRT_PI * (-x * x).exp());
    x -= newton / (1.0 + x * newton);
  }
  x
}
