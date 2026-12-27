

use crate::point::P;
use crate::rect::R;

#[derive(Clone,Eq,PartialEq)]
pub struct BitGrid {
  // TODO: make dynamic origin? (bbox)
  pub size:P,
  pub bits:Box<[u64]>,
}

impl std::fmt::Debug for BitGrid {
  fn fmt(&self, f:&mut std::fmt::Formatter) -> std::fmt::Result {
    write!(f, "BitGrid[{},\n", self.size)?;
    for y in (0..self.size.y).rev() {
      for x in 0..self.size.x {
        write!(f, "{}", if self.get(P{x,y}){'1'}else{'0'})?;
      }
      writeln!(f)?;
    }
    writeln!(f,"]")?;
    Ok(())
  }
}

impl BitGrid {
  pub fn new(size:P) -> Self {
    let bits = vec![0; (size.y as usize*size.x as usize).div_ceil(64)];
    BitGrid { size, bits:bits.into() }
  }
  pub fn new_full(size:P) -> Self {
    let bits = vec![0xFFFF_FFFF_FFFF_FFFF; (size.y as usize*size.x as usize).div_ceil(64)];
    let mut b = BitGrid { size, bits:bits.into() };
    b.clear_tail();
    b
  }
  pub fn new_rect(size:P,rect:R) -> Self {
    let mut b = BitGrid::new(size);
    // inefficient
    for p in rect.iter() { b.set(p, true); }
    b
  }
  pub fn from_fn_idx(size:P, f:impl Fn(usize)->bool) -> Self {
    // TODO: make this more efficient
    let mut ret = BitGrid::new(size);
    for y in 0..size.y {
      for x in 0..size.x {
        let b = f(y as usize*size.x as usize + x as usize);
        ret.set(P{x,y}, b);
      }
    }
    ret
  }
  fn idx(&self, p:P) -> Option<(usize,u64)> {
    if p.x<0||p.x>=self.size.x||p.y<0||p.y>=self.size.y {
      None
    } else {
      let i = p.y as usize*self.size.x as usize + p.x as usize;
      Some((i/64, 1<<(i%64)))
    }
  }
  fn clear_tail(&mut self) {
    let n = self.size.x as usize * self.size.y as usize;
    let rem = n % 64;
    if rem != 0 && let Some(last) = self.bits.last_mut() {
      *last &= (1u64 << rem) - 1;
    }
  }
  ////////////////////
  pub fn clear(&mut self) {
    self.bits.fill(0x0000_0000);
  }
  pub fn fill(&mut self) {
    self.bits.fill(0xFFFF_FFFF_FFFF_FFFF);
    self.clear_tail();
  }
  pub fn invert(&mut self) {
    self.bits.iter_mut().for_each(|c|{*c=!*c;});
    self.clear_tail();
  }
  ////////////////////
  #[must_use] pub fn or(&self, b:&BitGrid) -> BitGrid { let mut a = self.clone(); a.or_with(b); a }
  #[must_use] pub fn or_not(&self, b:&BitGrid) -> BitGrid { let mut a = self.clone(); a.or_not_with(b); a }
  #[must_use] pub fn and(&self, b:&BitGrid) -> BitGrid { let mut a = self.clone(); a.and_with(b); a }
  #[must_use] pub fn and_not(&self, b:&BitGrid) -> BitGrid { let mut a = self.clone(); a.and_not_with(b); a }
  #[must_use] pub fn xor(&self, b:&BitGrid) -> BitGrid { let mut a = self.clone(); a.xor_with(b); a }
  //
  pub fn or_with(&mut self, b:&BitGrid) {
    assert!(self.size==b.size);
    for (i,c) in self.bits.iter_mut().enumerate() {
      *c |= b.bits[i];
    }
    self.clear_tail();
  }
  pub fn or_not_with(&mut self, b:&BitGrid) {
    assert!(self.size==b.size);
    for (i,c) in self.bits.iter_mut().enumerate() {
      *c |= !b.bits[i];
    }
    self.clear_tail();
  }
  pub fn and_with(&mut self, b:&BitGrid) {
    assert!(self.size==b.size);
    for (i,c) in self.bits.iter_mut().enumerate() {
      *c &= b.bits[i];
    }
    self.clear_tail();
  }
  pub fn and_not_with(&mut self, b:&BitGrid) {
    assert!(self.size==b.size);
    for (i,c) in self.bits.iter_mut().enumerate() {
      *c &= !b.bits[i];
    }
    self.clear_tail();
  }
  pub fn xor_with(&mut self, b:&BitGrid) {
    assert!(self.size==b.size);
    for (i,c) in self.bits.iter_mut().enumerate() {
      *c ^= b.bits[i];
    }
    self.clear_tail();
  }
  ////////////////////
  pub fn get(&self, p:P) -> bool {
    if let Some((idx,mask)) = self.idx(p) {
      (self.bits[idx] & mask) != 0
    } else {
      // log::warn!();
      false
    }
  }
  pub fn set(&mut self, p:P, x:bool) -> bool {
    if let Some((idx,mask)) = self.idx(p) {
      let old = (self.bits[idx] & mask) != 0;
      if x {
        self.bits[idx] |= mask;
      } else {
        self.bits[idx] &= !mask;
      }
      old
    } else {
      // log::warn!();
      false
    }
  }
  pub fn iter_true(&self) -> impl Iterator<Item=P>/*+'_*/ {
    // TODO: terrible implementation
    let mut vec = Vec::default();
    for y in 0..self.size.y {
      for x in 0..self.size.x {
        if self.get(P{x,y}) {
          vec.push(P{x,y});
        }
      }
    }
    vec.into_iter()
  }
  pub fn iter_false(&self) -> impl Iterator<Item=P>/*+'_*/ {
    // TODO: terrible implementation
    let mut vec = Vec::default();
    for y in 0..self.size.y {
      for x in 0..self.size.x {
        if !self.get(P{x,y}) {
          vec.push(P{x,y});
        }
      }
    }
    vec.into_iter()
  }
}

impl std::ops::BitOrAssign<&BitGrid> for BitGrid { fn bitor_assign(&mut self, b:&BitGrid) { self.or_with(b); } }
impl std::ops::BitAndAssign<&BitGrid> for BitGrid { fn bitand_assign(&mut self, b:&BitGrid) { self.and_with(b); } }
impl std::ops::BitXorAssign<&BitGrid> for BitGrid { fn bitxor_assign(&mut self, b:&BitGrid) { self.xor_with(b); } }

