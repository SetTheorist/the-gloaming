#![allow(unused)]
#![allow(dead_code)]
#![allow(non_camel_case_types)]

mod fmt;
mod math;
mod ops;
#[cfg(test)]
mod tests;

pub use fmt::ParseNumError;

/// A saturating 64-bit fixed-point number (epsilon = 1/6_000_000)
#[derive(Clone,Copy,PartialEq,Eq,PartialOrd,Ord,Hash,Default)]
#[repr(transparent)]
pub struct num(i64);

impl num {
  // constants
  pub const SCALE: i64 = 6_000_000;
  pub const ZERO: Self = num(0);
  pub const ONE: Self = num(Self::SCALE);
  pub const EPSILON: Self = num(1);
  pub const MAX: Self = num(i64::MAX);
  pub const MIN: Self = num(i64::MIN); // TODO: or MIN+1 for symmetry?

  // conversions
  #[inline]
  pub const fn from_raw(raw:i64) -> Self { num(raw) }
  #[inline]
  pub const fn raw(self) -> i64 { self.0 }
  #[inline]
  pub const fn from_i32(n:i32) -> Self { num(n as i64 * Self::SCALE) }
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
    num(n.saturating_mul(Self::SCALE).saturating_add(frac2/2 + frac2%2))
  }
  #[inline]
  pub const fn to_f64(self) -> f64 {
    self.0 as f64 / Self::SCALE as f64
  }

  // sign
  #[inline]
  pub const fn abs(self) -> Self { 
    // only MIN stays negative
    let abs = self.0.wrapping_abs();
    if abs<0 {Self::MAX} else {num(abs)}
  }
  #[inline]
  pub const fn signum(self) -> Self { 
    num(self.0.signum() * Self::SCALE)
  }
  #[inline]
  pub const fn copysign(self, sign:Self) -> Self {
    if (self.0<0)==(sign.0<0) {self} else {num(self.0.saturating_neg())}
  }
  // positive difference: max(0,self-rhs)
  #[inline]
  pub const fn fdim(self, rhs:Self) -> Self {
    let d = self.0.saturating_sub(rhs.0);
    num(if d>0 {d} else {0})
  }

  // rounding
  #[inline]
  pub const fn trunc(self) -> Self {
    num(self.0 - (self.0 % Self::SCALE))
  }
  #[inline]
  pub const fn frac(self) -> Self {
    num(self.0 % Self::SCALE)
  }
  #[inline]
  pub const fn floor(self) -> Self {
    let r = self.0.rem_euclid(Self::SCALE);
    num(self.0.saturating_sub(r))
  }
  #[inline]
  pub const fn ceil(self) -> Self {
    let r = self.0.rem_euclid(Self::SCALE);
    if r==0 {self} else {num(self.0.saturating_add(Self::SCALE - r))}
  }
  #[inline]
  pub const fn round(self) -> Self {
    let r = self.0 % Self::SCALE;
    let step = if r.abs()>=Self::SCALE/2 {Self::SCALE*r.signum()} else {0};
    num((self.0 - r).saturating_add(step))
  }
}



