mod fmt;
mod math;
mod ops;
#[cfg(test)]
mod tests;

pub use fmt::ParseFixError;

/// A 64-bit saturating fixed-point number (epsilon = 1/6_000_000)
#[derive(Clone,Copy,PartialEq,Eq,PartialOrd,Ord,Hash,Default)]
#[repr(transparent)]
pub struct fix(i64);

impl fix {
  ////////////////////
  // constants

  pub const SCALE: i64 = 6_000_000;
  pub const ZERO: Self = fix(0);
  pub const ONE: Self = fix(Self::SCALE);
  pub const EPSILON: Self = fix(1);
  pub const MAX: Self = fix(i64::MAX);
  pub const MIN: Self = fix(i64::MIN); // TODO: or MIN+1 for symmetry?

  ////////////////////
  // conversions

  #[inline]
  pub const fn from_raw(raw:i64) -> Self { fix(raw) }
  #[inline]
  pub const fn raw(self) -> i64 { self.0 }
  #[inline]
  pub const fn from_i32(n:i32) -> Self { fix(n as i64 * Self::SCALE) }
  #[inline]
  pub const fn to_i32(self) -> i32 {
    let n = self.0 / Self::SCALE;
    if n > i32::MAX as i64 { i32::MAX }
    else if n < i32::MIN as i64 { i32::MIN }
    else { n as i32 }
  }
  #[inline]
  pub const fn from_f64(x: f64) -> Self {
    // truncates, saturates, nan->0
    let n = x as i64;
    // for rounding fractional part
    let frac2 = ((x - n as f64) * (2 * Self::SCALE) as f64) as i64;
    fix(n.saturating_mul(Self::SCALE).saturating_add(frac2/2 + frac2%2))
  }
  #[inline]
  pub const fn to_f64(self) -> f64 {
    self.0 as f64 / Self::SCALE as f64
  }

  ////////////////////
  // sign

  #[inline]
  pub const fn abs(self) -> Self { 
    // only MIN stays negative
    let abs = self.0.wrapping_abs();
    if abs<0 {Self::MAX} else {fix(abs)}
  }
  #[inline]
  pub const fn signum(self) -> Self { 
    fix(self.0.signum() * Self::SCALE)
  }
  #[inline]
  pub const fn copysign(self, sign:Self) -> Self {
    if (self.0<0)==(sign.0<0) {self} else {fix(self.0.saturating_neg())}
  }
  // positive difference: max(0,self-rhs)
  #[inline]
  pub const fn fdim(self, rhs:Self) -> Self {
    let d = self.0.saturating_sub(rhs.0);
    fix(if d>0 {d} else {0})
  }

  ////////////////////
  // rounding

  #[inline]
  pub const fn trunc(self) -> Self {
    fix(self.0 - (self.0 % Self::SCALE))
  }
  #[inline]
  pub const fn frac(self) -> Self {
    fix(self.0 % Self::SCALE)
  }
  #[inline]
  pub const fn floor(self) -> Self {
    let r = self.0.rem_euclid(Self::SCALE);
    fix(self.0.saturating_sub(r))
  }
  #[inline]
  pub const fn ceil(self) -> Self {
    let r = self.0.rem_euclid(Self::SCALE);
    if r==0 {self} else {fix(self.0.saturating_add(Self::SCALE - r))}
  }
  #[inline]
  pub const fn round(self) -> Self {
    let r = self.0 % Self::SCALE;
    let step = if r.abs()>=Self::SCALE/2 {Self::SCALE*r.signum()} else {0};
    fix((self.0 - r).saturating_add(step))
  }

  ////////////////////
  // division/remainder

  #[inline]
  pub const fn rem_euclid(self, rhs:Self) -> Self {
    match self.0.checked_rem_euclid(rhs.0) {
      Some(r) => fix(r),
      None => Self::ZERO,
    }
  }
  #[inline]
  pub fn div_euclid(self, rhs:Self) -> Self {
    match self.0.checked_div_euclid(rhs.0) {
      Some(q) => fix(q.saturating_mul(Self::SCALE)),
      None => self/rhs,
    }
  }
  #[inline]
  pub const fn recip(self) -> Self {
    Self::div_raw(Self::SCALE, self.0)
  }
  #[inline]
  pub const fn ldexp(self, exp:i32) -> Self {
    let m = self.0.unsigned_abs() as u128;
    let m = if exp>=0 {
      let s = if exp<64 {exp} else {64};
      m << s
    } else {
      let s = if exp>-65 {-exp} else {65};
      (m + (1<<(s-1))) >> s
    };
    Self::from_sign_mag(self.0<0, m)
  }

  ////////////////////
  // helpers

  #[inline]
  const fn from_sign_mag(neg:bool, mag:u128) -> Self {
    let s = -(neg as i64); // 0 or -1
    if mag > (i64::MAX as u128) {
      fix(i64::MAX ^ s)
    } else {
      fix(((mag as i64) ^ s).wrapping_sub(s))
    }
  }
  #[inline]
  const fn mul_raw(a:i64, b:i64) -> Self {
    const BIAS : i128 = ((fix::SCALE as i128)<<63) + (fix::SCALE/2) as i128;
    let p = a as i128 * b as i128;
    let q = (p + BIAS - ((p<0) as i128)) as u128 / (Self::SCALE as u128);
    if q>>64 != 0 {
      if p<0 {Self::MIN} else {Self::MAX}
    } else {
      fix(((q as u64) ^ (1<<63)) as i64)
    }
  }
  #[inline]
  const fn div_raw(a:i64, d:i64) -> Self {
    let neg = (a<0) ^ (d<0);
    // estimate with f64
    let div = (d as f64).abs();
    let est = (a as f64).abs() * (Self::SCALE as f64) / div;
    let (a,d) = (a.unsigned_abs(), d.unsigned_abs());
    // correct to estimate
    let n = a.wrapping_mul(Self::SCALE as u64).wrapping_add(d/2);
    let (q,r);
    if est < (1u64<<49) as f64 {
      q = est as i64 as u64;
      r = n.wrapping_sub(q.wrapping_mul(d));
    } else {
      let below = est * (1.0 - 1.0/((1u64<<50) as f64));
      if below < ((1u64<<63) as f64) {
        let q1 = below as i64 as u64;
        let r1 = n.wrapping_sub(q1.wrapping_mul(d));
        let q2 = ((r1 as i64 as f64) / div) as i64 as u64;
        q = q1 + q2;
        r = r1.wrapping_sub(q2.wrapping_mul(d));
      } else {
        return if a==0 {Self::ZERO} else {Self::from_sign_mag(neg, u128::MAX)};
      }
    }
    Self::from_sign_mag(neg, (q+(r>=d) as u64) as u128)
  }
}

impl std::iter::Sum for fix {
  fn sum<I: Iterator<Item = Self>>(mut iter: I) -> Self {
    iter.fold(fix::ZERO, |sum,x|{sum+x})
  }
}
impl<'a> std::iter::Sum<&'a Self> for fix {
  fn sum<I: Iterator<Item = &'a Self>>(mut iter: I) -> Self {
    iter.fold(fix::ZERO, |sum,x|{sum+*x})
  }
}


