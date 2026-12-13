
use std::collections::{HashMap, HashSet};
use regex::Regex;
use crate::gen::gen;

pub fn run(){
  let input = gen::get_from_arg("haunted_wasteland").expect("No input file");
  //part1(&input);
  part2(&input);
}

fn part1(input:&String){
  let mut lines = input.lines();
  let first_line = lines.next().unwrap();
  let mut network = Network::new(first_line);
  lines.next();
  for line in lines{
    //println!("{}", line);
    network.add_node(line);
  }
  println!("{:?}", network);
  println!("{}", network.traverse_steps());
}
fn part2(input: &str){
  let mut lines = input.lines();
  let first_line = lines.next().unwrap();
  let mut network = Network::new(first_line);
  lines.next();
  for line in lines{
    //println!("{}", line);
    network.add_node(line);
  }
  println!("{:?}", network.instruction_set);
  println!("{}", network.simula_steps());
}

#[derive(Debug)]
enum Instruction{
  Left, Right
}

#[derive(Debug)]
struct Node{
  left: String,
  right: String
}
impl Node{
  fn new(left:String, right:String) -> Self{
    Self { left, right }
  }
}
#[derive(Debug)]
struct Network{
  instruction_set: Vec<Instruction>,
  nodes: HashMap<String, Node>,
  //seen: HashSet<String>
}
impl Network{
  fn new(instructions:&str) -> Self{
    let mut instruction_set = Vec::new();
    for c in instructions.chars(){
      match c{
        'L' => instruction_set.push(Instruction::Left), 
        'R' => instruction_set.push(Instruction::Right),
        _ => ()
      }
    }
    Self { instruction_set, nodes: HashMap::new(), 
      //seen: HashSet::new() 
    }
  }
  fn add_node(&mut self, line:&str){
    let reg = Regex::new("^([0-9A-Z]+) = \\(([0-9A-Z]+), ([0-9A-Z]+)\\)").unwrap();
    let caps = reg.captures(line).unwrap();
    let key = caps.get(1).unwrap().as_str().to_owned();
    let left = caps.get(2).unwrap().as_str();
    let right = caps.get(3).unwrap().as_str();
    self.nodes.entry(key).or_insert(Node::new(left.to_owned(), right.to_owned()));
  }
  fn traverse_steps(&self) -> u32 {
    let mut steps = 0;
    let mut current = "AAA";
    let mut index = 0;
    let mut next_instruction = &self.instruction_set[0];
    while current != "ZZZ"{
      /*let node = self.nodes.get(current).unwrap();
      match next_instruction{
        Instruction::Left => current = &node.left,
        Instruction::Right => current = &node.right
      }*/
      current = self.next_step(current, next_instruction);
      index += 1;
      if index >= self.instruction_set.len(){
        index = 0;
      }
      next_instruction = &self.instruction_set[index];
      steps += 1;
    }
    steps
  }
  fn next_step(&self, current: &str, next_instruction:&Instruction) -> &str{
    let node = self.nodes.get(current).unwrap();
    match next_instruction{
      Instruction::Left => &node.left,
      Instruction::Right => &node.right
    }
  }
  fn simula_traverse(&self, start:&str) -> u64{
    let mut steps = 0;
    let mut current = start;
    let mut index = 0;
    let mut next_instruction = &self.instruction_set[0];
    while !current.ends_with("Z"){
      current = self.next_step(current, next_instruction);
      index += 1;
      if index >= self.instruction_set.len(){
        index = 0;
      }
      next_instruction = &self.instruction_set[index];
      steps += 1;
    }
    steps
  }
  fn simula_steps(&self) -> u64{
    let mut steps = 0;
    let mut current: Vec<&str> = Vec::new();
    let mut index = 0;
    let mut next_instruction = &self.instruction_set[0];
    let mut loops: Vec<Vec<HashSet<&str>>> = Vec::new();
    let mut loop_sizes:Vec<Option<usize>> = Vec::new();
    let mut sizes = Vec::new();
    let mut n_finished = 0;
    for key in self.nodes.keys(){
      if key.ends_with("A"){
        current.push(key);
        let mut l_set = Vec::new();
        for _i in 0..self.instruction_set.len(){
          l_set.push(HashSet::new());
        }
        loops.push(l_set);
        loop_sizes.push(None);
      }
    }
    for i in 0..current.len(){
      sizes.push(self.simula_traverse(current[i]));
    }
    //this old loop was off by 1
    while !Network::check_last_z(&current){
      let mut next = Vec::new();
      for i in 0..current.len(){
        let curr = current[i];
        let ns = self.next_step(curr, next_instruction);
        next.push(ns);
        if loop_sizes[i].is_none(){
          if loops[i][index].contains(ns){
            n_finished+=1;
            loop_sizes[i] = Some(steps);
          }else{
            loops[i][index].insert(ns);
          }
        }
      }

      index += 1;
      if index >= self.instruction_set.len(){
        index = 0;
      }
      next_instruction = &self.instruction_set[index];
      current = next;
      //println!("{:?}", &n_finished);
      if n_finished == current.len(){
        break;
      }
      steps += 1;
    }
    println!("{:?}", &loops);
    println!("{:?}", &loop_sizes);
    println!("{:?}", &sizes);
    let mut sum: u128 = 1;
    let mut factors = HashSet::<u64>::new();

    let mut lcm = sizes.pop().unwrap() as u64;
    for n in sizes{
      lcm = lcm * (n / gcd(lcm as u64, n as u64));
    }
    for v in loop_sizes{
      if let Some(n) = v{
        //println!("{}", n);
        for f in prime_factors(n as u64){
          factors.insert(f);
        }
        //println!("{}", lcm);
        //println!("{}", n);
        //println!("{}", gcd(lcm as u64, n as u64) as u128);
        //println!("{}", lcm * n as u128 / gcd(lcm as u64, n as u64) as u128);
        //lcm = lcm * (n as u128 / gcd(lcm as u64, n as u64) as u128);
      }
    }
    //println!("{:?}", factors);
    //for n in factors{
      //sum *= n as u128;
    //}

    lcm
  }
  fn check_last_z(arr:&Vec<&str>) -> bool{
    //let has_last_z = true;
    for s in arr{
      if !s.ends_with('Z'){
        return false;
      }
    }
    true
  } 
}
 fn prime_factors(v:u64) -> Vec<u64>{
  let mut n = v;
  let mut i = 2;
  let mut factors = Vec::new();
  while n > 1{
    if n % i == 0{
      n /= i;
      factors.push(i);
      i -= 1;
    }
    i += 1;
  }
  //if n > 1{
  //  factors.push(i);
  //}
  factors
 }
 fn gcd(x:u64, y:u64) -> u64{
  let mut a = x;
  let mut b = y;
  let mut t = b;
  while b != 0{
    t = b;
    b = a % b;
    a = t;
  }
  a
 }