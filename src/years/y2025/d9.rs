use crate::gen::gen;
use std::{cmp::{max, min}, collections::HashMap, time};
use std::cmp::Ordering;
use std::collections::BTreeSet;
pub fn run(){
  let now = time::Instant::now();
  //p1();
  p2();
  let elapsed_time = now.elapsed();
  println!("Running part took {} milliseconds.", elapsed_time.as_millis());
}

struct Pos{
  x: i64,
  y: i64
}

fn get_area(p1: &Pos, p2: &Pos) -> i64{
  let dx = (p1.x - p2.x).abs() + 1;
  let dy = (p1.y - p2.y).abs() + 1;
  dx*dy
}

fn p1(){
  let input = gen::read_input(9, 2025).expect("No input file found");
  let mut pos = Vec::new();
  for line in input.lines(){
    let mut sp = line.split(",");
    let x = sp.next().unwrap().parse::<i64>().unwrap();
    let y = sp.next().unwrap().parse::<i64>().unwrap();
    pos.push(Pos{x, y});
  }
  let mut max_area = 0;
  for i in 0..pos.len()-1{
    for j in i+1..pos.len(){
      let area = get_area(&pos[i], &pos[j]);
      if area > max_area{
        max_area = area;
      }
    }
  }

  println!("{}", max_area);
}

#[derive(Debug, PartialEq, Eq)]
struct ScanLine{
  left: bool,
  y: i32
}

impl Ord for ScanLine{
  fn cmp(&self, other:&Self) -> Ordering{
    self.y.cmp(&other.y)
  }
}
impl PartialOrd for ScanLine{
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

fn update_comp_board(p1: &Pos, p2: &Pos, comp_x: &HashMap<i64, i32>, comp_y: &HashMap<i64, i32>, comp_board: &mut Vec<Vec<bool>>){
  if p1.x == p2.x{
    let y1 = comp_y[&p1.y];
    let y2 = comp_y[&p2.y];
    let x = comp_x[&p1.x];
    let lo = min(y1, y2);
    let hi = max(y1, y2);
    for i in lo..=hi{
      comp_board[i as usize][x as usize] = true;
    }
  }else{
    let x1 = comp_x[&p1.x];
    let x2 = comp_x[&p2.x];
    let y = comp_y[&p1.y];
    let lo = min(x1, x2);
    let hi = max(x1, x2);
    for i in lo..=hi{
      comp_board[y as usize][i as usize] = true;
    }
  }
}

fn in_compressed(comp_board: &Vec<Vec<bool>>, p1: &Pos, p2: &Pos) -> bool{
  let lo_x = min(p1.x, p2.x);
  let hi_x = max(p1.x, p2.x);
  let lo_y = min(p1.y, p2.y);
  let hi_y = max(p1.y, p2.y);
  for y in lo_y..=hi_y{
    for x in lo_x..=hi_x{
      if !comp_board[y as usize][x as usize]{
        return false;
      }
    }
  }
  true
}

fn p2(){
  let input = gen::read_input(9, 2025).expect("No input file found");
  let mut pos = Vec::new();
  let mut mx = 0;
  let mut my = 0;
  let mut x_values = BTreeSet::new();
  let mut y_values = BTreeSet::new();
  for line in input.lines(){
    let mut sp = line.split(",");
    let x = sp.next().unwrap().parse::<i64>().unwrap();
    let y = sp.next().unwrap().parse::<i64>().unwrap();
    x_values.insert(x);
    y_values.insert(y);
    pos.push(Pos{x, y});
    if x > mx{
      mx = x;
    }
    if y > my{
      my = y;
    }
  }
  let mut compress_x = HashMap::new();
  let mut i = 0;
  for x in &x_values{
    //println!("v: {}", x);
    compress_x.insert(*x, i);
    i+=1;
  }
  i = 0;
  let mut compress_y = HashMap::new();
  for y in &y_values{
    //println!("v: {}", y);
    compress_y.insert(*y, i);
    i+=1
  }
  println!("{:?}", &compress_y);
  //compressed board
  let mut comp_board = vec![vec![false; x_values.len()]; y_values.len()];
  for i in 1..pos.len(){
    let p1 = &pos[i-1];
    let p2 = &pos[i];
    update_comp_board(p1, p2, &compress_x, &compress_y, &mut comp_board);
  }
  update_comp_board(&pos[0], pos.last().unwrap(), &compress_x, &compress_y, &mut comp_board);
  /* 
  for y in 0..comp_board.len(){
    for x in 0..comp_board[y].len(){
      if comp_board[y as usize][x as usize]{
        print!("#");
      }else{
        print!(".");
      }
    }
    println!();
  }*/

  /* 
  //real board
  let mut board = vec![vec![false; mx as usize+1]; my as usize+1];
  for i in 1..pos.len(){
    let p1 = &pos[i-1];
    let p2 = &pos[i];
    if p1.x == p2.x{
      let lo = min(p1.y, p2.y);
      let hi = max(p1.y, p2.y);
      for y in lo..=hi{
        board[y as usize][p1.x as usize] = true;
      }
    }else{
      let lo = min(p1.x, p2.x);
      let hi = max(p1.x, p2.x);
      for x in lo..=hi{
        board[p1.y as usize][x as usize] = true;
      }
    }
  }
  let p1 = &pos[0];
  let p2 = pos.last().unwrap();
  if p1.x == p2.x{
    let lo = min(p1.y, p2.y);
    let hi = max(p1.y, p2.y);
    for y in lo..=hi{
      board[y as usize][p1.x as usize] = true;
    }
  }else{
    let lo = min(p1.x, p2.x);
    let hi = max(p1.x, p2.x);
    for x in lo..=hi{
      board[p1.y as usize][x as usize] = true;
    }
  }*/
  

  let mut scanner: Vec<Vec<ScanLine>> = vec![];
  for _ in 0..comp_board.len(){
    scanner.push(vec![]);
  }
  

  for i in 1..pos.len(){
    let p1 = &pos[i-1];
    let p2 = &pos[i];
    //record the scan line
    if p1.y == p2.y{
      let left = p2.x > p1.x;
      let lo = min(compress_x[&p1.x], compress_x[&p2.x]);
      let hi = max(compress_x[&p1.x], compress_x[&p2.x]);
      for x in lo..=hi{
        scanner[x as usize].push(ScanLine{left, y:compress_y[&p1.y]});
      }
    }
  }
  let p1 = pos.last().unwrap();
  let p2 = &pos[0];
  if p1.y == p2.y{
      let left = p2.x > p1.x;
      let lo = min(compress_x[&p1.x], compress_x[&p2.x]);
      let hi = max(compress_x[&p1.x], compress_x[&p2.x]);
      for x in lo..=hi{
        scanner[x as usize].push(ScanLine{left, y:compress_y[&p1.y]});
      }
    }

  for i in 0..comp_board.len(){
    scanner[i as usize].sort();
  }
  for x in 0..scanner.len(){
    let v = &scanner[x];
    let mut open = -1;
    let mut curr = None;
    for s in v{
      if open != -1{
        if curr.unwrap() != s.left{
          for y in open..=s.y{
            comp_board[y as usize][x] = true;
          }
          open = -1;
        }
      }else if curr == None || curr.unwrap() != s.left{
        open = s.y;
      }
      curr = Some(s.left);
      //print!("{} {}, ", s.left, s.y);
    }
    //println!();
  }
  /* 
  for y in 0..comp_board.len(){
    for x in 0..comp_board[y].len(){
      if comp_board[y as usize][x as usize]{
        print!("#");
      }else{
        print!(".");
      }
    }
    println!();
  }*/
  let mut max_size = 0;
  for i in 0..pos.len()-1{
    let p1 = Pos{x: compress_x[&pos[i].x] as i64, y: compress_y[&pos[i].y] as i64};
    for j in i+1..pos.len(){
      let p2 = Pos{x: compress_x[&pos[j].x] as i64, y: compress_y[&pos[j].y] as i64};
      if in_compressed(&comp_board, &p1, &p2){
        let area = get_area(&pos[i], &pos[j]);
        max_size = max(max_size, area);
      }
    }
  }
  println!("{}", max_size);
  /* 
  for y in 0..=my{
    for x in 0..=mx{
      if board[y as usize][x as usize]{
        print!("#");
      }else{
        print!(".");
      }
    }
    println!("");
  }
  */
}