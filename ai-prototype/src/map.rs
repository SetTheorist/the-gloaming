
#[derive(Clone,Copy,Debug,Default)]
pub struct Cell {
  //
  clear:bool,
  passable:bool,
  glyph:char,
  //
  monster:Option<usize>,
  player:bool,
  player_scent:f32,
  tmp:f32,
}

pub struct Map {
  w:i32,
  h:i32,
  cells:Vec<Cell>,
}

impl Map {
  pub fn new(w:i32,h:i32) -> Self {
    let cells = vec![Cell::default();(1+w*h) as usize];
    Map { w, h, cells }
  }

  fn idx(&self, x:i32, y:i32) -> usize {
    if x<0||y<0||x>=self.w||y>=self.h {
      0
    } else {
      (1 + y*self.w + x) as usize
    }
  }
  pub fn get(&self, x:i32, y:i32) -> &Cell {
    let i = self.idx(x,y);
    &self.cells[i]
  }
  pub fn get_mut(&mut self, x:i32,y:i32) -> &mut Cell {
    let i = self.idx(x,y);
    &mut self.cells[i]
  }
}
