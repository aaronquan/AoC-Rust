use crate::gen::gen;
use std::time;
pub fn run(){
  let now = time::Instant::now();
  //p1();
  p2();
  let elapsed_time = now.elapsed();
  println!("Running part took {} milliseconds.", elapsed_time.as_millis());
}

fn p1(){
  let input = gen::read_input(3, 2025).expect("No input file found");
  let mut max_jolts = 0;
  for line in input.lines(){
    let mut tens_place= 0;
    let cvec = line.chars().map(|c| c.to_digit(10).unwrap() as u16).collect::<Vec<u16>>();
    for i in 1..cvec.len()-1{
      if cvec[i] > cvec[tens_place]{
        tens_place = i;
      }
    }
    let mut ones_place = tens_place+1;
    for j in tens_place+2..cvec.len(){
      if cvec[j] > cvec[ones_place]{
        ones_place = j;
      }
    }
    let jolts = cvec[tens_place]*10 + cvec[ones_place];
    //println!("{}", jolts);
    max_jolts += jolts;
  }

  println!("{}", max_jolts);
}

fn get_place(st: usize, digits: &Vec<u16>, rem: usize) -> usize{
  let mut place = st;
  for i in st+1..digits.len()-rem{
    if digits[i] > digits[place]{
      place = i;
    }
  }
  place
}

fn p2(){
  let input = gen::read_input(3, 2025).expect("No input file found");
  let mut max_jolts = 0;
  for line in input.lines(){
    let digits = line.chars().map(|c| c.to_digit(10).unwrap() as u16).collect::<Vec<u16>>();
    let mut jolts: u64 = 0;
    let mut cp = 0;
    for i in 0..12{
      let rem = 11-i;
      cp = get_place(cp, &digits, rem);
      jolts = jolts*10 + digits[cp] as u64;
      cp+=1;
    }
    //println!("{}", jolts);
    max_jolts += jolts;
  }

  println!("{}", max_jolts);
}