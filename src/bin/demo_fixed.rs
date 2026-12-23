#![allow(unused)]
#![allow(dead_code)]
#![allow(non_camel_case_types)]

#[path = "../fixed/mod.rs"]
mod fixed;
use crate::fixed::*;


fn main() {
  let fx = |s: &str| s.parse::<fix>().unwrap();
  let a = fix::from_f64(2.0);
  let b = fix::from_f64(3.0);
  let x = a/b;
  let z = x * b;
  let w = (x+x) * b;
  println!("{} {} {} {}", x, x+x, z, w);
  let s = "31.31⅓";
  println!("{} = {} | *3 = {}", s, s.parse::<fix>().unwrap(), s.parse::<fix>().unwrap()*3);
  let s = "31.31:1/3";
  println!("{} = {}", s, s.parse::<fix>().unwrap());

  let x = fix::from(2);
  println!("sqrt({}) = {}", x, x.sqrt());
  println!("erf({}) = {}", x, x.erf());
  println!("erfc({}) = {}", x, x.erfc());
  println!("ln({}) = {}", x, x.ln());
  let x = fix::from(2).recip();
  println!("tanh({}) = {}", x, x.tanh());
  println!("atanh({}) = {}", x, x.atanh());
  println!("inverf({}) = {}", x, x.inverf());
  println!("erf(inverf({})) = {}", x, x.inverf().erf());

  println!("\n== Rounding ==");
  println!("{:>8} {:>6} {:>6} {:>6} {:>6} {:>8}", "x", "trunc", "floor", "ceil", "round", "frac");
  for x in ["2.5", "-2.5", "0.⅔", "-0.⅓"].map(fx) {
    println!("{x:>8} {:>6} {:>6} {:>6} {:>6} {:>8}", x.trunc(), x.floor(), x.ceil(), x.round(), x.frac());
  }
  
  let one = fix::ONE;
  println!("\n== Display: {{}}, {{:#}} (ASCII) and {{:.N}} (rounded decimal) ==");
  println!("{:>16} {:>16} {:>12} {:>16}", "value", "{}", "{:#}", "{:.9}");
  for (name, x) in [
    ("1/2", one / 2), ("1/3", one / 3), ("1/6", one / 6),
    ("1/12", one / 12), ("1/30", one / 30), ("1/60", one / 60),
    ("-7/3", fix::from(-7) / 3), ("1/7 (rounded)", one / 7), ("1/6000000", fix::EPSILON),
    ("1/2000000", fix::EPSILON * 3),
  ] {
    println!("{name:>16} {x:>16} {x:>#12} {x:>16.9}");
  }

  println!("\n== XP(L) = [Xinf * (base / Xinf) ^ (r ^ (L - 2))] ; Xinf = 50,000,000 ; r ≈ 0.944 ==");
  {
    let r = 0.944_f64;
    let xinf = 50_000_000.0_f64;
    for l in 2..=50 {
      let xp  = xinf * (100.0/xinf).powf(r.powi(l-2));
      let xp = fix::from(xp);
      print!("{} {} | ", l, xp);
    }
    println!();
  }
}

