
use crate::num::*;

////////////////////////////////////////////////////////////////////////////////

macro_rules! make_rect {
  ($rect:ident,$pt:ident) => {

#[derive(Copy,Clone,Eq,PartialEq,Debug,Default,Hash)]
pub struct $rect { tl:$pt, br:$pt }

impl std::fmt::Display for $rect {
  fn fmt(&self, f:&mut std::fmt::Formatter) -> std::fmt::Result {
    write!(f, "[{}:{}]", self.tl, self.br)
  }
}

impl $rect {
  pub fn new(p0:$pt, p1:$pt) -> Self {
    $rect {
      tl:$pt{ x:p0.x.min(p1.x), y:p0.y.min(p1.y) },
      br:$pt{ x:p0.x.max(p1.x), y:p0.y.max(p1.y) },
    }
  }
  pub fn is_in(&self, p:$pt) -> bool {
    self.tl.x<=p.x && self.tl.y<=p.y && p.x<=self.br.x && p.y<=self.br.y
  }
  pub fn intersects(&self, r:$rect) -> bool {
    ((self.tl.x).max(r.tl.x) <= (self.br.x).min(r.br.x)) && ((self.tl.y).max(r.tl.y) <= (self.br.y).min(r.br.y))
  }
  pub fn intersection(&self, r:$rect) -> Option<$rect> {
    let t = (self.tl.y).max(r.tl.y);
    let l = (self.tl.x).max(r.tl.x);
    let b = (self.br.y).min(r.br.y);
    let r = (self.br.x).min(r.br.x);
    if l<=r && t<=b {
      Some($rect{tl:$pt{x:l,y:t},br:$pt{x:r,y:b}})
    } else {
      None
    }
  }
}

  }
}

make_rect!{Rect,Pti}
make_rect!{Rectf,Ptf}

////////////////////////////////////////////////////////////////////////////////

#[derive(Copy,Clone,Eq,PartialEq,Debug,Default,Hash)]
pub struct Pti { x: int, y: int, }

impl std::fmt::Display for Pti {
  fn fmt(&self, f:&mut std::fmt::Formatter) -> std::fmt::Result {
    write!(f, "({},{})", self.x, self.y)
  }
}

impl From<(i32,i32)> for Pti {
  fn from((x,y):(i32,i32)) -> Pti {
    Pti::new(int(x),int(y))
  }
}

impl Pti {
  #[inline]
  pub fn new(x:int, y:int) -> Self { Pti {x,y} }
}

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
impl std::ops::Mul<int> for Pti {
  type Output = Pti;
  #[inline]
  fn mul(self, s:int) -> Self::Output { Pti{x:self.x*s,y:self.y*s} }
}
impl std::ops::Div<int> for Pti {
  type Output = Pti;
  #[inline]
  fn div(self, s:int) -> Self::Output { Pti{x:self.x/s,y:self.y/s} }
}

////////////////////////////////////////////////////////////////////////////////

#[derive(Copy,Clone,Eq,PartialEq,Ord,PartialOrd,Debug,Default,Hash)]
pub struct Ptf { x: fix, y: fix, }

impl std::fmt::Display for Ptf {
  fn fmt(&self, f:&mut std::fmt::Formatter) -> std::fmt::Result {
    write!(f, "({},{})", self.x, self.y)
  }
}

impl Ptf {
  #[inline]
  pub fn new(x:fix, y:fix) -> Self { Ptf {x,y} } }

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
impl std::ops::Mul<fix> for Ptf {
  type Output = Ptf;
  #[inline]
  fn mul(self, s:fix) -> Self::Output { Ptf{x:self.x.mul(s),y:self.y.mul(s)} }
}
impl std::ops::Div<fix> for Ptf {
  type Output = Ptf;
  #[inline]
  fn div(self, s:fix) -> Self::Output { Ptf{x:self.x.div(s),y:self.y.div(s)} }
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

