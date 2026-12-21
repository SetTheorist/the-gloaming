
use crate::num;
use core::cmp::Ordering;
use core::ops::{Add, AddAssign, Div, DivAssign, Mul, MulAssign, Neg, Rem, RemAssign, Sub, SubAssign};

// conversions

impl From<i32> for num { #[inline] fn from(n: i32) -> num { num::from_i32(n) } }
impl From<f64> for num { #[inline] fn from(n: f64) -> num { num::from_f64(n) } }
impl From<num> for f64 { #[inline] fn from(x: num) -> f64 { x.to_f64() } }

// cross-type comparisons

impl PartialEq<i32> for num {
  #[inline] fn eq(&self, rhs:&i32) -> bool {
    *self == num::from_i32(*rhs)
  }
}
impl PartialOrd<i32> for num {
  #[inline] fn partial_cmp(&self, rhs:&i32) -> Option<Ordering> {
    Some(self.cmp(&num::from_i32(*rhs)))
  }
}

// basic ops

impl Neg for num {
  type Output = num;
  #[inline] fn neg(self) -> num { num(self.0.saturating_neg()) }
}
impl Add for num {
  type Output = num;
  #[inline] fn add(self, rhs:num) -> num {
    num(self.0.saturating_add(rhs.0))
  }
}
impl Sub for num {
  type Output = num;
  #[inline] fn sub(self, rhs:num) -> num {
    num(self.0.saturating_sub(rhs.0))
  }
}
impl Mul for num {
  type Output = num;
  #[inline] fn mul(self, rhs:num) -> num {
    num::mul_raw(self.0, rhs.0)
  }
}
impl Div for num {
  type Output = num;
  #[inline] fn div(self, rhs:num) -> num {
    num::div_raw(self.0, rhs.0)
  }
}
impl Rem for num {
  type Output = num;
  #[inline] fn rem(self, rhs:num) -> num {
    num(self.0.checked_rem(rhs.0).unwrap_or(0))
  }
}

// basic cross-type ops

// faster than converting to num first
impl Mul<i32> for num {
  type Output = num;
  #[inline]
  fn mul(self, rhs:i32) -> num {
    num(self.0.saturating_mul(rhs as i64))
  }
}
// faster than converting to num first
impl Mul<num> for i32 {
  type Output = num;
  #[inline]
  fn mul(self, rhs:num) -> num {
    rhs * self
  }
}
impl MulAssign<i32> for num {
  #[inline]
  fn mul_assign(&mut self, rhs:i32) {
    *self = *self * rhs;
  }
}

// generate  num*=num, num*T, T*num, num*=T for types T, (by converting to num)
macro_rules! derived_ops {
  ($($Op:ident $op:ident, $Op_assign:ident $op_assign:ident: $($T:ty),*;)*) => {$(
    impl $Op_assign for num {
      #[inline]
      fn $op_assign(&mut self, rhs:num) { *self = self.$op(rhs) }
    }
    $(derived_ops!(@mixed $Op $op, $Op_assign $op_assign, $T);)*
  )*};
  (@mixed $Op:ident $op:ident, $Op_assign:ident $op_assign:ident, $T:ty) => {
    impl $Op<$T> for num {
      type Output = num;
      #[inline]
      fn $op(self, rhs: $T) -> num {
        self.$op(num::from(rhs))
      }
    }
    impl $Op<num> for $T {
      type Output = num;
      #[inline]
      fn $op(self, rhs: num) -> num {
        num::from(self).$op(rhs)
      }
    }
    impl $Op_assign<$T> for num {
      #[inline]
      fn $op_assign(&mut self, rhs: $T) {
        *self = self.$op(num::from(rhs));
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

