use crate::gen::gen;
use std::time;
use std::cmp::{Ordering, max};
pub fn run(){
  let now = time::Instant::now();
  //p1();
  p2();
  let elapsed_time = now.elapsed();
  println!("Running part took {} milliseconds.", elapsed_time.as_millis());
}

#[derive(Debug, Eq, PartialEq, PartialOrd, Clone)]
struct Range{
  start: u64,
  end: u64
}

impl Range{
  fn num_fresh() -> u64{

    0
  }
}

impl Ord for Range{
  fn cmp(&self, other: &Self) -> Ordering{
    self.start.cmp(&other.start)
  }
}

fn in_range(val: u64, ranges: &Vec<Range>) -> bool{
  for range in ranges{
    if val >= range.start && val <= range.end{
      return true;
    }
  }
  false
}

fn p1(){
  let input = gen::read_input(5, 2025).expect("No input file found");
  let mut sections = input.split("\r\n\r\n");
  let first = sections.next().unwrap();
  let mut ranges = Vec::new();
  for line in first.lines(){
    let mut nums = line.split('-');
    ranges.push(Range{
      start: nums.next().unwrap().parse::<u64>().unwrap(), 
      end: nums.next().unwrap().parse::<u64>().unwrap()
    });
  }
  ranges.sort();
  
  //println!("{:?}", ranges);
  let mut fresh = 0;
  let second = sections.next().unwrap();
  for num_str in second.lines(){
    let num = num_str.parse::<u64>().unwrap();
    if in_range(num, &ranges){
      fresh+=1;
    }
  }
  println!("{}", fresh);
}

fn check_overlaps(ranges: &Vec<Range>){
  for i in 1..ranges.len(){
    if ranges[i-1].end > ranges[i].start{
      println!("Overlap {}-{} {}-{}", ranges[i-1].start, ranges[i-1].end, ranges[i].start, ranges[i].end);
    }
  }
}

fn p2(){
  let input = gen::read_input(5, 2025).expect("No input file found");

  let mut sections = input.split("\r\n\r\n");
  let first = sections.next().unwrap();
  let mut ranges = Vec::new();
  for line in first.lines(){
    let mut nums = line.split('-');
    let range = Range{
      start: nums.next().unwrap().parse::<u64>().unwrap(), 
      end: nums.next().unwrap().parse::<u64>().unwrap()
    };
    ranges.push(range);
  }
  ranges.sort();
  //check_overlaps(&ranges);
  let mut no_overlap = Vec::new();
  
  for range in &ranges{
    if no_overlap.is_empty(){
      no_overlap.push(range.clone());
    }else if no_overlap.last().unwrap().end >= range.start{
      no_overlap.last_mut().unwrap().end = max(range.end, no_overlap.last().unwrap().end);
    }else{
      no_overlap.push(range.clone());
    }
  }
  let mut fresh = 0;
  for range in &no_overlap{
    fresh += range.end-range.start+1;
  }
  /* 
  for range in &no_overlap{
    println!("{}-{}", range.start, range.end);
  }
  check_overlaps(&no_overlap);*/
  println!("{}", fresh);
}