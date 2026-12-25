
use crate::geom::*;

#[derive(Clone,Debug)]
pub struct Monster {
  //
  hp:i32,
  loc:Pt,
  to_hit:i32,
  damage:i32,
  energy:i32,
  speed:i32,
  //
  mind:Mind,
}

////////////////////////////////////////////////////////////////////////////////

#[derive(Clone,Copy,Eq,PartialEq,Hash,Debug)]
pub enum Event {
  Heard(i32), // noise
  Smelled(i32), // odor
  Perceived(usize), // creature
  LostContact(usize), // creature
  Damaged(usize,i32), // by,amount
  SawFriend(usize,State), // creature,state
  GroupLoss(usize,usize), // member,killer
  Cry(usize,usize), // victim,attacker
  Blocked(usize), // turns
}

#[derive(Clone,Copy,Eq,PartialEq,Hash,Debug)]
pub enum Result {
  Acted(i32), // cost
  Replace(Goal),
  Done,
}

#[derive(Clone,Copy,Eq,PartialEq,Hash,Debug)]
pub enum State {
  Asleep, Alert, Hunting, Unaware, Fleeing,
}
#[derive(Clone,Copy,Eq,PartialEq,Hash,Debug)]
pub enum Goal {
  Idle,
  Guard(Pt,i32), // cell,leash
  Wander(Pt), // waypoint
  Follow(usize,i32), // creature,distance
  Investigate(Pt,u32), // cell,turns_left
  Flee(usize,Pt), // threat,refuge
}

#[derive(Clone,Copy,Eq,PartialEq,Hash,Debug)]
pub struct Grudge {
  creature:usize,
  turns_left:usize,
  impact:i32,
}

#[derive(Clone,Debug)]
pub struct Mind {
  nerve:i32,
  enraged:bool,
  state:State,
  goals:Vec<Goal>,
  grudges:Vec<Grudge>,
}

