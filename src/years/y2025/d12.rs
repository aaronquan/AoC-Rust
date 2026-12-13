use crate::gen::gen;
use core::num;
use std::time;
pub fn run(){
  let now = time::Instant::now();
  p1();
  //p2();
  let elapsed_time = now.elapsed();
  println!("Running part took {} milliseconds.", elapsed_time.as_millis());
}

#[derive(Debug)]
struct Area{
  x: usize,
  y: usize
}

fn str_to_area(s: &str) -> Area{
  let mut x = 0;
  let mut y = 0;
  let mut ch = false;
  for c in s.chars(){
    if c == 'x'{
      ch = true;
    }else{
      if ch{
        y = y*10 + c.to_digit(10).unwrap() as usize;
      }else{
        x = x*10 + c.to_digit(10).unwrap() as usize;
      }
    }
  }
  Area{x, y}
}

fn simple_in_area(area: &Area, boxes: &Vec<usize>) -> bool{
  let nboxes: usize = boxes.iter().sum();
  //println!("{}", nboxes);
  let boxes_in_area = (area.x/3) * (area.y/3);

  nboxes <= boxes_in_area
}


//cheap solution , doesn't solve problem for all inputs
fn p1(){
  let input = gen::read_input(12, 2025).expect("No input file found");
  let mut sp = input.split("\r\n\r\n");
  for _ in 0..=5{
    let part = sp.next().unwrap();
    println!("{}", part);
  }
  let areas = sp.next().unwrap();
  println!("{}", areas);

  let mut num_in_area = 0;
  for line in areas.lines(){
    let mut sp = line.split(": ");
    let mut area = str_to_area(sp.next().unwrap());
    //println!("{:?}", area);
    let mut boxes: Vec<usize> = sp.next().unwrap().split(' ').map(|c| c.parse::<usize>().unwrap()).collect();
    //println!("{:?}", boxes);
    if simple_in_area(&area, &boxes){
      num_in_area += 1;
    }
  }
  println!("{}", num_in_area);
  
}

fn p2(){
  let input = gen::read_input(1, 2025).expect("No input file found");
}