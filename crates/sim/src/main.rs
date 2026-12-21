
use ::num::*;

fn main() {
  let a = num::from_f64(2.0);
  let b = num::from_f64(3.0);
  let x = a/b;
  let z = x * b;
  let w = (x+x) * b;
  println!("{} {:?}", x, x);
  println!("{} {:?}", x+x, x+x);
  println!("{} {:?}", z, z);
  println!("{} {:?}", w, w);
}
