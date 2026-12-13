use std::{collections::HashMap, hash::Hash};

use crate::gen::gen;
use regex;
pub fn run(){
    let contents = gen::get_from_arg("cube_conundrum");
    if let Some(c) = contents{
        //_part_1(&c);
        part_2(&c);
    }else{
        println!("{}", "no file");
    }
}


fn _part_1(input: &String){
    let line_split = input.split("\n");
    let mut cube_con = CubeConundrum::new(12, 13, 14);
    for line in line_split{
        let line = line.trim_end();
        cube_con.add_game(line);
        
    }
    let output = cube_con.sum_valid_games().to_string();
    gen::write_output_from_arg("cube_conundrum", &output);
    println!("{}", &output);
}

fn part_2(input: &String){
    let line_split = input.split("\n");
    let mut cube_con = CubeConundrum::new(12, 13, 14);
    for line in line_split{
        let line = line.trim_end();
        cube_con.add_game(line);
        
    }
    let output = cube_con.sum_power_games().to_string();
    gen::write_output_from_arg("cube_conundrum", &output);
    println!("{}", &output);
}

#[derive(Debug, PartialEq, Eq, Hash, Clone)]
enum Colour{
    Red, Green, Blue
}

impl Colour{
    fn from_string(s:&str) -> Colour{
        match s{
            "red" => Colour::Red,
            "green" => Colour::Green,
            "blue" => Colour::Blue,
            _ => Colour::Red
        }
    }
}
#[derive(Debug)]
struct CubeRoll{
    value: u32,
    colour: Colour
}
#[derive(Debug)]
struct CubeGame{
    id: usize,
    subsets: Vec<Vec<CubeRoll>>
}

impl CubeGame{
    fn new(id:usize) -> CubeGame{
        CubeGame { id: id, subsets: Vec::new() }
    }
    fn add_subset(&mut self, v:Vec<CubeRoll>){
        self.subsets.push(v);
    }
    fn is_valid(&self, limit_map: &HashMap<Colour, u32>) -> bool{
        for subset in &self.subsets{
            for roll in subset{
                let val = limit_map.get(&roll.colour).unwrap();
                if roll.value > *val{
                    return false
                }
            }
        }
        true
    }
    fn min_colours(&self) -> HashMap<Colour, u32>{
        let mut mins = HashMap::new();
        for subset in &self.subsets{
            for roll in subset{
                if let Some(min) = mins.get(&roll.colour){
                    if roll.value > *min{
                        mins.insert(roll.colour.clone(), roll.value);
                    }
                }else{
                    mins.insert(roll.colour.clone(), roll.value);
                }
            }
        }
        mins
    }   
}
#[derive(Debug)]
struct CubeConundrum{
    //red_limit: u32,
    //green_limit: u32,
    //blue_limit: u32,
    limits: HashMap<Colour, u32>,
    games: Vec<CubeGame>
}

impl CubeConundrum{
    fn new(rl:u32, gl:u32, bl: u32) -> CubeConundrum{
        let mut limits = HashMap::new();
        limits.insert(Colour::Red, rl);
        limits.insert(Colour::Blue, bl);
        limits.insert(Colour::Green, gl);
        CubeConundrum{
            //red_limit: rl, green_limit: gl, blue_limit: bl,
            games: Vec::new(),
            limits: limits
        }
    }

    fn sum_valid_games(&self) -> u32{
        let mut sum = 0;
        for g in &self.games{
            if g.is_valid(&self.limits){
                sum += g.id as u32;
            }
        }
        sum
    }

    fn sum_power_games(&self) -> u32{
        let mut sum = 0;
        for g in &self.games{
            let min_map = g.min_colours();
            sum += min_map.get(&Colour::Red).unwrap()
            *min_map.get(&Colour::Green).unwrap()
            *min_map.get(&Colour::Blue).unwrap();
        }
        sum
    }

    fn add_game(&mut self, s: &str){
        let mut input_split = s.split(':');
        let game = input_split.next().unwrap();
        
        let game_id_reg = regex::Regex::new("^Game ([0-9]+)$").unwrap();
        let game_id = game_id_reg.captures(game).unwrap()
        .get(1).expect("Input has no game id").as_str().parse::<usize>().unwrap();
        let mut new_game = CubeGame::new(game_id);

        let subsets_input = input_split.next().unwrap().trim().split("; ");
        let roll_subset_reg = regex::Regex::new("([0-9]+) (red|blue|green)").unwrap();
        for subset_input in subsets_input{
            let roll_inputs = subset_input.split(", ");
            let mut subset: Vec<CubeRoll> = Vec::new();
            for roll_input in roll_inputs{
                let captures = roll_subset_reg.captures(roll_input).expect("Incorrect subset input");
                let mut captures_iter = captures.iter();
                let value = captures.get(1).expect("Number input not found").as_str().parse::<u32>().expect("Number input is not number");
                let colour = Colour::from_string(captures.get(2).expect("Number input has no colour").as_str());
                subset.push(CubeRoll{value, colour});
            }
            new_game.add_subset(subset);
        }
        self.games.push(new_game);

    }
}