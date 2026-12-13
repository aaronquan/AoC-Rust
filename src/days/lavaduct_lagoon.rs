use std::collections::HashMap;
use std::cmp;
use crate::gen::gen;

pub fn run(){
    let input = gen::get_from_arg("lavaduct_lagoon").expect("No input file");

    //part_1(&input);
    part_2(&input);
}

fn part_2(input:&String){
    let lines = input.lines();
    let mut p1_plan = Vec::new();
    let mut plan = Vec::new();
    for l in lines{
        let spl: Vec<&str> = l.split(' ').collect();
        let direction = Direction::from_char(&spl[0].chars().next().unwrap());
        let moves: usize = spl[1].parse::<usize>().unwrap();
        let colour_code: &str = &spl[2][1..spl[2].len()-1];
        //println!("{:?}", direction);
        //println!("{:?}", moves);
        //println!("{:?}", colour_code);

        plan.push(DigPlanStep::from_hex_code( colour_code));
        p1_plan.push(DigPlanStep::new(direction, moves, colour_code));
    }
    
    /* 
    println!("{:?}", &p1_plan);

    let mut it = p1_plan.iter();
    let first = it.next().unwrap();
    let mut nsteps:i64 = first.steps as i64 + 1;
    let first_direction = first.direction;
    let mut first_direction_steps = (first.steps + 1) as i32;
    let mut perpendicular_direction_steps = 1;
    let mut position = Position::base();
    let second = it.next().unwrap();
    let mut second_direction = second.direction;
    nsteps += ((second.steps) as i32 * first_direction_steps) as i64;


    position.move_steps_in_direction(&first.steps, &first.direction);
    position.move_steps_in_direction(&second.steps, &second.direction);
    let mut last_direction = second_direction;
    for step in it{
        if first_direction == step.direction{
            first_direction_steps += step.steps as i32;
            if last_direction == second_direction{
                nsteps += step.steps as i64;
            }
        }else if first_direction.opposite() == step.direction{
            first_direction_steps -= step.steps as i32;
        }else if second_direction == step.direction{
            perpendicular_direction_steps += step.steps as i32;
            nsteps += ((step.steps) as i32 * first_direction_steps) as i64;
        }else if second_direction.opposite() == step.direction{
            perpendicular_direction_steps -= step.steps as i32;
            if perpendicular_direction_steps > 0{
                if last_direction == first_direction{
                    nsteps -= ((step.steps-1) as i32 * (first_direction_steps - 1)) as i64;
                }else if last_direction == first_direction.opposite(){
                    nsteps -= ((step.steps) as i32 * (first_direction_steps - 1)) as i64;
                }
            }else{
                panic!("steps shouldn't be neg");
            }
        }
        println!("{:?}", step);
        println!("{} {}", first_direction_steps, perpendicular_direction_steps);
        println!("{nsteps}");
        last_direction = step.direction;
        position.move_steps_in_direction(&step.steps, &step.direction);
    }

    println!("{nsteps}");
    */

    let mut points = Vec::new();
    let mut position = Position::base();
    //points.push(position.clone());
    let mut perimeter = 0;
    for step in plan{
        points.push(position.clone());
        perimeter += step.steps;
        position.move_steps_in_direction(&step.steps, &step.direction);
    }
    //points.push(position.clone());

    //shoe lace formula for area

    let mut area: i64 = 0;
    for i in 0..points.len(){
        if i == 0 {
            area += ((points[i+1].x as i64 - points[points.len()-1].x as i64)*points[i].y as i64) as i64;
        }else if i + 1 == points.len(){
            area += ((points[0].x as i64 - points[i-1].x as i64)*points[i].y as i64) as i64;
        }
        else{
            println!("{}", points[i+1].x - points[i-1].x);
            println!("{}", points[i].y);
            area += ((points[i+1].x as i64 - points[i-1].x as i64)*points[i].y as i64) as i64;
        }
    }
    let mut area: u64 = area.abs() as u64 / 2; // picks formula
    //println!("{:?}", points);
    //println!("{:?}", area);

    let interior = area - (perimeter as u64)/2 + 1;
    let nfill = interior + perimeter as u64;
    println!("{nfill}");

    
}

fn rearrange(plan: &Vec<DigPlanStep>){
    let mut min_x = 0; let mut min_y = 0;
    let mut first_instruction_id = 0;
    let mut position = Position::base();
    for step in plan{
        position.move_steps_in_direction(&step.steps, &step.direction)
    }
}

fn part_1(input:&String){
    let lines = input.lines();

    let mut plan = Vec::new();
    for l in lines{
        let spl: Vec<&str> = l.split(' ').collect();
        let direction = Direction::from_char(&spl[0].chars().next().unwrap());
        let moves: usize = spl[1].parse::<usize>().unwrap();
        let colour_code: &str = &spl[2][1..spl[2].len()-1];
        //println!("{:?}", direction);
        //println!("{:?}", moves);
        //println!("{:?}", colour_code);

        plan.push(DigPlanStep::new(direction, moves, colour_code));
    }
    //let mut position = Position::base();
    let mut area: u32 = 0;

    let max_mins = Position::max_mins(&plan);

    let mut plan_area: Vec<Vec<bool>> = Vec::new();
    for y in max_mins.min_y..max_mins.max_y+1{
        let mut row = Vec::new();
        for x in max_mins.min_x..max_mins.max_x+1{
            row.push(false);
        }
        plan_area.push(row);
    }

    let mut position = Position::new(-max_mins.min_x, -max_mins.min_y);
    plan_area[position.y as usize][position.x as usize] = true;
    for step in &plan{
        for i in 0..step.steps{
            match step.direction{
                Direction::Down => plan_area[position.y as usize + i][position.x as usize] = true,
                Direction::Right => plan_area[position.y as usize ][position.x as usize + i] = true,
                Direction::Left => plan_area[position.y as usize][position.x as usize - i] = true,
                Direction::Up => plan_area[position.y as usize - i][position.x as usize] = true,
            }
        }
        position.move_steps_in_direction(&step.steps, &step.direction);
    }

    let output = print_plan(&plan_area);
    gen::write_output_file_name("lavaduct_lagoon", &output, "skele");

    fill_plan(&mut plan_area);

    println!("{:?}", &max_mins);
    let output = print_plan(&plan_area);

    gen::write_output_from_arg("lavaduct_lagoon", &output);

    println!("{}", count_trues(&plan_area));

}

#[derive(PartialEq, Eq)]
enum FillDirection{
    Above, Below, None
}

fn fill_plan(plan: &mut Vec<Vec<bool>>){
    let mut coords = Vec::new();
    for j in 0..plan.len(){
        //let above = &plan[j-1];
        //let mut row = &mut plan[j];
        //let mut to_fill = Vec::new();
        let mut active = false;
        let mut open = false;
        let mut fill_dir: FillDirection = FillDirection::None;
        for i in 0..plan[j].len(){
            if active{
                if open{
                    if plan[j][i]{
                        let has_above = j >= 1 && plan[j-1][i];
                        let has_below = j + 1 < plan.len() && plan[j+1][i];
                        if has_above && has_below{
                            active = false;
                            open = false;
                        }else if has_below{
                            fill_dir = FillDirection::Above; // opposite for exiting
                            open = false;
                        }
                        else if has_above{
                            fill_dir = FillDirection::Below;
                            open = false;
                        }
                    }else{
                        //plan[j][i] = true;
                        coords.push((i, j));
                    }
                }else{
                    if !plan[j][i]{
                        let has_above = j >= 1 && plan[j-1][i-1];
                        let has_below = j + 1 < plan.len() && plan[j+1][i-1];
                        if fill_dir == FillDirection::Above && has_below{
                            open = true;
                            //plan[j][i] = true;
                            coords.push((i, j));
                        }
                        else if fill_dir == FillDirection::Below && has_above{
                            open = true;
                            //plan[j][i] = true;
                            coords.push((i, j));
                        }else{
                            open = false;
                            active = false;
                        }
                    }
                }
            }else{
                if plan[j][i]{
                    let has_above = j >= 1 && plan[j-1][i];
                    let has_below = j + 1 < plan.len() && plan[j+1][i];
                    if has_above && has_below{
                        active = true;
                        open = true;
                    }else{
                        active = true;
                        if has_above{
                            fill_dir = FillDirection::Above;
                        }else if has_below{
                            fill_dir = FillDirection::Below;
                        }
                    }
                }
            }
            
        }
    }
    for (x,  y) in coords{
        plan[y][x] = true;
    }
}

fn count_trues(plan: &Vec<Vec<bool>>) -> usize{
    let mut count = 0;
    for row in plan{
        for b in row{
            if *b{
                count += 1;
            }
        }
    }
    count
}

fn print_plan(plan: &Vec<Vec<bool>>) -> String{
    let mut s = String::from("");
    for v in plan{
        let mut row = String::from("");
        for b in v{
            match b{
                true => row.push('#'),
                _ => row.push('.')
            }
        }
        s = format!("{}{}\n", s, row);
    }
    print!("{}", &s);
    s
}

#[derive(Debug)]
struct MaxMin{
    max_x: i32,
    min_x: i32,
    max_y: i32,
    min_y: i32
}

#[derive(Debug, Clone, Copy)]
struct Position{
    x: i32,
    y: i32
}

impl Position{
    fn new(x:i32, y:i32) -> Self{
        Self{x, y}
    }
    fn base() -> Self{
        Self{x:0, y:0}
    }
    fn move_steps_in_direction(&mut self, steps: &usize, direction: &Direction){
        match *direction{
            Direction::Right => self.x += *steps as i32,
            Direction::Left => self.x -= *steps as i32,
            Direction::Up => self.y -= *steps as i32,
            Direction::Down => self.y += *steps as i32,
        }
    }
    fn max_mins(steps: &Vec<DigPlanStep>) -> MaxMin{
        let mut max_x = 0; let mut min_x = 0;
        let mut max_y = 0; let mut min_y = 0;
        let mut pos = Position::base();
        for step in steps{
            pos.move_steps_in_direction(&step.steps, &step.direction);
            max_x = cmp::max(max_x, pos.x);
            max_y = cmp::max(max_y, pos.y);
            min_x = cmp::min(min_x, pos.x);
            min_y = cmp::min(min_y, pos.y);
        }

        MaxMin { max_x, min_x, max_y, min_y }
    }
}

#[derive(Debug)]
struct DigPlanStep{
    direction: Direction,
    steps: usize,
    colour: String
}
impl DigPlanStep{
    fn new(direction: Direction, steps: usize, colour_string:&str) -> Self{
        let colour = colour_string.to_owned();
        Self {
            direction, steps, colour
        }
    }
    fn from_hex_code(string:&str) -> Self{
        let hex_steps = usize::from_str_radix(&string[1..6], 16).unwrap();
        let dir_char = string.chars().last().unwrap();
        let direction = DigPlanStep::get_dir_from_char(dir_char);
        Self { direction: direction, steps: hex_steps, colour: "".to_owned() }
    }
    fn get_dir_from_char(c:char) -> Direction{
        match c{
            '0' => Direction::Right,
            '1' => Direction::Down,
            '2' => Direction::Left,
            '3' => Direction::Up,
            _ => panic!("invalid dir_char")
        }
    }

}

#[derive(Clone, Copy, PartialEq, Debug)]
enum Direction{
    Up,
    Left,
    Down,
    Right
}
impl Direction{
    fn from_char(c: &char) -> Direction{
        match c{
            'R' => Direction::Right,
            'D' => Direction::Down,
            'L' => Direction::Left,
            'U' => Direction::Up,
            _ => Direction::Right
        }
    }
    fn opposite(&self) -> Self{
        match self{
            Direction::Right => Direction::Left,
            Direction::Left => Direction::Right,
            Direction::Down => Direction::Up,
            Direction::Up => Direction::Down
        }
    }
    fn clockwise(&self) -> Self{
        match self{
            Direction::Right => Direction::Down,
            Direction::Left => Direction::Up,
            Direction::Down => Direction::Left,
            Direction::Up => Direction::Right
        }
    }
    fn anticlockwise(&self) -> Self{
        match self{
            Direction::Right => Direction::Up,
            Direction::Left => Direction::Down,
            Direction::Down => Direction::Right,
            Direction::Up => Direction::Left
        }
    }
}

fn dig_area_old(plan: &Vec<DigPlanStep>){
    let mut area = 0;
    let mut position = Position::base();
    let mut map: HashMap<i32, (i32, i32)> = HashMap::new();
    for step in plan{
        match step.direction{
            Direction::Left => {
                //area += step.steps as u32;
                if let Some(x) = map.get(&position.y){
                    map.insert(position.y, (x.0 - step.steps as i32, x.1));
                }else{
                    map.insert(position.y, (position.x, position.x));
                }
            },
            Direction::Right => {
                //area += step.steps as u32;
                if let Some(x) = map.get(&position.y){
                    map.insert(position.y, (x.0, x.1 + step.steps as i32));
                }else{
                    map.insert(position.y, (position.x, position.x));
                }
            }
            Direction::Down => {
                for i in 0..step.steps{
                    let k: i32 = position.y + i as i32;
                    if map.contains_key(&k){
                        let last_x = map.remove(&k).unwrap();
                        let mut add;
                        if position.x > last_x.0 {
                            add = ((last_x.1 - position.x).abs() + 1) as u32;
                        }else{
                            add = ((last_x.0 - position.x).abs() + 1) as u32;
                        }
                        println!("{:?}", &add);
                        area += add;
                    }else{
                        map.insert(k, (position.x, position.x));
                    }
                }
                //area += step.steps as u32;
            },
            Direction::Up => {
                for i in 0..step.steps{
                    let k: i32 = position.y - i as i32;
                    if map.contains_key(&k){
                        let last_x = map.remove(&k).unwrap();
                        let mut add;
                        if position.x > last_x.0 {
                            add = ((last_x.1 - position.x).abs() + 1) as u32;
                        }else{
                            add = ((last_x.0 - position.x).abs() + 1) as u32;
                        }
                        println!("{:?}", &add);
                        area += add;
                    }else{
                        map.insert(k, (position.x, position.x));
                    }
                }
            }
            _ => ()
        }
        println!("{:?}", &position);
        position.move_steps_in_direction(&step.steps, &step.direction);
    }
}