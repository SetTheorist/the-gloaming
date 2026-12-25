
#[derive(Clone,Copy,Debug)]
pub struct Player {
  x:i32,
  y:i32,
  hp:i32,
  hp_max:i32,
  to_hit:i32,
  speed:i32,
  energy:i32,
  mp:i32,
}

impl Player {
}

pub enum PlayerAct {
  Move{dx:i32,dy:i32}
}

