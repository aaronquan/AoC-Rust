
use std::println;

use crate::gen::gen;

pub fn run(){
  //p1();
  p2();
}

fn check_inst(src: &Vec<char>, l: usize) -> bool{
  let mut seq: Vec<char> = src[0..l].to_vec();
  let mut j = 0;
  for i in l..src.len(){
    if src[i] == seq[j] || src[i] == '?'{

    }else if seq[j] == '?'{
      seq[j] = src[i];
    }else{
      return false;
    }
    j+=1;
    if j >= l{
      j = 0;
    }
  }
  true
}

fn calc_insts(seq: &str) -> usize{

  let mut src: Vec<char> = Vec::new();
  let mut i = 0;

  let mut start = 0;
  let mut chars: Vec<char> = seq.chars().collect();

  for i in 0..chars.len(){
    let c = chars[i];
    if src.is_empty(){
      if c == '?'{
        continue;
      }else{
        src.push(c)
      }
    }else{
      src.push(c);
    }
  }
  if src.is_empty(){
    return 1;
  }

  println!("{:?}", &src);

  for i in 1..chars.len(){
    if check_inst(&src, i){
      return i;
    }
  }

  seq.len()
}

fn p1(){
  let input = gen::read_input(4, 2026).expect("No input file found");

  let mut score = 0;
  for l in input.lines(){
    let s = calc_insts(l);
    println!("{}", s);
    score += s;
  }

  println!("{}", score);
}

fn p2(){
  let input = gen::read_input(4, 2026).expect("No input file found");
  let imp = input.split_whitespace().collect::<Vec<_>>().join("");
  
  let v = calc_insts(&imp);

  println!("{}", v);
    
}