
use crate::num;
use core::fmt::{self,Write};
use core::str::FromStr;

const SCALE: u64 = num::SCALE as u64;
const UNI: [char; 6] = ['0', '⅙', '⅓', '½', '⅔', '⅚'];
const ASC: [&str; 6] = ["0", "1/6", "1/3", "1/2", "2/3", "5/6"];

////////////////////////////////////////
// output

impl fmt::Debug for num {
  fn fmt(&self, f:&mut fmt::Formatter) -> fmt::Result {
    //write!(f, "num({:016X})", self.0)
    fmt::Display::fmt(self, f)
  }
}

/// `{}` is exact; up to 6 decimals, then `⅙ ⅓ ½ ⅔ ⅚` for remaining sixth-part of decimal last place
/// `{:#}` is the same, but using ASCII with sixths written as `:1/6 :1/3 :1/2 :2/3 :5/6`
/// `{:.N}` is plain decimal rounded to N places
impl fmt::Display for num {
  fn fmt(&self, f:&mut fmt::Formatter) -> fmt::Result {
    let m = self.0.unsigned_abs();
    let (int,mut rem) = (m/SCALE, m%SCALE);
    let mut s = String::with_capacity(32);
    write!(s, "{int}")?;
    if let Some(places) = f.precision() {
      s.extend((0..places).map(|_|decimal(&mut rem)));
      if 2*rem >= SCALE { s = increment(s); }
      if places > 0 { s.insert(s.len()-places, '.'); }
    } else if rem!=0 {
      s.push('.');
      let mut places = 0;
      while rem % (SCALE/6)!=0 {
        s.push(decimal(&mut rem));
        places += 1;
      }
      match ((rem/(SCALE/6)) as usize, f.alternate()) {
        (0,_) => {}
        (3,_) if places<6 => s.push('5'),
        (k,false) => s.push(UNI[k]),
        (k,true ) => s.extend([":",ASC[k]]),
      }
    }
    pad(f, self.0<0, &s)
  }
}

fn decimal(rem: &mut u64) -> char {
  *rem *= 10;
  let digit = (b'0' + (*rem/SCALE) as u8) as char;
  *rem %= SCALE;
  digit
}

fn increment(s:String) -> String {
  let mut digits = s.into_bytes();
  let mut i = digits.len();
  loop {
    if i==0 { digits.insert(0, b'1'); break; }
    i -= 1;
    if digits[i]==b'9' { digits[i] = b'0'; }
    else { digits[i]+=1; break; }
  }
  String::from_utf8(digits).expect("ASCII digits")
}

fn pad(f:&mut fmt::Formatter<'_>, neg:bool, number:&str) -> fmt::Result {
  let sign = if neg {"-"} else if f.sign_plus() {"+"} else {""};
  let padding = f.width().unwrap_or(0).saturating_sub(sign.len() + number.chars().count());
  let (left,zeros,right) = match f.align() {
    _ if f.sign_aware_zero_pad() => (0,padding,0),
    Some(fmt::Alignment::Left) => (0, 0, padding),
    Some(fmt::Alignment::Center) => (padding/2, 0, padding-padding/2),
    _ => (padding, 0, 0),
  };
  let fill = f.fill();
  (0..left).try_for_each(|_|f.write_char(fill))?;
  f.write_str(sign)?;
  (0..zeros).try_for_each(|_|f.write_char('0'))?;
  f.write_str(number)?;
  (0..right).try_for_each(|_|f.write_char(fill))
}

////////////////////////////////////////
// parsing

fn digits(s:&str) -> Option<u128> {
  s.bytes().try_fold(0u128, |n,b|b.is_ascii_digit().then(||n.saturating_mul(10).saturating_add((b-b'0') as u128)))
}

fn split_sixths(frac: &str) -> Option<(&str, u128)> {
  if let Some((digits, sixths)) = frac.split_once(':') {
    let (k, d) = sixths.split_once('/').unwrap_or((sixths, "6"));
    if k.is_empty() || d.is_empty() { return None; }
    let ret = match (self::digits(k)?, self::digits(d)?) {
        (k, d @ (1 | 2 | 3 | 6)) if k < d => Some((digits, k * 6 / d)),
        _ => None,
      };
    return ret;
  }
  for (k, glyph) in UNI.into_iter().enumerate().skip(1) {
    if let Some(digits) = frac.strip_suffix(glyph) {
      return Some((digits, k as u128));
    }
  }
  Some((frac, 0))
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct ParseNumError;
impl std::error::Error for ParseNumError {}
impl fmt::Display for ParseNumError {
  fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
    f.write_str("invalid fixed-point number")
  }
}

/// Parses `[+-]digits[.digits[sixths]]`
///   where `sixths` is one of
///     `⅙ ⅓ ½ ⅔ ⅚`,
///     `:k/d` with `d` in 1, 2, 3, 6 (such as `:1/3`),
///     or `:k` for `:k/6`.
/// Everything [`Display`](fmt::Display) writes is read back exactly;
/// decimals beyond the resolution are rounded to nearest and values out of range saturate.
impl FromStr for num {
  type Err = ParseNumError;

  fn from_str(s: &str) -> Result<Self, Self::Err> {
    let (neg, s) = match s.strip_prefix('-') {
      Some(rest) => (true, rest),
      None => (false, s.strip_prefix('+').unwrap_or(s)),
    };
    let (int, frac) = s.split_once('.').unwrap_or((s, ""));
    let (frac, sixths) = split_sixths(frac).ok_or(ParseNumError)?;
    if int.is_empty() { return Err(ParseNumError); }
    let int = digits(int).ok_or(ParseNumError)?;
    digits(frac).ok_or(ParseNumError)?;
    // decimals beyond the 24th are far below the resolution.
    let places = frac.len().min(24);
    let frac = digits(&frac[..places]).ok_or(ParseNumError)?;
    // fraction is (6 * frac + sixths) / (6 * 10^places); round it to raw units.
    let pow = 10u128.pow(places as u32);
    let raw = ((6 * frac + sixths) * 1_000_000 + pow / 2) / pow;
    Ok(num::from_sign_mag(neg, int.saturating_mul(SCALE as u128).saturating_add(raw)))
  }
}




