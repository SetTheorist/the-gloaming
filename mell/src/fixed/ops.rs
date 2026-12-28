use super::*;
use core::cmp::Ordering;
use core::ops::{Add, AddAssign, Div, DivAssign, Mul, MulAssign, Neg, Rem, RemAssign, Sub, SubAssign};

// conversions

impl From<i32> for fix { #[inline] fn from(n: i32) -> fix { fix::from_i32(n) } }
impl From<f64> for fix { #[inline] fn from(n: f64) -> fix { fix::from_f64(n) } }
impl From<fix> for f64 { #[inline] fn from(x: fix) -> f64 { x.to_f64() } }

// cross-type comparisons

impl PartialEq<i32> for fix {
  #[inline] fn eq(&self, rhs:&i32) -> bool {
    *self == fix::from_i32(*rhs)
  }
}
impl PartialOrd<i32> for fix {
  #[inline] fn partial_cmp(&self, rhs:&i32) -> Option<Ordering> {
    Some(self.cmp(&fix::from_i32(*rhs)))
  }
}

// basic ops

impl Neg for fix {
  type Output = fix;
  #[inline] fn neg(self) -> fix { fix(self.0.saturating_neg()) }
}
impl Add for fix {
  type Output = fix;
  #[inline] fn add(self, rhs:fix) -> fix {
    fix(self.0.saturating_add(rhs.0))
  }
}
impl Sub for fix {
  type Output = fix;
  #[inline] fn sub(self, rhs:fix) -> fix {
    fix(self.0.saturating_sub(rhs.0))
  }
}
impl Mul for fix {
  type Output = fix;
  #[inline] fn mul(self, rhs:fix) -> fix {
    fix::mul_raw(self.0, rhs.0)
  }
}
impl Div for fix {
  type Output = fix;
  #[inline] fn div(self, rhs:fix) -> fix {
    fix::div_raw(self.0, rhs.0)
  }
}
impl Rem for fix {
  type Output = fix;
  #[inline] fn rem(self, rhs:fix) -> fix {
    fix(self.0.checked_rem(rhs.0).unwrap_or(0))
  }
}

// basic cross-type ops

// faster than converting to fix first
impl Mul<i32> for fix {
  type Output = fix;
  #[inline]
  fn mul(self, rhs:i32) -> fix {
    fix(self.0.saturating_mul(rhs as i64))
  }
}
// faster than converting to fix first
impl Mul<fix> for i32 {
  type Output = fix;
  #[inline]
  fn mul(self, rhs:fix) -> fix {
    rhs * self
  }
}
impl MulAssign<i32> for fix {
  #[inline]
  fn mul_assign(&mut self, rhs:i32) {
    *self = *self * rhs;
  }
}

// generate  fix*=fix, fix*T, T*fix, fix*=T for types T, (by converting to fix)
macro_rules! derived_ops {
  ($($Op:ident $op:ident, $Op_assign:ident $op_assign:ident: $($T:ty),*;)*) => {$(
    impl $Op_assign for fix {
      #[inline]
      fn $op_assign(&mut self, rhs:fix) { *self = self.$op(rhs) }
    }
    $(derived_ops!(@mixed $Op $op, $Op_assign $op_assign, $T);)*
  )*};
  (@mixed $Op:ident $op:ident, $Op_assign:ident $op_assign:ident, $T:ty) => {
    impl $Op<$T> for fix {
      type Output = fix;
      #[inline]
      fn $op(self, rhs: $T) -> fix {
        self.$op(fix::from(rhs))
      }
    }
    impl $Op<fix> for $T {
      type Output = fix;
      #[inline]
      fn $op(self, rhs: fix) -> fix {
        fix::from(self).$op(rhs)
      }
    }
    impl $Op_assign<$T> for fix {
      #[inline]
      fn $op_assign(&mut self, rhs: $T) {
        *self = self.$op(fix::from(rhs));
      }
    }
  };
}

derived_ops!{
  Add add, AddAssign add_assign: i32, f64;
  Sub sub, SubAssign sub_assign: i32, f64;
  Mul mul, MulAssign mul_assign:      f64;
  Div div, DivAssign div_assign: i32, f64;
  Rem rem, RemAssign rem_assign: i32, f64;
}

