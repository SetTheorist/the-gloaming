
pub use crate::fixed::*;

use std::num::Saturating;
pub type int = Saturating<i32>;
pub fn int(x:i32) -> int { Saturating(x) }
