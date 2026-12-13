use std::{print, println};
use std::cmp::min;

use crate::gen::gen;

pub fn run(){
  //p1();
  p2();
}

fn check_square(map: &Vec<Vec<bool>>, x: usize, y: usize, size: usize) -> bool{
  if !map[y+size][x]{
    return false;
  }
  if !map[y+size][x+size]{
    return false;
  }
  if !map[y][x+size]{
    return false;
  }
  return true;
}

fn p1(){
  let input = gen::read_input(3, 2026).expect("No input file found");

  let mut map: Vec<Vec<bool>> = Vec::new();

  

  for l in input.lines(){
    map.push(Vec::new());
    for c in l.chars(){
      match c{
        '#' => map.last_mut().unwrap().push(true),
        _ => map.last_mut().unwrap().push(false)
      }
    }
    println!("{}", l);

  }

  let width = map.first().unwrap().len();
  let height = map.len();

  let mut n_squares = 0;
  //check squares
  for y in 0..height-1{
    for x in 0..width-1{
      if !map[y][x]{
        continue;
      }
      let size_max = min(height-y, width-x)-1;
      for i in 1..=size_max{
        if check_square(&map, x, y, i){
          n_squares+=1;
        }
      }

    }
  }
  println!("{}", n_squares);



}

fn check_rot_square(map: &Vec<Vec<bool>>, x: i32, y: i32, sx: i32, sy: i32) -> bool{
  let width: i32 = map.first().unwrap().len() as i32;
  let height: i32 = map.len() as i32;

  let mut cx: i32 = x+sx;
  let mut cy: i32 = y+sy;
  //clockwise: sx,sy
  if cx >= width || cy >= height{
    return false;
  }

  if !map[cy as usize][cx as usize]{
    return false;
  }

  //opp: -sy, sx
  cx -= sy;
  cy += sx;

  if cx < 0 || cy >= height{
    return false;
  }
  if !map[cy as usize][cx as usize]{
    return false;
  }

  //anti: -sx, -sy
  cx -= sx;
  cy -= sy;

  if cx < 0 || cy < 0{
    return false;
  }
  if !map[cy as usize][cx as usize]{
    return false;
  }

  true
}

fn p2(){
  let input = gen::read_input(3, 2026).expect("No input file found");
  let mut map: Vec<Vec<bool>> = Vec::new();

  for l in input.lines(){
    map.push(Vec::new());
    for c in l.chars(){
      match c{
        '#' => map.last_mut().unwrap().push(true),
        _ => map.last_mut().unwrap().push(false)
      }
    }
    println!("{}", l);

  }

  let width = map.first().unwrap().len();
  let height = map.len();

  let mut n_squares = 0;
  //check squares
  for y in 0..height-1{
    for x in 0..width-1{
      if !map[y][x]{
        continue;
      }
      //let size_max = min(height-y, width-x)-1;
      for px in 1..width-x{
        for py in 0..height-y{
          if check_rot_square(&map, x as i32, y as i32, px as i32, py as i32){
            n_squares+=1;
          }
        }

      }

    }
  }
  println!("{}", n_squares);

}
