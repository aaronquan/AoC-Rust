use crate::gen::gen;
use std::cmp::min;
use std::{str::Chars, time};
use std::collections::{HashMap, VecDeque};
pub fn run(){
  let now = time::Instant::now();
  //p1();
  p2();
  let elapsed_time = now.elapsed();
  println!("Running part took {} milliseconds.", elapsed_time.as_millis());
}

fn check_lights_off(v: &Vec<bool>) -> bool{
  for l in v{
    if *l{
      return false;
    }
  }
  true
}

fn apply_presses(v: &mut Vec<bool>, presses: &Vec<usize>){
  for i in presses{
    v[*i] = !v[*i];
  }
}

fn is_all_even(v: &Vec<usize>) -> bool{
  for l in v{
    if *l % 2 != 0{
      return false;
    }
  }
  true
}

#[derive(Debug)]
struct Machine{
  lights: Vec<bool>,
  buttons: Vec<Vec<usize>>,
  joltage: Vec<usize>
}


struct LightState{
  lights: Vec<bool>,
  last_button: usize
}

#[derive(Clone, Debug)]
struct Combination{
  joltage: Vec<usize>,
  n_buttons: usize
}

fn generate_combinations(i: usize, buttons: &Vec<Vec<usize>>, curr: &mut Combination, combs: &mut Vec<Combination>){
  if i == buttons.len(){
    if curr.n_buttons > 0{
      combs.push(curr.clone());
    }
    return;
  }
  generate_combinations(i+1, buttons, curr, combs);
  for u in &buttons[i]{
    curr.joltage[*u]+=1;
  }
  curr.n_buttons+=1;
  generate_combinations(i+1, buttons, curr, combs);
  for u in &buttons[i]{
    curr.joltage[*u]-=1;
  }
  curr.n_buttons-=1;
}
fn get_key(v: &Vec<usize>) -> usize{
  let mut val = 0;
  let mut c = 1;
  for b in v{
    if *b % 2 == 1{
      val+=c;
    }
    c <<= 1;
  }
  val
}

fn half_joltage(jolts: &Vec<usize>) -> Vec<usize>{
  let mut new_jolts = Vec::new();
  for i in 0..jolts.len(){
    new_jolts.push(jolts[i]/2);
  }
  new_jolts
}

fn new_joltage(jolts: &Vec<usize>, sub: &Vec<usize>) -> Option<Vec<usize>>{
  let mut new_jolts = Vec::new();
  for i in 0..jolts.len(){
    if sub[i] > jolts[i]{
      return None;
    }
    new_jolts.push(jolts[i]-sub[i]);
  }
  Some(new_jolts)
}

fn odd_joltage(jolts: &Vec<usize>) -> bool{
  let mut sum = 0;
  for i in 0..jolts.len(){
    if jolts[i] % 2 == 1{
      return true;
    }
    sum+=jolts[i];
  }

  sum == 0
}

fn zeroised(jolts: &Vec<usize>) -> bool{
  for i in jolts{
    if *i != 0{
      return false;
    }
  }
  true
}

impl Machine{
  fn from_line(line: &str) -> Self{
    let mut lights = Vec::new();
    let mut buttons = Vec::new();
    let mut joltage = Vec::new();
    //let mut machine = Machine{lights: Vec::new(), buttons: Vec::new(), joltage};
    let mut sp = line.split(" ");
    for pt in sp{
      let mut chars = pt.chars();
      let first = chars.next().unwrap();
      if first == '['{
        lights = get_lights(&mut chars);
        //lights.push(v);
      }else if first == '('{
        let v = get_usize(&mut chars);
        buttons.push(v);
      }else if first == '{'{
        joltage = get_usize(&mut chars);
      }
    }
    Machine{lights, buttons, joltage}
  }
  fn min_off_presses(&self) -> usize{
    if check_lights_off(&self.lights){
      return 0;
    }
    let mut presses = 0;
    let mut q = VecDeque::new();
    for i in 0..self.buttons.len(){
      q.push_back(LightState{lights: self.lights.clone(), last_button: i});
    }
    while !q.is_empty(){
      presses+=1;
      let n = q.len();
      for _ in 0..n{
        let mut curr = q.pop_front().unwrap();
        apply_presses(&mut curr.lights, &self.buttons[curr.last_button]);
        //println!("{:?}", &curr.lights);
        if check_lights_off(&curr.lights){
          return presses;
        }
        for i in curr.last_button+1..self.buttons.len(){
          q.push_back(LightState{lights: curr.lights.clone(), last_button: i});
        }
      }
    }
    presses
  }

  fn min_joltage_presses(&self) -> usize{
    let mut curr = Combination { joltage: vec![0; self.lights.len()], n_buttons: 0};
    let mut combs = Vec::new();
    generate_combinations(0, &self.buttons, &mut curr, &mut combs);
    //println!("{:?} {}", combs, combs.len());

    let mut combination_map: HashMap<usize, Vec<Combination>> = HashMap::new();
    for comb in &combs{
      let key = get_key(&comb.joltage);
      if let Some(v) = combination_map.get_mut(&key){
        v.push(comb.clone());
      }else{
        combination_map.insert(key, vec![comb.clone()]);
      }
      //println!("{} {:?}", key, comb);
    }

    //println!("{:?}", &combination_map);
    let mut multi = 1;
    let mut joltage = self.joltage.clone();
    if !odd_joltage(&joltage){
      joltage = half_joltage(&joltage);
      multi *= 2;
    }
    multi*Machine::recurse_joltage_presses(&combination_map, &joltage)
  }

  fn recurse_joltage_presses(combination_map: &HashMap<usize, Vec<Combination>>, joltage: &Vec<usize>) -> usize{
    if zeroised(joltage){
      return 0;
    }
    let j_key = get_key(joltage);
    if !combination_map.contains_key(&j_key){
      return usize::MAX;
    }
    let mut min_presses = usize::MAX;
    for comb in &combination_map[&j_key]{
      let new_jolts = new_joltage(joltage, &comb.joltage);
      if let Some(new_js) = new_jolts{
        let mut half_jolts = half_joltage(&new_js);
        let mut multi = 2;
        while !odd_joltage(&half_jolts){
          half_jolts = half_joltage(&half_jolts);
          multi *= 2;
        }
        //println!("{:?}", half_jolts);
        let min_recurse = Machine::recurse_joltage_presses(combination_map, &half_jolts);
        if(min_recurse < usize::MAX){
          min_presses = min(min_presses, min_recurse*multi+comb.n_buttons);
        }
      }
    }
    min_presses
  }
}

fn get_lights(chars: &mut Chars<'_>) -> Vec<bool>{
  let mut v = Vec::new();
  while let Some(c) = chars.next(){
    match c{
      '.' => v.push(false),
      '#' => v.push(true),
      _ => ()
    }
  }
  v
}

fn get_usize(chars: &mut Chars<'_>) -> Vec<usize>{
  let mut v = Vec::new();
  let mut u = 0;
  while let Some(c) = chars.next(){
    if c.is_numeric(){
      u = u*10 + c.to_digit(10).unwrap() as usize;
    }else{
      v.push(u);
      u = 0;
    }
  }
  v
}


fn p1(){
  let input = gen::read_input(10, 2025).expect("No input file found");

  let mut min_presses = 0;
  for line in input.lines(){
    let mut machine = Machine::from_line(line);
    println!("{:?}", &machine);
    let presses = machine.min_off_presses();
    println!("{}", presses);
    min_presses += presses;

  }
  println!("{}", min_presses);
}

fn p2(){
  let input = gen::read_input(10, 2025).expect("No input file found");
  let mut total_min = 0;
  for line in input.lines(){
    let mut machine = Machine::from_line(line);
    //println!("{:?}", &machine);
    let min_presses = machine.min_joltage_presses();
    //println!("{}", min_presses);
    if min_presses != usize::MAX{
      total_min += min_presses;
    }else{
      println!("{}", "Max error");
    }
  }

  println!("{}", total_min);
}