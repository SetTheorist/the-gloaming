
use crate::geom::*;
use crate::monster::*;

#[derive(Clone,Copy,Debug,Default)]
pub struct Cell {
  //
  pub clear:bool,
  pub passable:bool,
  pub glyph:char,
  pub seen:bool,
  pub carries_scent:bool,
  //
  pub monster:Option<usize>,
  pub player:bool,
  pub player_scent:f32,
  pub tmp:f32,
}

pub struct Map {
  pub w:i16,
  pub h:i16,
  pub cells:Vec<Cell>,
  pub player:Pt,
  pub monsters:Vec<Monster>
}

impl Map {
  pub fn new(w:i16,h:i16) -> Self {
    let cells = vec![Cell{glyph:' ',player_scent:0.0,passable:true,clear:true,carries_scent:true,..Cell::default()};(1+w*h) as usize];
    let player = (10,10).into();
    let monsters = Vec::default();
    Map { w, h, cells, player, monsters, }
  }

  fn idx(&self, p:Pt) -> usize {
    if p.x<0||p.y<0||p.x>=self.w||p.y>=self.h {
      0
    } else {
      (1 + p.y*self.w + p.x) as usize
    }
  }
  pub fn get(&self, p:Pt) -> &Cell {
    let i = self.idx(p);
    &self.cells[i]
  }
  pub fn get_mut(&mut self, p:Pt) -> &mut Cell {
    let i = self.idx(p);
    &mut self.cells[i]
  }

  pub fn update_scent(&mut self) {
    self.cells[0].player_scent = 0.0;
    for c in self.cells.iter_mut() {
      if c.player { c.player_scent = 1.0; }
      c.tmp = c.player_scent;
    }

    for y in 0..self.h {
      for x in 0..self.w {
        let p = Pt::new(x,y);
        //
        let i = self.idx(p);
        let iu = self.idx(p+Pt::new(0,-1));
        let id = self.idx(p+Pt::new(0, 1));
        let il = self.idx(p+Pt::new(-1,0));
        let ir = self.idx(p+Pt::new( 1,0));
        //
        let s = self.cells[i].player_scent;
        let d = s/8.0;
        let mut dd = 0.0;
        if iu!=0 && self.cells[iu].passable { self.cells[iu].tmp += d; dd += d; }
        if id!=0 && self.cells[id].passable { self.cells[id].tmp += d; dd += d; }
        if il!=0 && self.cells[il].passable { self.cells[il].tmp += d; dd += d; }
        if ir!=0 && self.cells[ir].passable { self.cells[ir].tmp += d; dd += d; }
        self.cells[i].tmp -= dd;
      }
    }
    for c in self.cells.iter_mut() {
      c.player_scent = if !c.carries_scent || !c.passable || c.tmp<1.0/256.0 {
        0.0
      } else {
        (c.tmp-1.0/128.0).clamp(0.0,1.0)
      };
    }
  }
}


