
use ::num::*;

fn main() {
  let a = num::from_f64(2.0);
  let b = num::from_f64(3.0);
  let x = a/b;
  let z = x * b;
  let w = (x+x) * b;
  println!("{} {} {} {}", x, x+x, z, w);
  let s = "31.31⅓";
  println!("{} = {} | *3 = {}", s, s.parse::<num>().unwrap(), s.parse::<num>().unwrap()*3);
  let s = "31.31:1/3";
  println!("{} = {}", s, s.parse::<num>().unwrap());

  let x = num::from(2);
  println!("sqrt({}) = {}", x, x.sqrt());
  println!("erf({}) = {}", x, x.erf());
  println!("erfc({}) = {}", x, x.erfc());
  println!("ln({}) = {}", x, x.ln());
  let x = num::from(2).recip();
  println!("tanh({}) = {}", x, x.tanh());
  println!("atanh({}) = {}", x, x.atanh());
  println!("inverf({}) = {}", x, x.inverf());
  println!("erf(inverf({})) = {}", x, x.inverf().erf());
}
