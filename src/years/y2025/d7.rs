use crate::gen::gen;
use std::time;
pub fn run(){
  let now = time::Instant::now();
  //p1();
  p2();
  let elapsed_time = now.elapsed();
  println!("Running part took {} milliseconds.", elapsed_time.as_millis());
}
#[derive(PartialEq)]
enum LabCell{
  None, Splitter
}

fn char_to_lc(c: char) -> LabCell{
  match c{
    '^' => LabCell::Splitter,
    _ => LabCell::None
  }
}

fn p1(){
  let input = gen::read_input(7, 2025).expect("No input file found");
  let mut lights = Vec::new();
  let mut lines = input.lines();
  let first = lines.next().unwrap();
  //let mut x = 0;
  for c in first.chars(){
    if c == 'S'{
      lights.push(true);
      //break;
    }else{
      lights.push(false);
    }
    //x+=1;
  }
  let width = lights.len();
  let mut lab_map = Vec::new();
  for line in lines{
    lab_map.push(line.chars().map(|c| char_to_lc(c)).collect::<Vec<LabCell>>());
  }
  let mut splits = 0;
  for y in 0..lab_map.len(){
    let mut new_lights = vec![false; width];
    for x in 0..width{
      if !lights[x]{
        continue;
      }
    //for l in &lights{
      if lab_map[y][x] == LabCell::Splitter{
        splits+=1;
        new_lights[x+1] = true;
        new_lights[x-1] = true;
      }else{
        new_lights[x] = true;
      }
    }
    lights = new_lights;
    //println!("{:?}", &lights);
  }
  //println!("{:?}", &lights);
  println!("{}", splits);
}

fn p2(){
  let input = gen::read_input(7, 2025).expect("No input file found");
  let mut lights = Vec::new();
  let mut lines = input.lines();
  let first = lines.next().unwrap();
  for c in first.chars(){
    if c == 'S'{
      lights.push(1);
    }else{
      lights.push(0);
    }
  }
  let width = lights.len();
  let mut lab_map = Vec::new();
  for line in lines{
    lab_map.push(line.chars().map(|c| char_to_lc(c)).collect::<Vec<LabCell>>());
  }
  for y in 0..lab_map.len(){
    let mut new_lights = vec![0; width];
    for x in 0..width{
      if lights[x] == 0{
        continue;
      }
      if lab_map[y][x] == LabCell::Splitter{
        new_lights[x+1] += lights[x] as u64;
        new_lights[x-1] += lights[x] as u64;
      }else{
        new_lights[x] += lights[x] as u64;
      }
    }
    lights = new_lights;
  }
  let mut timelines = 0;
  for l in lights{
    timelines += l;
  }
  println!("{}", timelines);
}