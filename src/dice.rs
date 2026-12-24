
use crate::rng;

pub const CHAIN_UP: [u32; 12] = [2, 3, 4, 6, 8, 10, 12, 16, 20, 24, 30, 36,];
pub const CHAIN_DN: [u32; 12] = [36, 30, 24, 20, 16, 12, 10, 8, 6, 4, 3, 2,];

pub fn rung_below(s: u32) -> Option<u32> { CHAIN_UP.iter().rev().copied().find(|&c| c < s) }
pub fn rung_above(s: u32) -> Option<u32> { CHAIN_DN.iter().rev().copied().find(|&c| c > s) }

#[derive(Clone,Copy,PartialEq,Eq,Hash,Debug)]
pub enum DieKind {
  D, // 'd' 1..S
  Z, // 'z' 0..S
  X, // 'x' 1..S, explode up
  Q, // 'q' 1..S, explode up & down
}
impl DieKind {
  pub fn letter(self) -> char {
    match self { DieKind::D => 'd', DieKind::Z => 'z', DieKind::X => 'x', DieKind::Q => 'q', }
  }
}

#[derive(Clone,Copy,PartialEq,Eq,Hash,Debug)]
pub enum Amount {
  Flat(u32), Dice {n:u32,kind:DieKind,s:u32}, M(u32),
}
#[derive(Clone,Copy,PartialEq,Eq,Hash,Debug)]
pub struct Term {
  pub neg: bool,
  pub amt: Amount,
}

#[derive(Clone, PartialEq, Eq, Hash, Debug)]
pub struct Dice(Vec<Term>);

impl Dice {
  pub fn new(n:u32, kind:DieKind, s:u32) -> Self {
    Dice(vec![Term{neg:false,amt:Amount::Dice{n,kind,s}}])
  }
  // is it level-dependent?
  pub fn has_m(&self) -> bool { self.0.iter().any(|t|matches!(t.amt,Amount::M(_))) }
}

impl std::fmt::Display for Dice {
  fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
    if self.0.is_empty() { return f.write_str("0"); }
    for (i, term) in self.0.iter().enumerate() {
      f.write_str(if term.neg {"-"} else if i > 0 {"+"} else {""})?;
      match term.amt {
        Amount::Flat(v) => write!(f, "{v}")?,
        Amount::Dice {n,kind,s} => write!(f, "{n}{}{s}", kind.letter())?,
        Amount::M(max) => write!(f, "M{max}")?,
      }
    }
    Ok(())
  }
}

////////////////////////////////////////////////////////////////////////////////

impl rng::Rng {
  // Rolls `dice` at level 0. The level only matters to `M` terms ([`Dice::has_m`]).
  pub fn roll(&mut self, dice: &Dice) -> i32 {
    self.roll_at(dice, 0)
  }
  // Rolls `dice`, with `level` for their `M` terms ([`m`](Rng::m)): each term in turn, added to the total or subtracted from it.
  pub fn roll_at(&mut self, dice: &Dice, level: u32) -> i32 {
    dice.0.iter().fold(0i32, |total, term| {
      let val = match term.amt {
        Amount::Flat(v) => v.min(i32::MAX as u32) as i32,
        Amount::Dice { n, kind, s } => self.group(n, kind, s),
        Amount::M(max) => self.angband_m(max, level),
      };
      if term.neg { total.saturating_sub(val) } else { total.saturating_add(val) }
    })
  }

  // `NdS`: the sum of `n` rolls of 1..S.
  pub fn d(&mut self, n: u32, s: u32) -> i32 {
    self.group(n, DieKind::D, s)
  }
  // `NzS`: the sum of `n` rolls of 0..S.
  pub fn z(&mut self, n: u32, s: u32) -> i32 {
    self.group(n, DieKind::Z, s)
  }
  // `NxS`: the sum of `n` exploding rolls of 1..S.
  pub fn x(&mut self, n: u32, s: u32) -> i32 {
    self.group(n, DieKind::X, s)
  }
  // `NqS`: the sum of `n` double-sided exploding rolls of 1..S.
  pub fn q(&mut self, n: u32, s: u32) -> i32 {
    self.group(n, DieKind::Q, s)
  }
  // `n` dice of size `s`, summed with saturation. A die of size 0 rolls 0 and draws nothing.
  fn group(&mut self, n: u32, kind: DieKind, s: u32) -> i32 {
    if s == 0 { return 0; }
    (0..n).fold(0i32, |sum, _| sum.saturating_add(self.die(kind, s)))
  }
  // One die of size `s >= 1`.
  fn die(&mut self, kind: DieKind, s: u32) -> i32 {
    match kind {
      DieKind::Z => self.below_u32(s + 1) as i32,
      DieKind::D => 1 + self.below_u32(s) as i32,
      DieKind::X => {
        let r = 1 + self.below_u32(s) as i32;
        if r == s as i32 { r.saturating_add(self.explosion(s)) } else { r }
      }
      DieKind::Q => {
        let r = 1 + self.below_u32(s) as i32;
        if r == s as i32 { r.saturating_add(self.explosion(s)) } else if r == 1 { 1 - self.explosion(s) } else { r }
      }
    }
  }
  // The extra amount from an explosion of a die of size `s`: a roll of `0..=S'` with
  // `S' = rung_below(s)`, which explodes again on `S'`; nothing when there is no rung below.
  fn explosion(&mut self, s: u32) -> i32 {
    let mut total = 0i32;
    let mut size = s;
    while let Some(next) = rung_below(size) {
      let r = self.below_u32(next + 1);
      total += r as i32;
      if r != next { break; }
      size = next;
    }
    total
  }
}

////////////////////////////////////////////////////////////////////////////////


#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct ParseDiceError;
impl std::fmt::Display for ParseDiceError {
  fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
    f.write_str("bad dice string")
  }
}
impl std::error::Error for ParseDiceError {}

// A sum of terms joined by `+` and `-`; see [`Dice`].
impl std::str::FromStr for Dice {
  type Err = ParseDiceError;

  fn from_str(s: &str) -> Result<Self, Self::Err> {
    let mut terms = Vec::new();
    let mut rest = s.trim_matches(' ');
    loop {
      // A sign, which only the first term may do without.
      let neg = rest.starts_with('-');
      if neg || rest.starts_with('+') {
        rest = &rest[1..];
      } else if !terms.is_empty() {
        return Err(ParseDiceError);
      }
      let end = rest.find(['+', '-']).unwrap_or(rest.len());
      terms.push(Term { neg, amt: parse_amount(rest[..end].trim_matches(' '))? });
      rest = &rest[end..];
      if rest.is_empty() {
        return Ok(Dice(terms));
      }
    }
  }
}

// One amount: `M<max>`, `NkS` or `kS`, or a number. Numbers are decimal digits only and must fit in a `u32`.
fn parse_amount(t: &str) -> Result<Amount, ParseDiceError> {
  let number = |t: &str| {
    if t.is_empty() || !t.bytes().all(|b| b.is_ascii_digit()) {
      return Err(ParseDiceError);
    }
    t.parse::<u32>().map_err(|_| ParseDiceError)
  };
  if let Some(max) = t.strip_prefix('M') {
    return Ok(Amount::M(number(max)?));
  }
  let Some(at) = t.find(['d', 'z', 'x', 'q']) else {
    return Ok(Amount::Flat(number(t)?));
  };
  let kind = match &t[at..at + 1] {
    "d" => DieKind::D,
    "z" => DieKind::Z,
    "x" => DieKind::X,
    _ => DieKind::Q,
  };
  let n = if at == 0 { 1 } else { number(&t[..at])? };
  Ok(Amount::Dice { n, kind, s: number(&t[at + 1..])? })
}



