
use crate::point::P;

////////////////////////////////////////////////////////////////////////////////

// Bresenham line from a to b, inclusive.
pub fn line(a:P, b:P) -> Vec<P> {
  let mut pts = Vec::new();
  let (dx, dy) = ((b.x - a.x).abs(), -(b.y - a.y).abs());
  let (sx, sy) = (if a.x<b.x {1} else {-1}, if a.y<b.y {1} else {-1});
  let mut err = dx + dy;
  let mut p = a;
  loop {
    pts.push(p);
    if p == b { break; }
    let e2 = 2 * err;
    if e2 >= dy { err += dy; p.x += sx; }
    if e2 <= dx { err += dx; p.y += sy; }
  }
  pts
}

// A 4-connected line: like line() but never steps diagonally.
pub fn line4(a:P, b:P, xbias:bool) -> Vec<P> {
  let pts = line(a, b);
  let mut out = Vec::with_capacity(a.dist_l1(b) as usize);
  if xbias {
    for (i, &p) in pts.iter().enumerate() {
      if i > 0 {
        let prev = pts[i-1];
        if prev.x!=p.x && prev.y!=p.y {
          out.push(P::new(p.x, prev.y));
        }
      }
      out.push(p);
    }
  } else {
    for (i, &p) in pts.iter().enumerate() {
      if i > 0 {
        let prev = pts[i-1];
        if prev.x!=p.x && prev.y!=p.y {
          out.push(P::new(prev.x, p.y));
        }
      }
      out.push(p);
    }
  }
  out
}

// axis-aligned path from a to b with one corner
pub fn ell_path(a:P, b:P, horiz_first:bool) -> Vec<P> {
  let corner = if horiz_first {P{x:b.x,y:a.y}} else {P{x:a.x,y:b.y}};
  let mut pts = line(a, corner);
  pts.pop();
  pts.extend(line(corner, b));
  pts
}

////////////////////////////////////////////////////////////////////////////////

#[derive(Clone,Debug,Eq,PartialEq)]
pub struct Stamp(pub Vec<P>);

impl Stamp {
  // Offsets of a square brush of side width (>= 1), centred as well as possible.
  pub fn square(width:u16) -> Self {
    let w = width.max(1) as i16;
    let lo = -(w-1)/2;
    let hi = w/2;
    let mut v = Vec::new();
    for y in lo..=hi {
      for x in lo..=hi {
        v.push(P{x,y});
      }
    }
    Stamp(v)
  }
  // Offsets of a disc of radius r (r = 0 is a single cell).
  pub fn disc(r:u16) -> Self {
    let r = r as i16;
    let r2 = (r as i32 * r as i32) as f64 + 0.5 * r as f64;
    let mut v = Vec::new();
    for y in -r..=r {
      for x in -r..=r {
        if (x as i32 * x as i32 + y as i32 * y as i32) as f64 <= r2 {
          v.push(P{x,y});
        }
      }
    }
    Stamp(v)
  }
  // Cells inside the axis-aligned ellipse with the given centre and radii.
  pub fn ellipse(center:P, rx:i16, ry:i16) -> Self {
    let (rx, ry) = (rx.max(0),ry.max(0));
    let fx = rx as f64 + 0.5;
    let fy = ry as f64 + 0.5;
    let mut v = Vec::new();
    let (x0,x1) = (center.x - rx, center.x + rx);
    let (y0,y1) = (center.x - rx, center.x + rx);
    for y in y0..=y1 {
      for x in x0..=x1 {
        let dx = (x - center.x) as f64 / fx;
        let dy = (y - center.y) as f64 / fy;
        if dx * dx + dy * dy <= 1.0 {
          v.push(P{x,y});
        }
      }
    }
    Stamp(v)
  }
  // Stamp along path, de-duplicated, preserving first-visit order.
  pub fn stroke(&self, path: &[P]) -> Vec<P> {
    let mut seen = std::collections::HashSet::new();
    let mut out = Vec::new();
    for &p in path {
      for &b in &self.0 {
        let q = p + b;
        if seen.insert(q) {
          out.push(q);
        }
      }
    }
    out
  }
}

////////////////////////////////////////////////////////////////////////////////

#[derive(Clone,Copy,Debug)]
pub struct LineIter {
  dx:i16,
  dy:i16,
  sx:i16,
  sy:i16,
  err:i16,
  p:P,
  a:P,
  b:P,
  pub done:bool,
}
impl LineIter {
  pub fn new(a:P,b:P) -> Self {
    let (dx, dy) = ((b.x - a.x).abs(), -(b.y - a.y).abs());
    let (sx, sy) = (if a.x<b.x {1} else {-1}, if a.y<b.y {1} else {-1});
    let err = dx + dy;
    let p = a;
    let done = false;
    LineIter { dx, dy, sx, sy, err, p, a, b, done }
  }
  pub fn len(&self) -> usize {
    if self.done {0} else {1 + self.p.dist_linf(self.b) as usize}
  }
}
impl Iterator for LineIter {
  type Item = P;
  fn next(&mut self) -> Option<P> {
    if self.done {return None;}
    let ret = self.p;
    let e2 = 2*self.err;
    if e2>=self.dy { self.err+=self.dy; self.p.x+=self.sx; }
    if e2<=self.dx { self.err+=self.dx; self.p.y+=self.sy; }
    if ret==self.b {self.done=true;}
    Some(ret)
  }
  fn size_hint(&self) -> (usize,Option<usize>) {
    let l = self.len();
    (l, Some(l))
  }
}

////////////////////////////////////////////////////////////////////////////////

