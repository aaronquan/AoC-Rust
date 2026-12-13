use crate::gen::gen;
use std::time;

use std::collections::BinaryHeap;
use std::cmp::Ordering;
use std::cmp::max;
pub fn run(){
  let now = time::Instant::now();
  //p1();
  p2();
  let elapsed_time = now.elapsed();
  println!("Running part took {} milliseconds.", elapsed_time.as_millis());
}

#[derive(Debug)]
struct Position{
  x: i64,
  y: i64,
  z: i64
}
#[derive(Debug, PartialEq, Eq)]
struct Distance{
  i: usize,
  j: usize,
  dist: i64
}

impl Ord for Distance{
  fn cmp(&self, other:&Self) -> Ordering{
    other.dist.cmp(&self.dist)
  }
}
impl PartialOrd for Distance {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

fn dist(p1: &Position, p2: &Position) -> i64{
  let dx = p1.x-p2.x;
  let dy = p1.y-p2.y;
  let dz = p1.z-p2.z;
  return dx*dx + dy*dy + dz*dz;
}

fn p1(){
  let input = gen::read_input(8, 2025).expect("No input file found");
  let mut positions = Vec::new();
  let mut queue = BinaryHeap::new();
  for line in input.lines(){
    let mut sp = line.split(',');
    let x = sp.next().unwrap().parse::<i64>().unwrap();
    let y = sp.next().unwrap().parse::<i64>().unwrap();
    let z = sp.next().unwrap().parse::<i64>().unwrap();
    positions.push(Position{x,  y, z});
  }

  for i in 0..positions.len()-1{
    for j in i+1..positions.len(){
      let d = dist(&positions[i], &positions[j]);
      queue.push(Distance{i, j, dist: d});
    }
  }
  //println!("{:?}", positions);
  let mut pos_groups = vec![-1; positions.len()];
  let mut groups = Vec::new();

  for i in 0..1000{
    let item = &queue.pop().unwrap();
    if pos_groups[item.i] == -1{
      if pos_groups[item.j] == -1{
        pos_groups[item.i] = groups.len() as i32;
        pos_groups[item.j] = groups.len() as i32;
        groups.push(vec![item.i, item.j]);
      }else{
        //add item.i to item.j
        groups[pos_groups[item.j] as usize].push(item.i);
        pos_groups[item.i] = pos_groups[item.j];
      }
    }else if pos_groups[item.j] == -1{
      //add item.j to item.i
      groups[pos_groups[item.i] as usize].push(item.j);
      pos_groups[item.j] = pos_groups[item.i];
    }else{
      if pos_groups[item.i] != pos_groups[item.j]{
        //place item.j group into item.i group
        //println!("{} {}", pos_groups[item.i], pos_groups[item.j]);
        let e_group = pos_groups[item.j] as usize;
        while !groups[e_group].is_empty(){
          let id = groups[e_group].pop().unwrap();
          groups[pos_groups[item.i] as usize].push(id);
          pos_groups[id] = pos_groups[item.i];
        }
      }
    }
    //println!("{:?} {:?} {}", item.i, item.j, item.dist);
  }
  groups.sort_by(|v1, v2| v2.len().cmp(&v1.len()));
  let mut result = groups[0].len()*groups[1].len()*groups[2].len();
  println!("{}", result);
}

fn p2(){
  let input = gen::read_input(8, 2025).expect("No input file found");
  let mut positions = Vec::new();
  let mut queue = BinaryHeap::new();
  for line in input.lines(){
    let mut sp = line.split(',');
    let x = sp.next().unwrap().parse::<i64>().unwrap();
    let y = sp.next().unwrap().parse::<i64>().unwrap();
    let z = sp.next().unwrap().parse::<i64>().unwrap();
    positions.push(Position{x,  y, z});
  }
  for i in 0..positions.len()-1{
    for j in i+1..positions.len(){
      let d = dist(&positions[i], &positions[j]);
      queue.push(Distance{i, j, dist: d});
    }
  }

  let mut pos_groups = vec![-1; positions.len()];
  let mut groups = Vec::new();
  let mut max_group = 0;
  let mut last_multi = 0;
  while max_group != positions.len(){
    let item = &queue.pop().unwrap();
    if pos_groups[item.i] == -1{
      if pos_groups[item.j] == -1{
        pos_groups[item.i] = groups.len() as i32;
        pos_groups[item.j] = groups.len() as i32;
        groups.push(vec![item.i, item.j]);
      }else{
        //add item.i to item.j
        groups[pos_groups[item.j] as usize].push(item.i);
        pos_groups[item.i] = pos_groups[item.j];
      }
    }else if pos_groups[item.j] == -1{
      //add item.j to item.i
      groups[pos_groups[item.i] as usize].push(item.j);
      pos_groups[item.j] = pos_groups[item.i];
    }else{
      if pos_groups[item.i] != pos_groups[item.j]{
        //place item.j group into item.i group
        //println!("{} {}", pos_groups[item.i], pos_groups[item.j]);
        let e_group = pos_groups[item.j] as usize;
        while !groups[e_group].is_empty(){
          let id = groups[e_group].pop().unwrap();
          groups[pos_groups[item.i] as usize].push(id);
          pos_groups[id] = pos_groups[item.i];
        }
      }
    }
    //println!("{:?} {:?} {}", positions[item.i], positions[item.j], item.dist);
    last_multi = positions[item.i].x*positions[item.j].x;
    max_group = max(max_group, groups[pos_groups[item.i] as usize].len());
    max_group = max(max_group, groups[pos_groups[item.j] as usize].len());
  }
  println!("{}", last_multi);
}