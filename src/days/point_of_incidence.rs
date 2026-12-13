
use std::collections::HashMap;

use crate::gen::gen;
use gen::Grid;

#[derive(Debug, Clone, Copy)]
enum PatternElement{
    Ash, Rock
}
impl PatternElement{
    fn other(&self) -> PatternElement{
        match self{
            PatternElement::Ash => PatternElement::Rock,
            PatternElement::Rock => PatternElement::Ash
        }
    }
}

struct PatternGrids{
    collection: Vec<PatternGrid>
}

impl PatternGrids{
    fn new() -> PatternGrids{
        PatternGrids { collection: Vec::new() }
    }
    fn add_grid(&mut self, grid:PatternGrid) -> (){
        self.collection.push(grid);
    }
    fn calculate(&self) -> u32{
        let mut value = 0;
        for grid in &self.collection{
            value += grid.get_reflection_value();
        }
        value
    }
    fn calculate_impurity(&self) -> u32{
        let mut value = 0;
        for grid in &self.collection{
            value += grid.get_impurity_reflection_value();
        }
        value
    }
}

struct PatternGrid{
    grid: Grid<PatternElement>
}

#[derive(Debug, Clone, PartialEq)]
enum ReflectionDirection{
    Horizontal, Vertical
}
#[derive(Debug)]
struct Reflection{
    line:usize,
    direction: ReflectionDirection
}

impl PatternGrid{
    fn new() -> PatternGrid{
        PatternGrid{
            grid: Grid::new()
        }
    }
    fn add_row(&mut self, v:Vec<PatternElement>){
        self.grid.add_row(v);
    }
    fn check_mirror(data: &Vec<Vec<&PatternElement>>, direction:ReflectionDirection) -> Option<Reflection>{
        let mut hash_map = HashMap::<String, usize>::new();
        let mut row_ids: Vec<usize> = Vec::new();
        let current: Option<usize> = None;
        let mut possible_mirrors: Vec<(usize, usize)> = Vec::new();
        for y in 0..data.len(){
            let hash = PatternGrid::hash_row(&data[y]);
            let mut id = hash_map.len();
            if hash_map.contains_key(&hash){
                id = *hash_map.get(&hash).unwrap();
                possible_mirrors.push((y, 1));
            }else{
                hash_map.insert(hash, hash_map.len());
            }
            row_ids.push(id);



            let mut next_mirrors = Vec::new();
            while possible_mirrors.len() > 0{
                let current = possible_mirrors.pop().unwrap();
                if current.1 <= current.0{
                    if row_ids[current.0-current.1] == id{
                        next_mirrors.push((current.0, current.1+1));
                    }
                }else{
                    next_mirrors.push((current.0, current.1+1));
                }
            }
            possible_mirrors = next_mirrors;

        }
        if let Some((line_id, _)) = possible_mirrors.last(){
            return Some(Reflection{
                line: *line_id,
                direction: direction,
            });
        }
        None
    }
    fn check_horizontal(&self) -> Option<Reflection>{
        PatternGrid::check_mirror(&self.grid.row_vec(), ReflectionDirection::Horizontal)
    }
    fn check_vertical(&self) -> Option<Reflection>{
        PatternGrid::check_mirror(&self.grid.col_vec(), ReflectionDirection::Vertical)
    }
    fn impurity_check(data: &Vec<Vec<&PatternElement>>, direction:ReflectionDirection, original_reflection:&Reflection) -> Option<Reflection>{
        let mut hash_map = HashMap::<String, usize>::new();
        let mut row_ids = Vec::new();
        for y in 0..data.len(){
            let hash = PatternGrid::hash_row(&data[y]);

            let mut id = hash_map.len();
            if hash_map.contains_key(&hash){
                id = *hash_map.get(&hash).unwrap();
            }else{
                hash_map.insert(hash, hash_map.len());
            }
            row_ids.push(id);
        }
        //print!("{:?}", row_ids);
        for y in 0..data.len(){
            let row = &data[y];
            let mut owned_row = raw_copy_vec_refs(row);
            let prev_id = row_ids[y].clone();
            for x in 0..row.len(){
                //let hash = PatternGrid::hash_row(&data[y]);
                owned_row[x] = owned_row[x].other();
                let hash = PatternGrid::hash_row_owned(&owned_row);
                if hash_map.contains_key(&hash){
                    row_ids[y] = hash_map.get(&hash).unwrap().clone();
                    if let Some(reflection) = PatternGrid::check_mirror_ids(&row_ids, &direction, original_reflection){
                        return Some(reflection);
                    }
                    row_ids[y] = prev_id;
                }
                owned_row[x] = owned_row[x].other();
            }
        }

        None
    }
    fn find_impurity_reflection(&self) -> Option<Reflection>{
        let original_reflection = self.find_reflection();
        if let Some(ori_ref) = original_reflection{
            if let Some(reflection) = PatternGrid::impurity_check(
                &self.grid.row_vec(), 
                ReflectionDirection::Horizontal, &ori_ref){
                return Some(reflection);
            }else if let Some(reflection) = PatternGrid::impurity_check(
                &self.grid.col_vec(), 
                ReflectionDirection::Vertical, &ori_ref){
                return Some(reflection);
            }
        }
        None
    }
    fn find_reflection(&self) -> Option<Reflection>{
        if let Some(reflection) = self.check_horizontal(){
            return Some(reflection);
        }else if let Some(reflection) = self.check_vertical(){
            return Some(reflection);
        }
        None
    }
    fn check_mirror_ids(data: &Vec<usize>, direction: &ReflectionDirection, original_reflection:&Reflection) -> Option<Reflection>{
        println!("{:?}", &data);
        let mut possible_mirrors: Vec<(usize, usize)> = Vec::new();
        for i in 1..data.len(){
            let mut next_mirrors = Vec::new();
            let id = data[i];
            if original_reflection.line == i && original_reflection.direction == *direction{
                continue;
            }
            possible_mirrors.push((i, 1));
            while possible_mirrors.len() > 0{
                let current = possible_mirrors.pop().unwrap();
                if current.1 <= current.0{
                    if data[current.0-current.1] == id{
                        next_mirrors.push((current.0, current.1+1));
                    }
                }else{
                    next_mirrors.push((current.0, current.1+1));
                }
            }
            possible_mirrors = next_mirrors;
        }
        if let Some((line_id, _)) = possible_mirrors.last(){
            return Some(Reflection{
                line: *line_id,
                direction: direction.clone(),
            });
        }
        None
    }
    fn hash_row(v: &Vec<&PatternElement>) -> String{
        let mut hash = String::new();
        for pe in v{
            match pe{
                PatternElement::Ash => hash.push('.'),
                PatternElement::Rock => hash.push('#')
            }
        }
        hash
    }
    fn hash_row_owned(v: &Vec<PatternElement>) -> String{
        let mut hash = String::new();
        for pe in v{
            match pe{
                PatternElement::Ash => hash.push('.'),
                PatternElement::Rock => hash.push('#')
            }
        }
        hash
    }
    fn get_reflection_value(&self) -> u32{
        if let Some(reflection) = &self.find_reflection(){
            println!("{:?}", &reflection);
            match reflection.direction{
                ReflectionDirection::Horizontal => return 100*reflection.line as u32,
                ReflectionDirection::Vertical => return reflection.line as u32
            };
        }
        0
    }
    fn get_impurity_reflection_value(&self) -> u32{
        if let Some(reflection) = &self.find_impurity_reflection(){
            println!("{:?}", &reflection);
            match reflection.direction{
                ReflectionDirection::Horizontal => return 100*reflection.line as u32,
                ReflectionDirection::Vertical => return reflection.line as u32
            };
        }
        0
    }
}

fn parse_line(s:&str) -> Vec<PatternElement>{
    let mut v = Vec::new();
    for c in s.chars(){
        match c{
            '#' => v.push(PatternElement::Rock),
            '.' => v.push(PatternElement::Ash),
            _ => panic!("Invalid Input")
        }
    }
    v
}

pub fn run(){
    part_2();
}

fn part_1(){
    let contents = gen::get_from_arg("point_of_incidence").expect("no input");
    let lines = contents.split('\n');
    let mut grids = PatternGrids::new();
    let mut grid = PatternGrid::new();
    for l in lines{
        let trimmed_line = l.trim();
        match trimmed_line{
            "" => {
                grids.add_grid(grid);
                grid = PatternGrid::new();
            },
            _ => {
                let pattern_row = parse_line(trimmed_line);
                grid.add_row(pattern_row);
            }
        }
    }
    grids.add_grid(grid);

    let value = grids.calculate();

    println!("{}", value);
}


fn part_2(){
    let contents = gen::get_from_arg("point_of_incidence").expect("no input");
    let lines = contents.split('\n');
    let mut grids = PatternGrids::new();
    let mut grid = PatternGrid::new();
    for l in lines{
        let trimmed_line = l.trim();
        match trimmed_line{
            "" => {
                grids.add_grid(grid);
                grid = PatternGrid::new();
            },
            _ => {
                let pattern_row = parse_line(trimmed_line);
                grid.add_row(pattern_row);
            }
        }
    }
    grids.add_grid(grid);

    let value = grids.calculate_impurity();

    println!("{}", value);

}

fn raw_copy_vec_refs<T>(v:&Vec<&T>) -> Vec<T> 
where 
T:Copy,{
    let mut new_v = Vec::new();
    for item in v{
        let i = *item;
        new_v.push(i.clone());
    }
    new_v
}