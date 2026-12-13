use std::println;
use std::collections::HashMap;

use crate::gen::gen;

pub fn run(){
  p1();
  //p2();
}

fn p1(){
  let input = gen::read_input(1, 2026).expect("No input file found");
  println!("{}", &input);

  let mut counts: HashMap<i32, i32> = HashMap::new();
  for i in input.lines(){
    let p = i.parse::<i32>().unwrap();
    *counts.entry(p).or_insert(0) += 1;
  }

  let mut entries: Vec<(&i32, &i32)> = counts.iter().collect();
  entries.sort_by(|a, b| b.1.cmp(a.1));

  let top_3 = &entries[..3];

  let mut multi = 1;
  for (k, amount) in top_3{
    multi *= *k;
  }
  println!("{}", multi);

}

fn p2(){
  let input = gen::read_input(1, 2026).expect("No input file found");
  println!("{}", &input);

  let mut counts: HashMap<i32, i32> = HashMap::new();
  for i in input.lines(){
    let p = i.parse::<i32>().unwrap();
    *counts.entry(p).or_insert(0) += 1;
  }

  let mut entries: Vec<(&i32, &i32)> = counts.iter().collect();
  entries.sort_by(|a, b| a.1.cmp(b.1));

  let top_3 = &entries[..3];

  let mut multi = 1;
  for (k, amount) in top_3{
    multi *= *k;
  }
  println!("{}", multi);
}