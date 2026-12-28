
use crate::point::P;
use crate::rect::R;

#[derive(Clone, Debug, PartialEq)]
pub struct Grid<T> {
  w: i16,
  h: i16,
  cells: Vec<T>,
}

impl<T:Clone> Grid<T> {
  pub fn new(w:i16, h:i16, fill:T) -> Self {
    let (w, h) = (w.max(0), h.max(0));
    Grid { w, h, cells:vec![fill; (w * h) as usize] }
  }

  pub fn fill(&mut self, v:T) {
    self.cells.iter_mut().for_each(|c| *c = v.clone());
  }
}

impl<T> Grid<T> {
  pub fn from_fn(w:i16, h:i16, mut f:impl FnMut(P)->T) -> Self {
    let (w, h) = (w.max(0), h.max(0));
    let mut cells = Vec::with_capacity(w as usize * h as usize);
    for y in 0..h { for x in 0..w { cells.push(f(P::new(x, y))); } }
    Grid { w, h, cells }
  }

  #[inline] pub fn width(&self) -> i16 { self.w }
  #[inline] pub fn height(&self) -> i16 { self.h }
  #[inline] pub fn bounds(&self) -> R { R::new((0, 0).into(), (self.w,self.h).into()) }
  #[inline] pub fn len(&self) -> usize { self.cells.len() }
  #[inline] pub fn is_empty(&self) -> bool { self.cells.is_empty() }

  #[inline]
  pub fn in_bounds(&self, p:P) -> bool {
    p.x >= 0 && p.y >= 0 && p.x < self.w && p.y < self.h
  }
  #[inline]
  pub fn idx(&self, p:P) -> Option<usize> {
    self.in_bounds(p).then(|| (p.y * self.w + p.x) as usize)
  }
  #[inline]
  pub fn pos_of(&self, idx:usize) -> P {
    P::new(idx as i16 % self.w, idx as i16 / self.w)
  }
  #[inline]
  pub fn get(&self, p:P) -> Option<&T> {
    self.idx(p).map(|i| &self.cells[i])
  }
  #[inline]
  pub fn get_mut(&mut self, p:P) -> Option<&mut T> {
    self.idx(p).map(move |i| &mut self.cells[i])
  }
  // returns false if out of bounds.
  #[inline]
  pub fn set(&mut self, p:P, v:T) -> bool {
    match self.idx(p) {
      Some(i) => { self.cells[i] = v; true }
      None => false,
    }
  }

  #[inline] pub fn cells(&self) -> &[T] { &self.cells }
  #[inline] pub fn cells_mut(&mut self) -> &mut [T] { &mut self.cells }

  pub fn iter(&self) -> impl Iterator<Item = (P, &T)> {
    let w = self.w;
    self.cells.iter().enumerate().map(move |(i, v)| (P::new(i as i16 % w, i as i16 / w), v))
  }

  pub fn iter_mut(&mut self) -> impl Iterator<Item = (P, &mut T)> {
    let w = self.w;
    self.cells.iter_mut().enumerate().map(move |(i, v)| (P::new(i as i16 % w, i as i16 / w), v))
  }

  pub fn map<U>(&self, mut f:impl FnMut(&T) -> U) -> Grid<U> {
    Grid { w:self.w, h:self.h, cells:self.cells.iter().map(&mut f).collect() }
  }
}

impl<T> std::ops::Index<P> for Grid<T> {
  type Output = T;
  fn index(&self, p:P) -> &T {
    let i = self.idx(p).unwrap_or_else(|| panic!("position {p:?} out of bounds {}x{}", self.w, self.h));
    &self.cells[i]
  }
}

impl<T> std::ops::IndexMut<P> for Grid<T> {
  fn index_mut(&mut self, p:P) -> &mut T {
    let (w, h) = (self.w, self.h);
    let i = self.idx(p).unwrap_or_else(|| panic!("position {p:?} out of bounds {w}x{h}"));
    &mut self.cells[i]
  }
}

