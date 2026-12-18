
use crate::gen::gen;

use std::{fmt, println};
use std::collections::HashSet;

pub fn run(){
  //p1();
  p2();
}



fn oct(v: i32) -> i32{
  let octal = format!("{:o}", v);
  return octal.parse::<i32>().unwrap();
}

fn bksp(v: i32) -> i32{
  return v/10;
}

fn press(v: i32, d: i32) -> i32{
  return v * 10 + d;
}

fn multiply(v: i32, d: i32) -> i32{
  return v * d;
}

fn divide(v: i32, d: i32) -> i32{
  return v / d;
}

fn replace(mut v: i32, f: i32, r: i32) -> i32{
  if v == 0 && f == 0{
    return r;
  }
  let mut res = 0;
  let mut m: i32 = 1;
  while v > 0{
    let k = v % 10;
    if k == f{
      res += r*m;
    }else{
      res += k*m;
    }
    m *= 10;
    v /= 10;
  }
  res
}

#[derive(Debug, Clone, Copy)]
enum Function{
  Oct,
  Bksp,
  Press,
  Multiply,
  Divide,
  Replace
}

#[derive(Debug, Clone, Copy)]
struct FnCall{
  f: Function,
  d1: Option<i32>,
  d2: Option<i32>
}

impl FnCall{
  fn run(self, v: i32) -> i32{
    match self.f {
      Function::Bksp => bksp(v),
      Function::Oct => oct(v),
      Function::Multiply => multiply(v, self.d1.unwrap()),
      Function::Divide => divide(v, self.d1.unwrap()),
      Function::Press => press(v, self.d1.unwrap()),
      Function::Replace => replace(v, self.d1.unwrap(), self.d2.unwrap())
    }
  }
}

fn parse_functions(input: &String) -> Vec<FnCall>{
  let mut fns = Vec::new();

  for l in input.split_whitespace(){

    let mut c = l.chars();
    let f = c.nth(1).unwrap();
    let mut fun = Function::Press;
    let mut d1 = 0;
    let mut d2 = None;
    if f == 'b'{
      fns.push(FnCall { f: Function::Bksp, d1: None, d2: None });
      continue;
    }else if f == 'o'{
      fns.push(FnCall { f: Function::Oct, d1: None, d2: None });
      continue;
    }else if f == '*'{
      fun = Function::Multiply;
    }else if f == '/'{
      fun = Function::Divide;
    }else{
      d1 = f.to_digit(10).unwrap() as i32;
    }

    let s = c.next().unwrap();
    if s == ']'{
      
    }else if s == '-'{
      fun = Function::Replace;
      let t = c.nth(1).unwrap().to_digit(10).unwrap() as i32;
      d2 = Some(t);
    }else{
      d1 = s.to_digit(10).unwrap() as i32;
    }
    fns.push(FnCall {f: fun, d1: Some(d1), d2});

  }

  fns
}

fn p1(){
  let input = gen::read_input(5, 2026).expect("No input file found");

  //let t = replace(0, 0, 2);
  //let t2 = replace(19994, 1, 2);

  //println!("{} {}", t, t2);

  let mut fns: Vec<FnCall> = parse_functions(&input);

  let mut set: HashSet<i32> = HashSet::new();
  
  for f1 in &fns{
    let mut v = f1.run(0);
    for f2 in &fns{
      let mut v2 = f2.run(v);
      for f3 in &fns{
        let mut v3 = f3.run(v2);
        //println!("{}", v3);
        set.insert(v3);
      }
    }
  }

  let mut sum = 0;
  for i in &set{
    sum += i;
  }
  //println!("{:?}", set);
  //println!("{:?}", sum);

  //println!("{:?}", fns);

}

fn get_all(v: i32, fns: &Vec<FnCall>, set: &mut HashSet<i32>, seen: &mut Vec<bool>){
  //if i == 3{
  set.insert(v);
  //  return;
  //}
  for f in fns{
    let v = f.run(v);
    if v > 9999{
      continue;
    }
    if !seen[v as usize]{
      seen[v as usize] = true;
      get_all(v, fns, set, seen);
    }
  }
}

fn p2(){
  let input = gen::read_input(5, 2026).expect("No input file found");
  let fns: Vec<FnCall> = parse_functions(&input);
  let mut set: HashSet<i32> = HashSet::new();
  let mut seen = vec![false; 10000];

  get_all(0, &fns, &mut set, &mut seen);

  let mut sum = 0;
  for i in &set{
    sum += i;
  }

  println!("{:?}", &sum);

  //println!("{:?}", &set);
}