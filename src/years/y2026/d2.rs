use std::println;
use std::collections::HashMap;

use crate::gen::gen;

pub fn run(){
  //p1();
  p2();
}


fn next_in(curr: char, next: char) -> i32{
  println!("c: {}" , &curr);
  let s = "roygbvroygbv";
  let mut seq = s.chars();
  let mut cs = seq.next();
  while let Some(c) = cs{
    if c == curr{
      break;
    }
    cs = seq.next();
  }
  if cs.is_none(){
    seq = s.chars();
    cs = seq.next();
  }

  let mut n = 0;
  while seq.next().unwrap() != next{
    n += 1;
    if seq.next().is_none(){
      seq = s.chars();
    }
  }

  return n;
}

fn p1(){
  let input = gen::read_input(2, 2026).expect("No input file found");
  let mp = HashMap::from([('r', 0), ('o', 1), ('y', 2), ('g', 3), ('b', 4), ('v', 5)]);
  let dists: Vec<Vec<i32>> = vec![
    vec![6, 1, 2, 3, 4, 5], 
    vec![5, 6, 1, 2, 3, 4], 
    vec![4, 5, 6, 1, 2, 3], 
    vec![3, 4, 5, 6, 1, 2],
    vec![2, 3, 4, 5, 6, 1],
    vec![1, 2, 3, 4, 5, 6]
  ];
  let mut chars: Vec<char> = input.chars().collect();

  let mut total = dists[mp[&'r']][mp[&chars[0]]];
  
  for i in 0..input.len()-1{
    //let a = next_in(chars[i], chars[i+1]);
    let a = mp[&chars[i]];
    let b = mp[&chars[i+1]];
    println!("{} to {} is {}", chars[i], chars[i+1], dists[a][b]);

    total += dists[a][b];
  }
  println!("{}", total);
}

fn p2(){
  let input = gen::read_input(2, 2026).expect("No input file found");

  let mp = HashMap::from([('r', 0), ('o', 1), ('y', 2), ('g', 3), ('b', 4), ('v', 5)]);
  let dists: Vec<Vec<i32>> = vec![
    vec![6, 1, 2, 3, 4, 5], 
    vec![5, 6, 1, 2, 3, 4], 
    vec![4, 5, 6, 1, 2, 3], 
    vec![3, 4, 5, 6, 1, 2],
    vec![2, 3, 4, 5, 6, 1],
    vec![1, 2, 3, 4, 5, 6]
  ];

  let order: Vec<char> = "rvbgyo".chars().collect();
  let order_map = HashMap::from([('r', 0), ('v', 1), ('b', 2), ('g', 3), ('y', 4), ('o', 5)]);

  let mut counts: Vec<i32> = vec![0, 0, 0, 0, 0, 0];

  for c in input.chars(){
    counts[order_map[&c]]+=1;
  }

  let mut new_order = Vec::new();
  for i in 0..counts.len(){
    for j in 0..counts[i]{
      new_order.push(order[i]);
    }
  }

  println!("{:?}", &new_order);

  let mut total = dists[mp[&'r']][mp[&new_order[0]]];

  for i in 0..input.len()-1{
    //let a = next_in(chars[i], chars[i+1]);
    let a = mp[&new_order[i]];
    let b = mp[&new_order[i+1]];
    println!("{} to {} is {}", new_order[i], new_order[i+1], dists[a][b]);

    total += dists[a][b];
  }

  println!("{}", total);

}