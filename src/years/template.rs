use crate::gen::gen;
use std::time;
pub fn run(){
  let now = time::Instant::now();
  p1();
  //p2();
  let elapsed_time = now.elapsed();
  println!("Running part took {} milliseconds.", elapsed_time.as_millis());
}

fn p1(){
  let input = gen::read_input(1, 2025).expect("No input file found");
}

fn p2(){
  let input = gen::read_input(1, 2025).expect("No input file found");
}