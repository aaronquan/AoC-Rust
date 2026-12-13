use std::{mem, thread::current};

use crate::gen::gen;

fn sum(v: &Vec<u32>) -> u32{
    let mut sum = 0;
    for s in v{
        sum += s;
    }
    sum
}

pub fn run(){
    let input = gen::get_from_arg("gear_ratios").expect("Input not found");

    part2(&input);
}

pub fn part1(input: &String){
    let lines = input.split('\n');
    let mut eg = EngineGrid::new();
    for line in lines{
        eg.parse_line(line.trim());
    }
    let numbers = eg.scan_numbers();
    println!("{} {}", &numbers.len(), sum(&numbers));
        //scrap solution 
        //scan as grid first

        //then scan numbers
}

fn part2(input: &String){
    let lines = input.split('\n');
    let mut eg = EngineGrid::new();
    for line in lines{
        eg.parse_line(line.trim());
    }
    let sum = eg.scan_gears();
    println!("{}", sum);
    //println!("{} {}", &numbers.len(), sum(&numbers));
}

#[derive(Debug)]
struct NumberBuilder{
    start_index: usize,
    number: u32,
    len: usize
}

impl NumberBuilder{
    fn add_digit(&mut self, digit:u8){
        self.number *= 10;
        unsafe{
            let arr = [digit, 0u8, 0u8, 0u8];
            self.number += mem::transmute::<[u8; 4], u32>(arr);
        }
        self.len += 1;
    }
}

#[derive(Debug)]
enum EngineElement{
    Empty,
    Number(u8),
    Gear(Vec<u32>),
    Symbol
}

struct EngineGrid{
    grid: Vec<Vec<EngineElement>>
}
impl EngineGrid{
    fn new() -> EngineGrid{
       EngineGrid { grid: Vec::new() }
    }
    fn parse_line(&mut self, line:&str){
        let mut new_line = Vec::new();
        for c in line.chars(){
            match c{
                '0'..='9' => new_line.push(EngineElement::Number(c.to_digit(10).unwrap().try_into().unwrap())),
                '.' => new_line.push(EngineElement::Empty),
                '*' => new_line.push(EngineElement::Gear(Vec::new())),
                _ => new_line.push(EngineElement::Symbol)
            }
        }
        self.grid.push(new_line);
    }
    fn scan_gears(&mut self) -> u32{
        self.scan_numbers();
        let mut sum = 0;
        for y in 0..self.grid.len(){
            for x in 0..self.grid[y].len(){
                match &self.grid[y][x]{
                    EngineElement::Gear(v) => {
                        if v.len() == 2{
                            sum += v[0] * v[1];
                        }
                        //println!("{:?}", v);
                    }
                    _ => ()
                }
            }
        }
        sum
    }

    fn scan_numbers(&mut self) -> Vec<u32>{
        let mut numbers = Vec::new();
        for y in 0..self.grid.len(){
            let mut current_number: Option<NumberBuilder> = None;
            for x in 0..self.grid[y].len(){
                match self.grid[y][x]{
                    EngineElement::Number(n) =>{
                        if let Some(ref mut num) = current_number{
                            num.add_digit(n);
                        }else{
                            let mut num_builder = NumberBuilder {
                                start_index: x,
                                number: 0,
                                len: 0
                            };
                            num_builder.add_digit(n);
                            current_number = Some(num_builder);
                        }
                    }
                    _ => {
                        if let Some(num) = &current_number{
                            //println!("{:?}", num);
                            if let Some(n) = self.check_number_next_pattern(num, y as i32){
                                numbers.push(n);
                            }
                            current_number = None;
                        }
                    }
                }
            }
            if let Some(num) = &current_number{
                if let Some(n) = self.check_number_next_pattern(num, y as i32){
                    numbers.push(n);
                }
            }
        }
        numbers
    }
    fn check_number_next_pattern(&mut self, num: &NumberBuilder, y: i32) -> Option<u32>{
        let mut check_indexes: Vec<(i32, i32)> = Vec::new();
        let end = (num.start_index+num.len) as i32 + 1;
        let start = num.start_index as i32 - 1;
        for i in start..end{
            check_indexes.push((i, y as i32 - 1));
            check_indexes.push((i, y as i32 + 1));
        }
        check_indexes.push((start, y as i32));
        check_indexes.push((end-1, y as i32));
        let mut out = None;
        for i in check_indexes{
            if let Some(element) = self.get_mut_element(i.0, i.1){
                match element{
                    EngineElement::Gear(ref mut v) => {
                        v.push(num.number);
                        out = Some(num.number);
                    },
                    EngineElement::Symbol => {
                        out = Some(num.number);
                    },
                    EngineElement::Number(n) => {
                        println!("{}", n);
                    },
                    _ => ()
                }
            }
        }
        None
    }
    fn get_element(&self, x:i32, y:i32) -> Option<&EngineElement>{
        let ys = y as usize; let xs = x as usize;
        if y >= 0 && ys < self.grid.len(){
            let row = &self.grid[ys];
            if x >= 0 && xs < self.grid[y as usize].len(){
                return Some(&self.grid[ys][xs]);
            }
        }
        None
    }
    fn get_mut_element(&mut self, x:i32, y:i32) -> Option<&mut EngineElement>{
        let ys = y as usize; let xs = x as usize;
        if y >= 0 && ys < self.grid.len(){
            let row = &self.grid[ys];
            if x >= 0 && xs < self.grid[y as usize].len(){
                return Some(&mut self.grid[ys][xs]);
            }
        }
        None
    }
}

fn bool_array(length: usize, s:usize, e: usize) -> Vec<bool>{
    let mut n = Vec::with_capacity(length);
    for i in 0..length{
        if i >= s && i < e{
            n.push(true);
        }else{
            n.push(false);
        }
    }
    n
}

fn _old(input: &String){
    let lines = input.split('\n');
    let mut last_line: Vec<bool> = Vec::new();
    let mut maybe: Vec<(u32, Vec<bool>)> = Vec::new(); 
    let mut parts: Vec<u32> = Vec::new();
    for line in lines{
        let trimmed_line_chars: Vec<char> = line.trim().chars().collect();
        let mut add = false;
        let mut number_string: Option<(String, usize)> = None;
        let mut current_line = Vec::new();
        for i in 0..trimmed_line_chars.len(){
            let c = trimmed_line_chars[i];
            if c.is_numeric(){
                match number_string{
                    Some(ref mut s) => s.0.push(c),
                    None => {
                        number_string = Some((c.to_string(), i));
                    }
                }
                if *last_line.get(i).unwrap_or(&false){
                    add = true;
                }
            }else if c != '.'{
                if let Some(s) = &number_string{
                    if add{
                        parts.push(s.0.parse::<u32>().unwrap());
                    }else{
                        let ba = bool_array(trimmed_line_chars.len(), s.1-1, s.1+s.0.len());
                        maybe.push((s.0.parse::<u32>().unwrap(), ba));
                    }
                }
                current_line.push(true);
                for m in &maybe{
                    //if m.
                }
            }else{
                current_line.push(false);
            }
        }
        last_line = current_line;
        if let Some(s) = &number_string{
            
        }
    }
}