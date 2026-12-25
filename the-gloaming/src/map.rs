
use std::collections::HashMap;
use crate::tincture::*;

/*
pub struct TerrainData {
  glyph: Glyph,
  passable: bool,
  clear: bool,
}
*/

#[derive(Copy,Clone,Eq,PartialEq,Hash,Default)]
pub enum Terrain {
  #[default]
  Clear,
  Wall,
  Water,
}
impl Terrain {
  pub fn clear(self) -> bool {
    match self {
      Terrain::Wall => false,
      _ => true,
    }
  }
  pub fn passable(self) -> bool {
    match self {
      Terrain::Clear => true,
      _ => false,
    }
  }
}

#[derive(Copy,Clone,Eq,PartialEq,Hash)]
pub enum Fixture {
  Door(bool,bool), //(closed,locked)
}
impl Fixture {
  pub fn clear(self) -> bool {
    match self {
      Fixture::Door(false,_) => true,
      _ => false,
    }
  }
  pub fn passable(self) -> bool {
    match self {
      Fixture::Door(false,_) => true,
      _ => false,
    }
  }
}

#[derive(Copy,Clone,Eq,PartialEq,Hash,Default)]
pub struct Cell {
  pub terrain: Terrain,
  pub fixture: Option<Fixture>,
  pub items: Option<usize>, // index into map itemsets list
  pub creature: Option<usize>, // index into map creatures list
  pub passable: bool,
  pub clear: bool,
}
impl Cell {
  pub fn update(&mut self) {
    self.passable = self.terrain.passable() && self.fixture.map(Fixture::passable).unwrap_or(true);
    self.clear = self.terrain.clear() && self.fixture.map(Fixture::clear).unwrap_or(true);
  }
}

#[derive(Clone)]
pub struct Map {
  pub w:u32,
  pub h:u32,
  pub cells: Vec<Cell>,
  pub itemsets: Vec<Vec<usize>>,
  pub creatures: Vec<usize>,
  pub regions: Vec<()>,
  //
  pub lights: Vec<()>,
  pub lighting: Vec<()>,
  pub passable: Vec<bool>,
  pub clear: Vec<bool>,
}





