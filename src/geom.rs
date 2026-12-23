
use crate::fixed::*;
use crate::nint;

////////////////////////////////////////////////////////////////////////////////

#[derive(Copy,Clone,Eq,PartialEq,Ord,PartialOrd,Debug,Default,Hash)]
pub struct Rect { tl:Pti, br:Pti }

impl std::fmt::Display for Rect {
  fn fmt(&self, f:&mut std::fmt::Formatter) -> std::fmt::Result {
    write!(f, "[{}:{}]", self.tl, self.br)
  }
}

////////////////////////////////////////////////////////////////////////////////

pub struct Rectf { tl:Ptf, br:Ptf }

impl std::fmt::Display for Rectf {
  fn fmt(&self, f:&mut std::fmt::Formatter) -> std::fmt::Result {
    write!(f, "[{}:{}]", self.tl, self.br)
  }
}

////////////////////////////////////////////////////////////////////////////////

#[derive(Copy,Clone,Eq,PartialEq,Ord,PartialOrd,Debug,Default,Hash)]
pub struct Pti { x: nint, y: nint, }

impl std::fmt::Display for Pti {
  fn fmt(&self, f:&mut std::fmt::Formatter) -> std::fmt::Result {
    write!(f, "({},{})", self.x, self.y)
  }
}

impl Pti {
  #[inline]
  pub fn new(x:nint, y:nint) -> Self { Pti {x,y} } }

impl std::ops::Add for Pti {
  type Output = Pti;
  #[inline]
  fn add(self, p:Pti) -> Self::Output { Pti{x:self.x+p.x,y:self.y+p.y} }
}
impl std::ops::Sub for Pti {
  type Output = Pti;
  #[inline]
  fn sub(self, p:Pti) -> Self::Output { Pti{x:self.x-p.x,y:self.y-p.y} }
}
impl std::ops::Mul<nint> for Pti {
  type Output = Pti;
  #[inline]
  fn mul(self, s:nint) -> Self::Output { Pti{x:self.x*s,y:self.y*s} }
}
impl std::ops::Div<nint> for Pti {
  type Output = Pti;
  #[inline]
  fn div(self, s:nint) -> Self::Output { Pti{x:self.x/s,y:self.y/s} }
}

////////////////////////////////////////////////////////////////////////////////

#[derive(Copy,Clone,Eq,PartialEq,Ord,PartialOrd,Debug,Default,Hash)]
pub struct Ptf { x: num, y: num, }

impl std::fmt::Display for Ptf {
  fn fmt(&self, f:&mut std::fmt::Formatter) -> std::fmt::Result {
    write!(f, "({},{})", self.x, self.y)
  }
}

impl Ptf {
  #[inline]
  pub fn new(x:num, y:num) -> Self { Ptf {x,y} } }

impl std::ops::Add for Ptf {
  type Output = Ptf;
  #[inline]
  fn add(self, p:Ptf) -> Self::Output { Ptf{x:self.x.add(p.x),y:self.y.add(p.y)} }
}
impl std::ops::Sub for Ptf {
  type Output = Ptf;
  #[inline]
  fn sub(self, p:Ptf) -> Self::Output { Ptf{x:self.x.sub(p.x),y:self.y.sub(p.y)} }
}
impl std::ops::Mul<num> for Ptf {
  type Output = Ptf;
  #[inline]
  fn mul(self, s:num) -> Self::Output { Ptf{x:self.x.mul(s),y:self.y.mul(s)} }
}
impl std::ops::Div<num> for Ptf {
  type Output = Ptf;
  #[inline]
  fn div(self, s:num) -> Self::Output { Ptf{x:self.x.div(s),y:self.y.div(s)} }
}
impl std::ops::Mul<i32> for Ptf {
  type Output = Ptf;
  #[inline]
  fn mul(self, s:i32) -> Self::Output { Ptf{x:self.x.mul(s),y:self.y.mul(s)} }
}
impl std::ops::Div<i32> for Ptf {
  type Output = Ptf;
  #[inline]
  fn div(self, s:i32) -> Self::Output { Ptf{x:self.x.div(s),y:self.y.div(s)} }
}

