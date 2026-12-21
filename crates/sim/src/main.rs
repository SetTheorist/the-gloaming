
use ::num::*;

fn main() {
  let x = num::from_f64(2.3);
  println!("{} {:?}", x, x);
  println!("{} {:?}", x+x, x+x);
}
