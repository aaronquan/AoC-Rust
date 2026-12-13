
use regex::{Captures, Regex};

use crate::gen::gen;

pub fn run(){
  let input = gen::get_from_arg("wait_for_it").unwrap();
  //part1(&input);
  part2(&input);
}

pub fn part1(input:&str){
  let mut races = Races::new(input);
  println!("{:?}", races);
  println!("{}", races.result());
}

pub fn part2(input:&str){
  let mut races = Races::single(input);
  println!("{:?}", races);
  println!("{}", races.result());
}
#[derive(Debug)]
struct Race{
  time: u64,
  distance: u64
}
impl Race{
  fn n_ways(&self) -> u64{
    let mut ways = 0;
    for n in 0..self.time{
      if self.can_win(n){
        ways += 1;
      }
    }
    ways
  }
  fn can_win(&self, hold:u64) -> bool{
    let dist = (self.time-hold)*hold;
    dist > self.distance
  }
}

#[derive(Debug)]
struct Races{
  races: Vec<Race>
}

impl Races{
  fn new(s:&str) -> Self{
    let reg = Regex::new(" ([0-9]+)").unwrap();
    let mut lines = s.lines();
    let l1 = lines.next().unwrap();
    let caps1: Vec<Captures<'_>> = reg.captures_iter(l1).collect();
    let l2 = lines.next().unwrap();
    let caps2: Vec<Captures<'_>> = reg.captures_iter(l2).collect();
    let mut races = Vec::new();
    println!("{}", caps1.len());
    for i in 0..caps1.len(){
      let time =  caps1[i].get(1).unwrap().as_str().parse::<u64>().unwrap();
      let distance = caps2[i].get(1).unwrap().as_str().parse::<u64>().unwrap();
      races.push(Race{time, distance});
    }
    Self{races}
  }
  fn single(s:&str) -> Self{
    let mut lines = s.lines();
    let time_str: String = lines.next().unwrap().chars().filter(|c| c.is_digit(10)).collect();
    let distance_str: String = lines.next().unwrap().chars().filter(|c| c.is_digit(10)).collect();
    let time = time_str.parse::<u64>().unwrap();
    let distance = distance_str.parse::<u64>().unwrap();
    Self {races: vec![Race{time, distance}]}
  }
  fn result(&self) -> u64{
    let mut val = 1;
    for race in &self.races{
      val *= race.n_ways();
    }
    val
  }
}