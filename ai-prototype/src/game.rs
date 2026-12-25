
use crate::monster::*;
use crate::player::*;
use crate::map::*;
use crate::rng::*;

pub struct Game {
  map: Map,
  player: Player,
  monsters: Vec<Monster>,
  rng: Rng,
}
