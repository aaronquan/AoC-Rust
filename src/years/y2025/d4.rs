use crate::gen::gen;
use std::time;
use std::collections::VecDeque;
pub fn run(){
  let now = time::Instant::now();
  //p1();
  p2();
  let elapsed_time = now.elapsed();
  println!("Running part took {} milliseconds.", elapsed_time.as_millis());
}

#[derive(PartialEq)]
enum PrintCell{
  Empty, Roll
}

fn to_print_cell(c: char) -> PrintCell{
  match c{
    '@' => PrintCell::Roll,
    _ => PrintCell::Empty
  }
}

fn neighbours(grid:&Vec<Vec<PrintCell>>, x: i32, y: i32) -> u32{
  let mut count = 0;
  for j in -1..=1{
    if y+j < 0 || y+j >= grid.len() as i32{
      continue;
    }
    for i in -1..=1{
      //println!("{} {}", x+i, y+j);
      if (i == 0 && j == 0) || (x+i < 0 || x+i >= grid[(y+j) as usize].len() as i32){
        continue;
      }
      if grid[(y+j) as usize][(x+i) as usize] == PrintCell::Roll{
        count+=1;
      }
    }
  }
  count
}

fn p1(){
  let input = gen::read_input(4, 2025).expect("No input file found");
  let mut grid = Vec::new();
  
  for line in input.lines(){
    grid.push(line.chars().map(|c| to_print_cell(c)).collect::<Vec<PrintCell>>());
  }
  let width = grid[0].len();
  let height = grid.len();
  let mut accessable_rolls = 0;
  for y in 0..height{
    for x in 0..width{
      //println!("{} {}", x, y);
      if grid[y][x] == PrintCell::Roll && neighbours(&grid, x as i32, y as i32) < 4{
        accessable_rolls+=1;
        //println!("{} {}", x, y);
      }
    }
  }
  println!("{}", accessable_rolls);
}

fn p2(){
  let input = gen::read_input(4, 2025).expect("No input file found");
  let mut grid = Vec::new();
  let mut to_test = VecDeque::new();
  let mut in_q: Vec<bool> = Vec::new();

  let mut n = 0;
  for line in input.lines(){
    let prow = line.chars().map(|c| to_print_cell(c)).collect::<Vec<PrintCell>>();
    for i in 0..prow.len(){
      if prow[i] == PrintCell::Roll{
        in_q.push(true);
        to_test.push_back(n);
      }else{
        in_q.push(false);
      }
      n+=1;
    }
    grid.push(prow);
  }
  let height = grid.len();
  let width = grid[0].len();
  let mut accessable_rolls = 0;
  while !to_test.is_empty(){
    let k = to_test.len();
    for _ in 0..k{
      let test = to_test.pop_front().unwrap();
      let x = (test % width) as i32;
      let y = (test/width) as i32;
      in_q[test] = false;
      if neighbours(&grid, x as i32, y as i32) < 4{
        accessable_rolls+=1;
        grid[y as usize][x as usize] = PrintCell::Empty;
        for j in -1..=1{
          if y+j < 0 || y+j >= grid.len() as i32{
            continue;
          }
          for i in -1..=1{
            if (i == 0 && j == 0) || (x+i < 0 || x+i >= grid[(y+j) as usize].len() as i32){
              continue;
            }
            let key = ((y+j)*width as i32+(x+i)) as usize;
            if !in_q[key] && grid[(y+j) as usize][(x+i) as usize] == PrintCell::Roll{
              to_test.push_back(key);
              in_q[key] = true;
            }
          }
        }
      }
    }
  }
  println!("{}", accessable_rolls);
}