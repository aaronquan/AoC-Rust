use std::collections::{HashMap, VecDeque};

use regex::Regex;

use crate::gen::gen;

pub fn run(){
  let input = gen::get_from_arg("pulse_propagation").expect("No Input");
  //part1(&input);
  part2(&input);
}

fn part1(input:&str){
  let mut machine = Machine::new(input);

  println!("{:?}", &machine);
  let mut low_count = 0;
  let mut high_count = 0;
  for i in 0..1000{
    let counts = machine.push_button();
    low_count += counts.0;
    high_count += counts.1;
  }
  println!("{} {}", low_count, high_count);
  println!("{}", low_count*high_count);
}

fn part2(input:&str){
  let mut machine = Machine::new(input);
  let mut counts = (0, 0);
  let mut presses = 0;
  let rx_inputs = machine.find_inputs("rx");
  let inps = machine.find_inputs(rx_inputs[0]);
  println!("{:?}", rx_inputs);
  println!("{:?}", inps);
  //machine.get_loops();
  let loops: Vec<u64> = vec![3761, 3821, 3889, 3943];
  println!("{}", lcm(&loops));
  /* 
  let test = "bd";
  //let test = "cs";
  let mut test_loop = Vec::new();
  //println!("{:?}", machine.find_inputs(rx_inputs[0]));

  let test_inps = machine.find_inputs(test);
  println!("{:?}", test_inps);
  let mut loops = vec![0; 10];
  for i in 0..10000{
    machine.push_button();
    presses += 1;
    
    let states = &machine.modules;
    
    //println!("{:?}", states.get(test).unwrap());
    match states.get(test).unwrap(){
      Module::FlipFlop(f) => {
        if let State::On = f.state{
          test_loop.push(presses);
        }
      },
      Module::Conjuction(c) => {
        if let Pulse::Low = c.send_pulse(){
          test_loop.push(presses);
        }
      }
    }
    
    for i in 0..test_inps.len(){
      match states.get(test_inps[i]).unwrap(){
        Module::FlipFlop(f) => {
          if let State::On = f.state{
            if loops[i] == 0{
              loops[i] = presses;
            }
          }
        },
        Module::Conjuction(c) => {
          if let Pulse::Low = c.send_pulse(){
            if loops[i] == 0{
              loops[i] = presses;
            }
          }
        }
      }
    }
    let mut b = false;
    for i in &loops{
      if *i == 0{
        b = true;
      }
    }
    if !b{
      break;
    }
    

  }*/
  //while counts.0 != -1{
  //machine.get_states();
  //counts = machine.push_button();
  //presses += 1;
  //machine.get_states();
  //counts = machine.push_button();
  //}
  //println!("{:?}", loops);
  //println!("{:?}", test_loop);
  println!("{}", presses);
}
#[derive(Debug, PartialEq, Clone)]
enum Pulse{
  High, Low, None
}

#[derive(Debug)]
enum State{
  On, Off
}
impl State{
  fn send_pulse(&mut self) -> Pulse{
    match self{
      State::On => {
        *self = State::Off;
        return Pulse::Low;
      },
      State::Off => {
        *self = State::On;
        return Pulse::High;
      }
    }
  }
}

#[derive(Debug)]
struct FlipFlop<'a>{
  state: State,
  dests: Vec<&'a str>
}
impl<'a> FlipFlop<'a>{
  fn new(v:Vec<&'a str>) -> Self{
    Self{state: State::Off, dests: v}
  }
  fn receive(&mut self, pulse:&Pulse) -> Pulse{
    match pulse{
      Pulse::Low => self.state.send_pulse(),
      _ => Pulse::None,
    }
  }
  fn has_dest(&self, s:&str) -> bool{
    let mut b = false;
    for c in &self.dests{
      if s == *c{
        return true;
      }
    }
    b
  }
}
#[derive(Debug)]
struct Conjuction<'a>{
  inputs: HashMap<&'a str, Pulse>,
  dests: Vec<&'a str>
}
impl<'a> Conjuction<'a>{
  fn new(v:Vec<&'a str>) -> Self{
    Self {inputs: HashMap::new(), dests: v}
  }
  fn add_input(&mut self, id:&'a str){
    self.inputs.insert(id, Pulse::Low);
  }
  fn receive(&mut self, pulse:&Pulse) -> Pulse{
    //println!("{}", id);
    //let inp = self.inputs.get_mut(id).unwrap();
    //*inp = pulse.clone();
    self.send_pulse()
  }
  fn change_input(&mut self, id:&str, pulse:&Pulse){
    //println!("{}", id);
    let inp = self.inputs.get_mut(id).unwrap();
    *inp = pulse.clone();
  }
  fn send_pulse(&self) -> Pulse{
    for pul in self.inputs.iter(){
      if *pul.1 == Pulse::Low{
        return Pulse::High;
      }
    }
    Pulse::Low
  }
  fn has_dest(&self, s:&str) -> bool{
    let mut b = false;
    for c in &self.dests{
      if s == *c{
        return true;
      }
    }
    b
  }
}
#[derive(Debug)]
struct Signal{
  pulse: Pulse,
  id: String
}

#[derive(Debug)]
struct Machine<'a>{
  broadcaster: Vec<&'a str>,
  modules: HashMap<&'a str, Module<'a>>,
  
}
impl<'a> Machine<'a>{
  fn new(input: &'a str) -> Self{
    let mut bc= Vec::new();
    let mut modules = HashMap::new();
    let re = Regex::new("^(.+) -> (.+)$").unwrap();
    let mut con_inputs = Vec::new();
    for line in input.lines(){
      let caps = re.captures(line).unwrap();
      let id = caps.get(1).unwrap().as_str();

      let dests_str = caps.get(2).unwrap().as_str();
      let dests: Vec<&str> = dests_str.split(", ").collect();
      let key = &id[1..];
      con_inputs.push((key, dests.clone()));
      if id.starts_with('%'){
        modules.insert(key , Module::FlipFlop(FlipFlop::new(dests)));
      }
      else if id.starts_with('&'){
        modules.insert(key, Module::Conjuction(Conjuction::new(dests)));
      }else{
        bc = dests;
      }
    }
    for con in con_inputs{
      for s in con.1{
        if let Some(m) = modules.get_mut(s){
          if let Module::Conjuction(c) = m{
            c.add_input(con.0);
          }
        }
      }
    }
    Self {broadcaster: bc, modules}
  }
  fn get_states(&self){
    println!("{:?}", self.modules);
  }
  fn get_loops(&mut self, id:&str){
    let mut presses = 1;
    loop{
      let mut signals = VecDeque::new();
      for id in &self.broadcaster{
        signals.push_back(Signal{id: id.to_string(), pulse:Pulse::Low});
      }
      while !signals.is_empty(){
        let sig = signals.pop_front().unwrap();
        let module_option = self.modules.get_mut(&*sig.id);
        if let Some(module) = module_option{
          let send_pulse = module.recieve(&*sig.id, &sig.pulse);
          let new_signals = module.get_signals(&sig.pulse, &send_pulse);
          for new_sig in new_signals{
            if new_sig.pulse != Pulse::None{
              if self.modules.contains_key(&*sig.id){
                //println!("{} {:?}-> {}", sig.id, new_sig.pulse, new_sig.id);
                if self.modules.contains_key(&*new_sig.id){
                  let next_module = self.modules.get_mut(&*new_sig.id).unwrap();
                  if let Module::Conjuction(c) = next_module{
                    c.change_input(&sig.id, &new_sig.pulse);
                  }
                }
                if new_sig.id == id && new_sig.pulse == Pulse::High{
                  println!("{} {}", sig.id, presses);
                }
                signals.push_back(new_sig);
              }
            }
          }
        }
      }
      presses += 1;
    }


  }
  fn push_button(&mut self) -> (i32, i32){
    let mut low_pulses = 1;
    let mut high_pulses = 0;
    let mut signals = VecDeque::new();
    for id in &self.broadcaster{
      signals.push_back(Signal{id: id.to_string(), pulse:Pulse::Low});
      low_pulses += 1;
    }

    while !signals.is_empty(){
      let sig = signals.pop_front().unwrap();
      //println!("{:?}", &sig);
      let module_option = self.modules.get_mut(&*sig.id);
      if let Some(module) = module_option{
        let send_pulse = module.recieve(&*sig.id, &sig.pulse);
        let new_signals = module.get_signals(&sig.pulse, &send_pulse);
        for new_sig in new_signals{
          if new_sig.pulse == Pulse::Low && new_sig.id == "rx"{
            return (-1, -1);
          }
          if new_sig.pulse != Pulse::None{
            if self.modules.contains_key(&*sig.id){
              match new_sig.pulse{
                Pulse::High => high_pulses += 1,
                Pulse::Low => low_pulses += 1,
                Pulse::None => ()
              }
              //println!("{} {:?}-> {}", sig.id, new_sig.pulse, new_sig.id);
              if self.modules.contains_key(&*new_sig.id){
                let next_module = self.modules.get_mut(&*new_sig.id).unwrap();
                if let Module::Conjuction(c) = next_module{
                  c.change_input(&sig.id, &new_sig.pulse);
                }
              }
              signals.push_back(new_sig);
            }
          }
        }
      }
    }
    (low_pulses, high_pulses)
  }
  fn find_inputs(&self, s:&'a str) -> Vec<&'a str>{
    let mut find = Vec::new();
    for val in &self.modules{
      let module = val.1;
      if(module.has_input(s)){
        find.push(*val.0);
      }
    }
    find
  }
}
#[derive(Debug)]
enum Module<'a>{
  FlipFlop(FlipFlop<'a>), Conjuction(Conjuction<'a>),
}

impl<'a> Module<'a>{
  fn recieve(&mut self, id:&str, pulse:&Pulse) -> Pulse{
    match self{
      Module::Conjuction(c) => c.receive(pulse),
      Module::FlipFlop(f) => f.receive(pulse)
    }
  }
  fn get_signals(&self, init_pulse:&Pulse, send_pulse:&Pulse) -> Vec<Signal>{
    let mut signals = Vec::new();
    match self{
      Module::Conjuction(c) => {
        for d in &c.dests{
          signals.push(Signal{id: d.to_string(), pulse: send_pulse.clone()})
        }
      },
      Module::FlipFlop(f) => {
        for d in &f.dests{
          signals.push(Signal{id: d.to_string(), pulse: send_pulse.clone()})
        }
      }
    }
    signals
  }
  fn has_input(&self, s:&str) -> bool{
    match self{
      Module::Conjuction(c) => {
        return c.has_dest(s);
      },
      Module::FlipFlop(f) => {
        return f.has_dest(s)
      }
    }
    false
  }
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
fn lcm(sizes:&Vec<u64>) -> u64{
  let mut lcm = *sizes.first().unwrap();
  for i in 1..sizes.len(){
    let n = sizes[i];
    lcm = (lcm * (n / gcd(lcm as u64, n)));
  }
  lcm
}