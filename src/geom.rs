
use crate::fixed::*;

////////////////////////////////////////////////////////////////////////////////

#[derive(Copy,Clone,Eq,PartialEq,Ord,PartialOrd,Debug,Default,Hash)]
pub struct Rect { l: i32, t: i32, w: i32, h: i32 }

impl std::fmt::Display for Rect {
  fn fmt(&self, f:&mut std::fmt::Formatter) -> std::fmt::Result {
    write!(f, "[{}:{},{}:{}]", self.l, self.w, self.t, self.h)
  }
}

////////////////////////////////////////////////////////////////////////////////

#[derive(Copy,Clone,Eq,PartialEq,Ord,PartialOrd,Debug,Default,Hash)]
pub struct Rectf { l: num, t: num, w: num, h: num }

impl std::fmt::Display for Rectf {
  fn fmt(&self, f:&mut std::fmt::Formatter) -> std::fmt::Result {
    write!(f, "[{}:{},{}:{}]", self.l, self.w, self.t, self.h)
  }
}


////////////////////////////////////////////////////////////////////////////////

#[derive(Copy,Clone,Eq,PartialEq,Ord,PartialOrd,Debug,Default,Hash)]
pub struct Point { x: i32, y: i32, }

impl std::fmt::Display for Point {
  fn fmt(&self, f:&mut std::fmt::Formatter) -> std::fmt::Result {
    write!(f, "({},{})", self.x, self.y)
  }
}

impl Point {
  #[inline]
  pub fn new(x:i32, y:i32) -> Self { Point {x,y} } }

impl std::ops::Add for Point {
  type Output = Point;
  #[inline]
  fn add(self, p:Point) -> Self::Output { Point{x:self.x.saturating_add(p.x),y:self.y.saturating_add(p.y)} }
}
impl std::ops::Sub for Point {
  type Output = Point;
  #[inline]
  fn sub(self, p:Point) -> Self::Output { Point{x:self.x.saturating_sub(p.x),y:self.y.saturating_sub(p.y)} }
}
impl std::ops::Mul<i32> for Point {
  type Output = Point;
  #[inline]
  fn mul(self, s:i32) -> Self::Output { Point{x:self.x.saturating_mul(s),y:self.y.saturating_mul(s)} }
}
impl std::ops::Div<i32> for Point {
  type Output = Point;
  #[inline]
  fn div(self, s:i32) -> Self::Output { Point{x:self.x.saturating_div(s),y:self.y.saturating_div(s)} }
}

////////////////////////////////////////////////////////////////////////////////

#[derive(Copy,Clone,Eq,PartialEq,Ord,PartialOrd,Debug,Default,Hash)]
pub struct Pointf { x: num, y: num, }

impl std::fmt::Display for Pointf {
  fn fmt(&self, f:&mut std::fmt::Formatter) -> std::fmt::Result {
    write!(f, "({},{})", self.x, self.y)
  }
}

impl Pointf {
  #[inline]
  pub fn new(x:num, y:num) -> Self { Pointf {x,y} } }

impl std::ops::Add for Pointf {
  type Output = Pointf;
  #[inline]
  fn add(self, p:Pointf) -> Self::Output { Pointf{x:self.x.add(p.x),y:self.y.add(p.y)} }
}
impl std::ops::Sub for Pointf {
  type Output = Pointf;
  #[inline]
  fn sub(self, p:Pointf) -> Self::Output { Pointf{x:self.x.sub(p.x),y:self.y.sub(p.y)} }
}
impl std::ops::Mul<num> for Pointf {
  type Output = Pointf;
  #[inline]
  fn mul(self, s:num) -> Self::Output { Pointf{x:self.x.mul(s),y:self.y.mul(s)} }
}
impl std::ops::Div<num> for Pointf {
  type Output = Pointf;
  #[inline]
  fn div(self, s:num) -> Self::Output { Pointf{x:self.x.div(s),y:self.y.div(s)} }
}
impl std::ops::Mul<i32> for Pointf {
  type Output = Pointf;
  #[inline]
  fn mul(self, s:i32) -> Self::Output { Pointf{x:self.x.mul(s),y:self.y.mul(s)} }
}
impl std::ops::Div<i32> for Pointf {
  type Output = Pointf;
  #[inline]
  fn div(self, s:i32) -> Self::Output { Pointf{x:self.x.div(s),y:self.y.div(s)} }
}

