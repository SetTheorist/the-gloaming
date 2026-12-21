
use crate::num;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct ParseNumError;

impl std::fmt::Debug for num {
  fn fmt(&self, f:&mut std::fmt::Formatter) -> std::fmt::Result {
    // TODO: temporary
    write!(f, "num({:016X})", self.0)
  }
}


impl std::fmt::Display for num {
  fn fmt(&self, f:&mut std::fmt::Formatter) -> std::fmt::Result {
    // TODO: temporary
    write!(f, "{:.08}", self.to_f64())
  }
}

