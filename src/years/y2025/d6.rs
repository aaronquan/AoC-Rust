use crate::gen::gen;
use std::time;
pub fn run(){
  let now = time::Instant::now();
  //p1();
  p2();
  let elapsed_time = now.elapsed();
  println!("Running part took {} milliseconds.", elapsed_time.as_millis());
}

enum Operator{
  Plus, Multiply
}

fn get_value(v: &Vec<u64>, op: &Operator) -> u64{
  let mut value = v[0];
  for i in 1..v.len(){
    match op{
      Operator::Multiply => value *= v[i],
      Operator::Plus => value += v[i]
    }
  }
  value
}

fn p1(){
  let input = gen::read_input(6, 2025).expect("No input file found");
  let mut numbers = Vec::new();
  let mut operators = Vec::new();
  let mut lines = input.lines();
  let mut num = 0;
  for c in lines.next().unwrap().chars(){
    if c == ' '{
      if num != 0{
        numbers.push(vec![num]);
        num = 0;
      }
    }else{
      num = num*10 + c.to_digit(10).unwrap() as u64;
    }
  }
  if num != 0{
    numbers.push(vec![num]);
  }

  for line in lines{
    num = 0;
    let mut i = 0;
    for c in line.chars(){
      if c == ' '{
        if num != 0{
          numbers[i].push(num);
          i+=1;
          num = 0;
        }
      }else if c == '*'{
        operators.push(Operator::Multiply);
      }else if c == '+'{
        operators.push(Operator::Plus);
      }else{
        num = num*10 + c.to_digit(10).unwrap() as u64;
      }
    }
    if num != 0{
      numbers[i].push(num);
    }
  }
  let mut total = 0;
  for i in 0..numbers.len(){
    let val = get_value(&numbers[i], &operators[i]);
    total += val;
    //println!("{}", val);
  }
  println!("{}", total);
}

struct GapOperator{
  op: Operator,
  gap: usize
}

fn p2(){
  let input = gen::read_input(6, 2025).expect("No input file found");
  let last_line = input.lines().last().unwrap();
  let mut gap_ops = Vec::new();
  let mut last_operator = Operator::Plus;
  let mut gap: usize = 0;
  for c in last_line.chars(){
    if c == '*'{
      if gap > 0{
        gap_ops.push(GapOperator{op: last_operator, gap: gap});
        gap = 0;
      }
      last_operator = Operator::Multiply;
    }
    else if c == '+'{
      if gap > 0{
        gap_ops.push(GapOperator{op: last_operator, gap: gap});
        gap = 0;
      }
      last_operator = Operator::Plus;
    }else{
      gap+=1;
    }
  }
  gap_ops.push(GapOperator{op: last_operator, gap: gap+1});

  let mut numbers = Vec::new();
  for gop in &gap_ops{
    let mut section: Vec<u64> = vec![0; gop.gap];
    numbers.push(section);
  }
  //println!("{:?}", numbers);

  for line in input.lines(){
    let mut chars = line.chars();
    match chars.next().unwrap(){
      '*'|'+' => break,
      _ => ()
    }

    let mut i: i32 = 0;
    let mut j = 0;
    for c in line.chars(){
      if c != ' '{
        //println!("{} {}", j, i);
        numbers[j][i as usize] = numbers[j][i as usize]*10 + c.to_digit(10).unwrap() as u64;
      }
      i+=1;
      if i as usize == gap_ops[j].gap{
        i = -1;
        j += 1;
      }
    }
    //println!("{}", line);
  }
  let mut total = 0;
  for i in 0..numbers.len(){
    //println!("{:?} {}", numbers[i], get_value(&numbers[i], &gap_ops[i].op));
    total += get_value(&numbers[i], &gap_ops[i].op);
  }
  println!("{}", total);
}