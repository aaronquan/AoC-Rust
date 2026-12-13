use crate::gen::gen;
use std::time;
pub fn run(){
  let now = time::Instant::now();
  p1();
  //p2();
  let elapsed_time = now.elapsed();
  println!("Running part took {} milliseconds.", elapsed_time.as_millis());
}

fn as_digits(mut n: u64) -> Vec<u64>{
  let mut digits = Vec::new();
  while n > 0{
    digits.push(n%10);
    n/=10;
  }
  return digits;
}

fn is_invalid(n: u64) -> bool{
  let digs = as_digits(n);
  if digs.len() % 2 == 1{
    return false;
  }
  let half = digs.len()/2;
  for i in 0..half{
    if digs[i] != digs[i+half]{
      return false;
    }
  }

  true
}

fn p1(){
  let input = gen::read_input(2, 2025).expect("No input file found");

  let ranges = input.split(',');
  let mut added = 0;
  for range_str in ranges{
    let mut low: u64 = 0;
    let mut high: u64 = 0;
    let mut pass = false;
    for s in range_str.chars(){
      if s.is_numeric(){
        if !pass{
          low = low*10 + s.to_digit(10).unwrap() as u64;
        }else{
          high = high*10 + s.to_digit(10).unwrap() as u64;
        }
      }else if s == '-'{
        pass = true;
      }
    }

    for i in low..=high{
      if is_invalid(i){
        //println!("{}", i);
        added += i;
      }
    }

    //println!("{} to {}", low, high);
  }
  println!("{}", added);
}

fn is_invalid2(n: u64) -> bool{
  let digs = as_digits(n);
  let len = digs.len();
  for i in 1..=len/2{
    if is_repeat(&digs, i){
      return true;
    }

  }
  false
}

fn is_repeat(digits: &Vec<u64>, n: usize) -> bool{
  if digits.len() % n != 0{
      return false
  }
  let blocks = digits.len()/n;
  for i in 0..n{
    let mut j = i+n;
    while j < digits.len(){
      if digits[i] != digits[j]{
        return false;
      }
      j += n;
    }
  }
  true
}

fn p2(){
  let input = gen::read_input(2, 2025).expect("No input file found");

  let ranges = input.split(',');
  let mut added = 0;
  for range_str in ranges{
    let mut low: u64 = 0;
    let mut high: u64 = 0;
    let mut pass = false;
    for s in range_str.chars(){
      if s.is_numeric(){
        if !pass{
          low = low*10 + s.to_digit(10).unwrap() as u64;
        }else{
          high = high*10 + s.to_digit(10).unwrap() as u64;
        }
      }else if s == '-'{
        pass = true;
      }
    }

    for i in low..=high{
      if is_invalid2(i){
        //println!("{}", i);
        added += i;
      }
    }

    //println!("{} to {}", low, high);
  }
  println!("{}", added);
}