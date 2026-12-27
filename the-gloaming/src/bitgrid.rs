

use crate::geom::*;

#[derive(Clone)]
pub struct BitGrid {
  pub w:i16,
  pub h:i16,
  pub row:i16,
  pub bits:Vec<u32>,
}

impl std::fmt::Debug for BitGrid {
  fn fmt(&self, f:&mut std::fmt::Formatter) -> std::fmt::Result {
    write!(f, "BitGrid[w:{},h:{},row:{},\n", self.w, self.h, self.row)?;
    for i in 0..self.h {
      for j in 0..self.row {
        write!(f, "{:032b}", self.bits[(i*self.row + j) as usize])?;
      }
    writeln!(f)?;
    }
    writeln!(f,"]")?;
    Ok(())
  }
}

impl BitGrid {
  pub fn new(w:i16,h:i16) -> Self {
    let row = (w+31)/32;
    let bits = vec![0; (h*row) as usize];
    BitGrid { w, h, row, bits }
  }
  fn idx(&self, p:Pt) -> Option<(usize,u32)> {
    if p.x<0||p.x>=self.w||p.y<0||p.y>=self.h {
      // log::warn!() ?
      None
    } else {
      Some(((p.y*self.row + p.x/32) as usize, 1_u32<<(p.x%32)))
    }
  }
  ////////////////////
  pub fn clear(&mut self) {
    self.bits.fill(0x0000_0000);
  }
  pub fn fill(&mut self) {
    self.bits.fill(0xFFFF_FFFF);
  }
  pub fn invert(&mut self) {
    self.bits.iter_mut().for_each(|c|{*c=!*c;});
  }
  ////////////////////
  pub fn or_with(&mut self, b:&BitGrid) {
    assert!(self.w==b.w && self.h==b.h);
    for (i,c) in self.bits.iter_mut().enumerate() {
      *c |= b.bits[i];
    }
  }
  pub fn and_with(&mut self, b:&BitGrid) {
    assert!(self.w==b.w && self.h==b.h);
    for (i,c) in self.bits.iter_mut().enumerate() {
      *c &= b.bits[i];
    }
  }
  pub fn xor_with(&mut self, b:&BitGrid) {
    assert!(self.w==b.w && self.h==b.h);
    for (i,c) in self.bits.iter_mut().enumerate() {
      *c ^= b.bits[i];
    }
  }
  ////////////////////
  pub fn get(&self, p:Pt) -> bool {
    if let Some((idx,mask)) = self.idx(p) {
      (self.bits[idx] & mask) != 0
    } else {
      // log::warn!();
      false
    }
  }
  pub fn set(&mut self, p:Pt, x:bool) -> bool {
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
}
