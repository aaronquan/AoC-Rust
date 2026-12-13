use crate::gen::gen;

pub fn run(){
  //p1();
  p2();
}

fn p1(){
  let input = gen::read_input(1, 2025).expect("No input file found");
  let mut pointing = 50;
  let mut password = 0;
  for line in input.lines(){
    let mut rotate = 0;
    let mut left = false;
    for c in line.chars(){
      if c == 'L'{
        left = true;
      }else if c == 'R'{
        left = false;
      }else{
        rotate = rotate*10 + c.to_digit(10).unwrap() as i32;
      }
    }
    rotate %= 100;
    if left{
      pointing -= rotate;
      if pointing < 0{
        pointing += 100;
      }
    }else{
      pointing += rotate;
      if pointing >= 100{
        pointing -= 100;
      }
    }
    if pointing == 0{
      password+=1;
    }
    
  }
  println!("{}", password);
}

fn p2(){
  let input = gen::read_input(1, 2025).expect("No input file found");
  let mut pointing = 50;
  let mut password = 0;
  for line in input.lines(){
    let mut rotate = 0;
    let mut left = false;
    for c in line.chars(){
      if c == 'L'{
        left = true;
      }else if c == 'R'{
        left = false;
      }else{
        rotate = rotate*10 + c.to_digit(10).unwrap() as i32;
      }
    }
    password += rotate/100;
    rotate %= 100;
    if left{
      if pointing - rotate < 0 && pointing != 0{
        password+=1;
      }
      pointing -= rotate;
      if pointing < 0{
        pointing += 100;
      }
      if pointing == 0{
        password+=1;
      }
    }else{
      pointing += rotate;
      if pointing >= 100{
        password+=1;
        pointing -= 100;
      }
    }
    //println!("{}", pointing);
  }
  println!("{}", password);
}