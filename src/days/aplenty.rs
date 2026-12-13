use std::{collections::HashMap, u32};

use crate::gen::gen;
use regex::Regex;
pub fn run(){
    let input = gen::get_from_arg("aplenty").unwrap();
    part2(&input);
}

fn part1(input:&String){
    let mut machine = Machine::new();
    machine.add_input(input);
    machine.run();
}

fn part2(input:&String){
    let mut machine = Machine::new();
    machine.add_input(input);
    machine.combinations();

}

#[derive(Debug)]
struct Machine{
    //names: Vec<String>,
    workflows: HashMap<String, Workflow>,
    ratings: Vec<Rating>
}
impl Machine{
    fn new() -> Self{
        Self{workflows: HashMap::new(), ratings: Vec::new()}
    }
    fn add_input(&mut self, input:&String){
        let mut workflow_line = true;
        for l in input.lines(){
            println!("{}", l);
            if l.is_empty(){
                workflow_line = false;
            }else{
                if workflow_line{
                    let workflow_reg = Regex::new("^([a-z]+)\\{(.+)\\}").unwrap();
                    if let Some(caps) = workflow_reg.captures(l){
                        let name: String = caps[1].to_owned();
                        let rule_string = &caps[2];
                        let workflow: Workflow = Workflow::new(&name, rule_string);
                        //println!("{:?}", &workflow);
                        self.workflows.insert(name, workflow);
                    }
                }else{
                    let rating = Rating::new(l);
                    //println!("{:?}", rating);
                    self.ratings.push(rating);
                }
            }

        }
    }
    fn run_rating(&self, rating:&Rating) -> Option<WorkflowResult>{
        let mut current = &RuleResult::Redirect("in".to_owned());
        while let RuleResult::Redirect(re) = current{
            //println!("{re}");
            current = self.workflows.get(re).expect("Redirect doesn't exist").run_rating(rating);
        }
        println!("{:?}", &rating);
        println!("{:?}", &current);
        match current{
            RuleResult::Result(res) => Some(res.clone()),
            _ => None
        }
    }
    fn run(&self){
        let mut sum = 0;
        for rating in &self.ratings{
            let result = self.run_rating(rating).expect("Returns workflow result");
            if let WorkflowResult::Accept = result{
                sum += rating.sum();
            }
        }   
        println!("{}", sum);
    }
    fn combinations(&self){
        //let mut  = Range::new(1, 4000);
        let init_branch = Branch::new(RuleResult::Redirect("in".to_owned()), 1, 4000);
        let mut branches = Vec::<Branch>::new();
        branches.push(init_branch);
        let mut combos = 0;
        while !branches.is_empty(){
            let next = branches.pop().unwrap();
            //println!("{:?}", &next);
            let workflow = self.workflows.get(next.get_redirect().unwrap()).unwrap();
            let next_branches = workflow.gen_branches(&next.rating_range);
            for branch in next_branches{
              match &branch.result{
                RuleResult::Redirect(_) => branches.push(branch),
                RuleResult::Result(res) => {
                  if let WorkflowResult::Accept = res{
                    combos += branch.rating_range.combinations();
                    println!("{:?} {:?}", &next.result, &branch);
                  }
                }
              }
            }
            
        }

        println!("{}", combos);

    }
}
#[derive(Debug)]
struct Branch{
    result: RuleResult,
    rating_range: RatingRanges
}
impl Branch{
    fn new(result:RuleResult, min:u32, max:u32) -> Self{
        Self{result, rating_range: RatingRanges::new(min, max)}
    }
    fn get_redirect(&self) -> Option<&String>{
        if let RuleResult::Redirect(re) = &self.result{
            return Some(re);
        }
        None
    }
}

#[derive(Debug, Clone)]
enum WorkflowResult{
    Accept,
    Reject
}
#[derive(Debug)]
enum CompareSymbol{
    GreaterThan, LessThan
}
impl CompareSymbol{
    fn from_str(s:&str) -> Self{
        match s{
            ">" => Self::GreaterThan,
            "<" => Self::LessThan,
            _ => Self::GreaterThan
        }
    }
    fn test(&self, arg1: u32, arg2: u32) -> bool{
        match self{
            CompareSymbol::GreaterThan => arg1 > arg2,
            CompareSymbol::LessThan => arg1 < arg2
        }
    }
}
#[derive(Debug)]
struct WorkflowRule{
    comparison: CompareSymbol,
    rating_variable: char,
    value: u32,
    result: RuleResult
}
impl WorkflowRule{
    //only used for testing
    fn def() -> Self{
        Self {comparison: CompareSymbol::GreaterThan, rating_variable: 'a', value: 0, result: RuleResult::Result(WorkflowResult::Accept)}
    }
    fn new(rating_variable: char, comparison:CompareSymbol, value: u32, result: RuleResult) -> Self{
        Self{rating_variable, comparison, value, result}
    }
    fn run_rating(&self, rating:&Rating) -> Option<&RuleResult>{
        match self.rating_variable{
            'a' => {
                if self.comparison.test(rating.a, self.value){
                    Some(&self.result)
                }else{
                    None
                }
            },
            'x' => {
                if self.comparison.test(rating.x, self.value){
                    Some(&self.result)
                }else{
                    None
                }
            },
            'm' => {
                if self.comparison.test(rating.m, self.value){
                    Some(&self.result)
                }else{
                    None
                }
            },
            's' => {
                if self.comparison.test(rating.s, self.value){
                    Some(&self.result)
                }else{
                    None
                }
            }
            _ => None
        }
    }
    fn gen_branch(&self, ranges:&RatingRanges) -> (Branch, RatingRanges){
      let mut range_in = ranges.clone();
      let mut range_out = ranges.clone();
      match &self.rating_variable{
        'x' => {
          match self.comparison{
            CompareSymbol::GreaterThan => {
              range_in.x_range.min = self.value + 1;
              range_out.x_range.max = self.value;
            },
            CompareSymbol::LessThan => {
              range_in.x_range.max = self.value - 1;
              range_out.x_range.min = self.value;
            }
          }
        },
        'm' => {
          match self.comparison{
            CompareSymbol::GreaterThan => {
              range_in.m_range.min = self.value + 1;
              range_out.m_range.max = self.value;
            },
            CompareSymbol::LessThan => {
              range_in.m_range.max = self.value - 1;
              range_out.m_range.min = self.value;
            }
          }
        },
        'a' => {
          match self.comparison{
            CompareSymbol::GreaterThan => {
              range_in.a_range.min = self.value + 1;
              range_out.a_range.max = self.value;
            },
            CompareSymbol::LessThan => {
              range_in.a_range.max = self.value - 1;
              range_out.a_range.min = self.value;
            }
          }
        },
        's' => {
          match self.comparison{
            CompareSymbol::GreaterThan => {
              range_in.s_range.min = self.value + 1;
              range_out.s_range.max = self.value;
            },
            CompareSymbol::LessThan => {
              range_in.s_range.max = self.value - 1;
              range_out.s_range.min = self.value;
            }
          }
        }
        _ => ()
      }
    (Branch{result: self.result.clone(), rating_range: range_in}, range_out)
    }

}
#[derive(Debug, Clone)]
enum RuleResult{
    Redirect(String),
    Result(WorkflowResult)
}
impl RuleResult{
    fn from_string(s:&str) -> Self{
        match s{
            "A" => Self::Result(WorkflowResult::Accept),
            "R" => Self::Result(WorkflowResult::Reject),
            _ => Self::Redirect(s.to_owned()),
        }
    }
}
#[derive(Debug)]
struct Workflow{
    name: String,
    rules: Vec<WorkflowRule>,
    default: RuleResult
}
impl Workflow{
    fn new(name:&str, rule_string:&str) -> Self{
        let mut rules = Vec::new();
        let mut rule_split: Vec<&str> = rule_string.split(",").collect();
        let last = rule_split.pop().unwrap();
        let default = RuleResult::from_string(last);
        let start = WorkflowRule::def();
        for rule_str in rule_split{
            let rule_reg = Regex::new("^([xmas])([<>])([0-9]+):([a-zAR]+)$").unwrap();
            if let Some(caps) = rule_reg.captures(rule_str){
                let rat_var = caps[1].chars().next().unwrap();
                let sign = CompareSymbol::from_str(&caps[2]);
                let cmp_value = caps[3].parse::<u32>().unwrap();
                let result = RuleResult::from_string(&caps[4]);
                let rule = WorkflowRule::new(rat_var, sign, cmp_value, result);
                rules.push(rule);
            }
        }
        Self { name: name.to_owned(), rules, default }
    }
    fn run_rating(&self, rating:&Rating) -> &RuleResult{
        for rule in &self.rules{
            if let Some(res) = rule.run_rating(rating){
                return res;
            }
        }
        &self.default
    }
    fn gen_branches(&self, range:&RatingRanges) -> Vec<Branch>{
      let mut branches = Vec::new();
      let mut next_rating = range.clone();
      for rule in &self.rules{
        let gen = rule.gen_branch(&next_rating);
        branches.push(gen.0);
        next_rating = gen.1;
      }
      branches.push(Branch{result: self.default.clone(), rating_range: next_rating});
      branches
    }
}
#[derive(Debug)]
struct Rating{
    x: u32,
    m: u32,
    a: u32,
    s: u32
}
impl Rating{
    fn new(rat_str:&str) -> Self{
        let reg = Regex::new("^\\{x=([0-9]+),m=([0-9]+),a=([0-9]+),s=([0-9]+)\\}$").unwrap();
        let mut x = 0; let mut m = 0;  let mut a = 0; let mut s = 0;
        if let Some(caps) =  reg.captures(rat_str){
            x = caps[1].parse::<u32>().unwrap();
            m = caps[2].parse::<u32>().unwrap();
            a = caps[3].parse::<u32>().unwrap();
            s = caps[4].parse::<u32>().unwrap();
        }
        Self{x, m, a, s}
    }
    fn sum(&self) -> u32{
        self.x + self.m + self.a + self.s
    }
}
#[derive(Clone, Debug)]
struct RatingRanges{
    x_range: Range,
    m_range: Range,
    a_range: Range,
    s_range: Range
}
impl RatingRanges{
    fn new(min: u32, max:u32) -> Self{
        Self{
          x_range: Range::new(min, max), 
          m_range: Range::new(min, max),
          a_range: Range::new(min, max),
          s_range: Range::new(min, max)
        }
    }
    fn combinations(&self) -> u64{
      self.x_range.get_range()*self.m_range.get_range()*self.a_range.get_range()*self.s_range.get_range()
    }
}
#[derive(Clone, Debug)]
struct Range{
    max:u32,
    min:u32
}
impl Range{
    fn new(min:u32, max:u32) -> Self{
        assert!(min < max, "Max less than min");
        Self{min, max}
    }
    fn get_range(&self) -> u64{
      (self.max - self.min + 1) as u64
    }
}