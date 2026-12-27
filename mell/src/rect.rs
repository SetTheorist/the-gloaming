
use crate::point::P;

////////////////////////////////////////////////////////////////////////////////
#[derive(Clone,Copy,Eq,PartialEq,Hash,Default)]
pub struct R { pub bl:P, pub tr:P }
impl std::fmt::Debug for R{fn fmt(&self,f:&mut std::fmt::Formatter)->std::fmt::Result{write!(f,"[{}:{}]",self.bl,self.tr)}}
impl std::fmt::Display for R{fn fmt(&self,f:&mut std::fmt::Formatter)->std::fmt::Result{write!(f,"[{}:{}]",self.bl,self.tr)}}
impl std::ops::Add<P> for R { type Output=R; fn add(self, other:P) -> R { R{bl:self.bl+other, tr:self.tr+other} } }
impl std::ops::Add<&P> for R { type Output=R; fn add(self, &other:&P) -> R { R{bl:self.bl+other, tr:self.tr+other} } }
impl std::ops::Sub<P> for R { type Output=R; fn sub(self, other:P) -> R { R{bl:self.bl-other, tr:self.tr-other} } }
impl std::ops::Sub<&P> for R { type Output=R; fn sub(self, &other:&P) -> R { R{bl:self.bl-other, tr:self.tr-other} } }
impl R {
  pub fn new(p1:P, p2:P) -> Self {
    let xmin = p1.x.min(p2.x);
    let xmax = p1.x.max(p2.x);
    let ymin = p1.y.min(p2.y);
    let ymax = p1.y.max(p2.y);
    R { bl:P{x:xmin,y:ymin}, tr:P{x:xmax,y:ymax} }
  }
  #[inline]
  pub fn size(&self) -> P { (self.tr - self.bl)+(1,1) }
  #[inline]
  pub fn contains(&self, p:P) -> bool {
    (self.bl.x <= p.x && p.x <= self.tr.x) && (self.bl.y <= p.y && p.y <= self.tr.y)
  }
  #[inline]
  pub fn on_boundary(&self, p:P) -> bool {
    p.x==self.bl.x || p.x==self.tr.x || p.y==self.bl.y || p.y==self.tr.y
  }
  #[inline]
  pub fn on_corner(&self, p:P) -> bool {
    (p.x==self.bl.x || p.x==self.tr.x) && (p.y==self.bl.y || p.y==self.tr.y)
  }
  pub fn intersects(&self, r:&R) -> bool {
    let bl_x = self.bl.x.max(r.bl.x);
    let bl_y = self.bl.y.max(r.bl.y);
    let tr_x = self.tr.x.min(r.tr.x);
    let tr_y = self.tr.y.min(r.tr.y);
    (bl_x <= tr_x) && (bl_y <= tr_y)
  }
  pub fn intersection(&self, r:&R) -> Option<R> {
    let bl_x = self.bl.x.max(r.bl.x);
    let bl_y = self.bl.y.max(r.bl.y);
    let tr_x = self.tr.x.min(r.tr.x);
    let tr_y = self.tr.y.min(r.tr.y);
    ((bl_x <= tr_x) && (bl_y <= tr_y)).then_some(R{bl:P{x:bl_x,y:bl_y},tr:P{x:tr_x,y:tr_y}})
  }
  // converts point in rect to index in 1d-array
  pub fn index(&self, p:P) -> Option<usize> {
    if self.contains(p) {
      let xsize = (self.tr.x - self.bl.x+1) as usize;
      let adj = p - self.bl;
      Some(adj.x as usize + xsize * adj.y as usize)
    } else {
      None
    }
  }
  // converts 1d-index to point in rect
  pub fn point(&self, idx:usize) -> Option<P> {
    let size = self.size();
    if idx < size.x as usize*size.y as usize {
      Some(self.bl + P::new((idx%size.x as usize) as i16, (idx/size.x as usize) as i16))
    } else {
      None
    }
  }
  pub fn iter(&self) -> RectIterator { self.into_iter() }
  pub fn boundary_iter(&self) -> RectBoundaryIterator { RectBoundaryIterator::new(*self) }
}
////////////////////
#[derive(Clone,Copy,Debug)]
pub struct RectIterator { span: R, index: usize, }
impl Iterator for RectIterator {
  type Item = P;
  fn next(&mut self) -> Option<P> {
    let res = self.span.point(self.index);
    if !res.is_none() { self.index += 1; }
    res
  }
}
impl IntoIterator for R {
  type Item = P;
  type IntoIter = RectIterator;
  fn into_iter(self) -> Self::IntoIter { RectIterator { span:self, index:0 } }
}
////////////////////
#[derive(Clone,Copy,Debug)]
enum RectBoundaryIteratorState { B, R, T, L, Line, Done }
#[derive(Clone,Copy,Debug)]
pub struct RectBoundaryIterator {
  span: R,
  state: RectBoundaryIteratorState,
  next_point: P,
}
impl RectBoundaryIterator {
  fn new(span:R) -> Self {
    if span.bl.x==span.tr.x || span.bl.y==span.tr.y {
      let state = RectBoundaryIteratorState::Line;
      let next_point = span.bl;
      RectBoundaryIterator { span, state, next_point }
    } else {
      let state = RectBoundaryIteratorState::B;
      let next_point = span.bl;
      RectBoundaryIterator { span, state, next_point }
    }
  }
}
impl Iterator for RectBoundaryIterator {
  type Item = P;
  fn next(&mut self) -> Option<P> {
    match self.state {
      RectBoundaryIteratorState::B => {
        let res = Some(self.next_point);
        self.next_point.x += 1;
        if self.next_point.x+1 > self.span.tr.x {
          self.state = RectBoundaryIteratorState::R;
        }
        res
      }
      RectBoundaryIteratorState::R => {
        let res = Some(self.next_point);
        self.next_point.y += 1;
        if self.next_point.y+1 > self.span.tr.y {
          self.state = RectBoundaryIteratorState::T;
        }
        res
      }
      RectBoundaryIteratorState::T => {
        let res = Some(self.next_point);
        self.next_point.x -= 1;
        if self.next_point.x == self.span.bl.x {
          self.state = RectBoundaryIteratorState::L;
        }
        res
      }
      RectBoundaryIteratorState::L => {
        let res = Some(self.next_point);
        self.next_point.y -= 1;
        if self.next_point.y == self.span.bl.y {
          self.state = RectBoundaryIteratorState::Done;
        }
        res
      }
      RectBoundaryIteratorState::Line => {
        let res = Some(self.next_point);
        if self.next_point == self.span.tr {
          self.state = RectBoundaryIteratorState::Done;
        } else if self.span.bl.x == self.span.tr.x {
          self.next_point.y += 1;
        } else {
          self.next_point.x += 1;
        }
        res
      }
      RectBoundaryIteratorState::Done => None,
    }
  }
}
