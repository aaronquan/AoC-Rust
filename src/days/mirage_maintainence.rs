use crate::gen::gen;

pub fn run(){
    let input:String = gen::get_from_arg("mirage_maintainence").unwrap();
    //part1(&input);
    part2(&input);
}

fn part1(input:&String){
  let mut sum = 0;
  for line in input.lines(){
    let mut rep = SandReport::new(line);
    rep.gen_predictions();

    rep.print_report();
    let v = rep.next_val();
    sum += v;
  }
  println!("{}", sum);
}

fn part2(input:&String){
  let mut sum = 0;
  for line in input.lines(){
    let mut rep = SandReport::new(line);
    rep.gen_predictions();

    let v = rep.prev_val();
    println!("Val: {}", v);
    sum += v;

  }
  println!("{}", sum);
}

struct SandReport{
  starting: Vec<i32>,
  prediction: Vec<Vec<i32>>
}
impl SandReport{
  fn new(line:&str) -> Self{
    let mut starting = Vec::new();
    for strv in line.split(' '){
      starting.push(strv.parse::<i32>().unwrap());
    }
    Self{starting, prediction: Vec::new()}
  }
  fn gen_predictions(&mut self){
    let mut first_prediction = Vec::new();
    let mut next =  false;
    for i in 1..self.starting.len(){
      let value = self.starting[i] - self.starting[i-1];
      if value != 0{
        next = true;
      }
      first_prediction.push(value);

    }
    self.prediction.push(first_prediction);
    while next{
      next = false;
      let mut another_prediction = Vec::new();
      let last = self.prediction.last().unwrap();
      for i in 1..last.len(){
        let value = last[i] - last[i-1];
        if value != 0{
          next = true;
        }
        another_prediction.push(value);
      }
      self.prediction.push(another_prediction);
    }
  }
  fn next_val(&self) -> i32{
    let mut sum = 0;
    for v in &self.prediction{
      sum += v.last().unwrap();
    }
    sum += self.starting.last().unwrap();
    sum 
  }
  fn prev_val(&self) -> i32{
    let mut sum = 0;
    for v in self.prediction.iter().rev(){
      sum = v.first().unwrap() - sum;
      println!("{}", v.first().unwrap());
      println!("{}", sum);
    }
    sum = self.starting.first().unwrap() - sum;
    sum 
  }
  fn print_report(&self){
    println!("{}", i32_vec_string(&self.starting));
    for pre in &self.prediction{
      println!("{}", i32_vec_string(&pre));
    }
  }

}

fn i32_vec_string(v:&Vec<i32>) -> String{
  let strs: Vec<String> = v.iter().map(|u| u.to_string()).collect();
  strs.join(" ")
}