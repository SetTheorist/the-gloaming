
use crate::geom::Pti;
use crate::id::{CreatureId,FactionId};

#[derive(Clone,Copy,PartialEq,Eq,Debug)]
pub enum State {
  Alert,
  Asleep,
  Fleeing,
  Hunting,
  Unaware,
}

#[derive(Clone,Copy,PartialEq,Eq,Debug)]
pub enum Role {
  Guard,
  Leader,
  Member,
}

#[derive(Clone,Copy,PartialEq,Eq,Debug)]
pub enum Sense {
  Sight,
  Told,
}

#[derive(Clone,Copy,PartialEq,Eq,Debug)]
pub enum Refuge {
  Cell{cell:Pti},
  Cover,
  Fellow(usize),
  Field,
}

#[derive(Clone,Copy,Debug,Eq,PartialEq)]
pub struct Contact {
  pub who: usize,
  pub cell: Pti,
  pub turn: u32,
  pub heading: Option<Pti>,
  pub by: Sense,
}

#[derive(Clone,Copy,PartialEq,Eq,Debug)]
pub enum Goal {
  Chase,
  Flee { threat: Pti, refuge: Refuge, left: Option<u32> }, // `left` is the count of T10.3's flight; a flight by nerve has none.
  Follow { who: usize, dist: i32 },
  Guard { cell: Pti, leash:i32 },
  Idle,
  Investigate { cell: Pti, left: Option<u32> }, // `left` is none until it arrives, then the turns of search that remain.
  Lurk{cell:Pti,contact:Contact},
  Wander{waypoint:Pti},
}

#[derive(Clone,Copy,Debug,Eq,PartialEq)]
enum Outcome {
  Acted{cost:u32},
  Done,
  Replace{goal:Goal},
}

#[derive(Clone,Copy,Debug,Eq,PartialEq)]
pub enum Event {
  // `p` is how loud it arrived. `caller` is the monster that called, for a call.
  Heard { cell: Pti, p: i32, caller: Option<usize> },
  Damaged { by: usize, amount: i32, from: Pti },
  GroupLoss { at: Pti, leader: bool },
}

#[derive(Clone,Copy,Debug,Eq,PartialEq)]
pub enum Temper {
  Fierce, Steady, Mild
}

#[derive(Clone,Copy,Debug,Eq,PartialEq)]
pub enum Engage {
  AtOnce,
  WithAllies(u32),
  WhenOpen,
  WhenNear(u32),
  Warn(u32),
  Nearest,
}

#[derive(Clone,Copy,Debug,Eq,PartialEq)]
pub enum Stand {
  Adjacent,
  AtRange,
  Flank,
  EdgeOfSight,
}

#[derive(Clone,Copy,Debug,Eq,PartialEq)]
pub struct Shock {
  shock: i32,
  turns: u32,
}

#[derive(Clone,Copy,Debug,Eq,PartialEq)]
pub enum Breaks {
  Never,
  ByNerve{base:i32,breaks:i32,rallies:i32},
}

#[derive(Clone,Copy,Debug,Eq,PartialEq)]
pub struct Profile {
  engage: Engage,
  stand: Stand,
  breaks: Breaks,
}

pub struct Mind {
  //
  faction: FactionId,
  profile: Profile,
  temper: Temper,
  vengeance: i32,
  mind: u32,
  contact_memory: usize,
  standing_goal: Goal,
  rage_bonus: i32,
  is_elite: bool,
  role: Role,
  //
  shocks: Vec<Shock>,
  contacts: Vec<Contact>,
  goal: Goal,
  state: State,
  nerve: i32,
  rage: i32,
  is_enraged: bool,


}





