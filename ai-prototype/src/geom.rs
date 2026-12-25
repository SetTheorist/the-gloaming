
////////////////////////////////////////////////////////////////////////////////

#[derive(Copy,Clone,Eq,PartialEq,Default,Hash)]
pub struct Pt { pub x: i32, pub y: i32, }

impl std::fmt::Debug for Pt {
  fn fmt(&self, f:&mut std::fmt::Formatter) -> std::fmt::Result {
  write!(f, "({},{})", self.x, self.y)
  }
}
impl std::fmt::Display for Pt {
  fn fmt(&self, f:&mut std::fmt::Formatter) -> std::fmt::Result {
  write!(f, "({},{})", self.x, self.y)
  }
}

impl From<(i32,i32)> for Pt {
  fn from((x,y):(i32,i32)) -> Pt {
    Pt::new(x,y)
  }
}

impl Pt {
  #[inline]
  pub fn new(x:i32, y:i32) -> Self {
    Pt {x,y}
  }
  #[inline]
  pub fn d2(self,p:Pt) -> i32 {
    let d = (self-p);
    d.x*d.x + d.y*d.y
  }
}

impl std::ops::Add for Pt {
  type Output = Pt;
  #[inline]
  fn add(self, p:Pt) -> Self::Output { Pt{x:self.x+p.x,y:self.y+p.y} }
}
impl std::ops::Sub for Pt {
  type Output = Pt;
  #[inline]
  fn sub(self, p:Pt) -> Self::Output { Pt{x:self.x-p.x,y:self.y-p.y} }
}
impl std::ops::Mul<i32> for Pt {
  type Output = Pt;
  #[inline]
  fn mul(self, s:i32) -> Self::Output { Pt{x:self.x*s,y:self.y*s} }
}
impl std::ops::Div<i32> for Pt {
  type Output = Pt;
  #[inline]
  fn div(self, s:i32) -> Self::Output { Pt{x:self.x/s,y:self.y/s} }
}

////////////////////////////////////////////////////////////////////////////////

#[derive(Clone,Copy,Debug,Eq,PartialEq)]
pub struct LineIter {
  bx:i32, by:i32,
  dx:i32, dy:i32,
  sx:i32, sy:i32,
  x:i32, y:i32,
  err:i32,
  n:usize,
}

impl LineIter {
  pub fn new(a:Pt,b:Pt) -> Self {
    let (bx,by) = (b.x,b.y);
    let (dx,dy) = ((b.x-a.x).abs(), (b.y-a.y).abs());
    let (sx,sy) = ((b.x-a.x).signum(), (b.y-a.y).signum());
    let (x,y) = (a.x,a.y);
    let err = dx-dy;
    let n = (dx.max(dy) - 1).max(0) as usize;
    LineIter { bx,by, dx,dy, sx,sy, x,y, err, n }
  }
}
impl Iterator for LineIter {
  type Item = Pt;
  fn next(&mut self) -> Option<Self::Item> {
    let e2 = self.err*2;
    if e2 > -self.dy {
      self.err -= self.dy;
      self.x += self.sx;
    }
    if e2 < self.dx {
      self.err += self.dx;
      self.y += self.sy;
    }
    if self.x==self.bx && self.y==self.by {
      (self.dx,self.dy) = (0,0);
      None
    } else {
      self.n -= 1;
      Some(Pt::new(self.x,self.y))
    }
  }
  fn size_hint(&self) -> (usize, Option<usize>) {
    (self.n, Some(self.n))
  }
}

// The cells strictly between two cells, on a straight line.
pub fn between(a: Pt, b: Pt) -> Vec<Pt> {
  LineIter::new(a,b).collect()
}

