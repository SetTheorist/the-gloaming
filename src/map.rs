
use crate::tincture::*;

#[derive(Clone,Copy,Debug,Default,PartialEq)]
pub struct Glyph {
  ch: char,
  fg: Rgb,
  bg: Option<Rgb>,
}

pub struct Terrain;
pub struct Fixture;

pub struct Cell {
  terrain: Terrain,
  fixture: Option<Fixture>,
  items: Option<usize>,
  creature: Option<usize>,
}
