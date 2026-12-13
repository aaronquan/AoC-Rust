use std::{cmp::Ordering, collections::{BinaryHeap, HashMap}};

use regex::Regex;

use crate::gen::gen;


pub fn run(){
  let input = gen::get_from_arg("camel_cards").expect("no input");
  //part1(&input);
  part2(&input);
}


fn part1(input:&str){
  let cc = CamelCard::new(input, false);
  println!("{}", cc.winnings());
}

fn part2(input:&str){
  let cc = CamelCard::new(input, true);
  //println!("{}", )
  println!("{}", cc.winnings());
}
//for part 1 change jack above 10 in strength
#[derive(PartialEq, PartialOrd, Debug, Clone, Copy)]
enum Strength{
  Jack, Two, Three, Four, Five, Six, Seven, Eight, Nine, Ten, Queen, King, Ace
}
impl Strength{
  fn from_char(c:char) -> Self{
    match c{
      '2' => Strength::Two,
      '3' => Strength::Three,
      '4' => Strength::Four,
      '5' => Strength::Five,
      '6' => Strength::Six,
      '7' => Strength::Seven,
      '8' => Strength::Eight,
      '9' => Strength::Nine,
      'T' => Strength::Ten,
      'J' => Strength::Jack,
      'Q' => Strength::Queen,
      'K' => Strength::King,
      _ => Strength::Ace
    }
  }
  fn get_val(&self, b:bool) -> i32{
    if b && *self == Strength::Jack {
      return 0;
    }
    (*self) as i32
  }
}

#[derive(PartialEq, PartialOrd, Debug)]

enum HandType{
  High, One, Two, TwoPair, Three, Full, Four, Five
}
#[derive(Debug, PartialEq, Eq)]
struct Hand<'a>{
  hand: &'a str,
  bid: i32,
  joker_rule: bool
}
impl<'a> PartialOrd for Hand<'a>{
  fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
    Some(self.cmp(other))
}
}
impl<'a> Ord for Hand<'a>{
  fn cmp(&self, h:&Hand) -> Ordering{
    let t1 = self.get_type(self.joker_rule);
    let t2 = h.get_type(h.joker_rule);
    //println!("{:?} {:?}", h, t2);
    if t1 > t2{
      return Ordering::Less;
    }else if t1 < t2{
      return Ordering::Greater;
    }
    let c1: Vec<char> = self.hand.chars().collect();
    let c2: Vec<char> = h.hand.chars().collect();
    for i in 0..5{
      if Strength::get_val(&Strength::from_char(c1[i]), self.joker_rule) 
      > Strength::get_val(&Strength::from_char(c2[i]), h.joker_rule){
        return Ordering::Less;
      }
      else if Strength::get_val(&Strength::from_char(c1[i]), self.joker_rule) 
      < Strength::get_val(&Strength::from_char(c2[i]), h.joker_rule){
        return Ordering::Greater;
      }
    }
    Ordering::Equal
  }
}
impl<'a> Hand<'a>{
  fn get_type(&self, b:bool) -> HandType{
    let mut s = HashMap::new();
    let mut all = 0;
    for c in self.hand.chars(){
      if c == 'J'{
        all += 1;
      }
      else if s.contains_key(&c){
        s.insert(c, s.get(&c).unwrap()+1);
      }else{
        s.insert(c, 1);
      }
    }

    let mut vals: Vec<i32> = s.values().map(|v| v.clone()).collect();
    vals.sort();
    vals.reverse();
    if b{
      if vals.len() == 0{
        vals = vec![0];
      }
      vals[0] += all;
      //vals = vals.iter().map(|v| v+all).collect();
    }

    let first = vals.first().unwrap();
    if *first == 5{
      return HandType::Five;
    }
    else if *first == 4{
      return HandType::Four;
    }
    let second = vals[1];
    if *first == 3{
      if second == 2{
        return HandType::Full;
      }else{
        return HandType::Three;
      }
    }
    if *first == 2{
      if second == 2{
        return HandType::TwoPair;
      }
      return HandType::Two;
    }
    HandType::One
  }
  /* 
  fn cmp2(&self, h:&Hand) -> i32{
    //let mut b = 0;
    let t1 = self.get_type();
    let t2 = h.get_type();
    if t1 > t2{
      return 1;
    }else if t1 < t2{
      return -1;
    }
    let c1: Vec<char> = self.hand.chars().collect();
    let c2: Vec<char> = h.hand.chars().collect();
    for i in 0..5{
      if Strength::from_char(c1[i]) > Strength::from_char(c2[i]){
        return 1;
      }
      else if Strength::from_char(c1[i]) < Strength::from_char(c2[i]){
        return -1;
      }
    }
    0
  }
  fn cmp_char(c1:char, c2:char) -> i32{
    if c1.is_alphabetic() && c2.is_alphabetic(){
      
    }else if c1.is_alphabetic(){
      return 1;
    }
    else if c2.is_alphabetic(){
      return -1;
    }
    if c1 > c2{
      return 1;
    }
    else if c1 < c2{
      return -1;
    }
    0
  }*/
}

struct CamelCard<'a>{
  hands: Vec<Hand<'a>>,
  joker_rule: bool,
}
impl<'a> CamelCard<'a>{
  fn new(s:&'a str, b: bool) -> Self{
    let mut hands = Vec::new();
    let re = Regex::new("^(.*) (.*)$").unwrap();
    for line in s.lines(){
      let mut caps = re.captures(line).unwrap();
      let hand = caps.get(1).unwrap().as_str();
      let bid = caps.get(2).unwrap().as_str().parse::<i32>().unwrap();
      hands.push(Hand{hand, bid, joker_rule:b});
    }
    Self{hands: hands, joker_rule: b}
  }
  fn winnings(&self) -> i32{
    let mut ordered: BinaryHeap<&Hand> = BinaryHeap::new();
    for hand in &self.hands{
      //let mut n = 0;
      //for i in 0..ordered.len(){
        //if hand.cmp(ordered[i]) == -1{
        //  n = i;
        //  break;
        //}
      //}
      //ordered.insert(n, hand);
      println!("{:?} {:?}", hand, hand.get_type(self.joker_rule));
      ordered.push(hand);
      //println!("{:?}", &ordered);
    }
    //ordered.reverse();
    println!("{:?}", &ordered);

    let mut sum = 0;
    let mut i = 1;
    while !ordered.is_empty(){
      let o = ordered.pop().unwrap();
      println!("{:?}", o);
      sum += o.bid*(i) as i32;
      i += 1;
    }

    sum
  }
} 