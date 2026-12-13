//use std::thread::current;

use crate::gen::gen;

pub fn run(){
    let contents = gen::get_from_arg("the_floor_wb_lava");
    if let Some(c) = contents{
        part_2(&c);
    }else{
        println!("{}", "no file");
    }
}

fn _part_1(content: &str){
    let mut contraption = Contraption::from_input(content);
    contraption.generate_light_map(3, 0, Direction::Down);
    contraption._print_light_map_adv();
    contraption._print_light_map();
    let count = contraption.count_energised();
    println!("{}", count);
}

fn part_2(content: &str){
    let mut max_lights = 0;
    let contraption = Contraption::from_input(content);
    for i in 0..contraption.width{
        let mut c = Contraption::from_input(content);
        c.generate_light_map(i, 0, Direction::Down);
        let count = c.count_energised();
        if count > max_lights{
            max_lights = count;
        }
    }
    for i in 0..contraption.width{
        let mut c = Contraption::from_input(content);
        c.generate_light_map(i, c.height-1, Direction::Up);
        let count = c.count_energised();
        if count > max_lights{
            max_lights = count;
        }
    }
    for i in 0..contraption.height{
        let mut c = Contraption::from_input(content);
        c.generate_light_map(0, i, Direction::Right);
        let count = c.count_energised();
        if count > max_lights{
            max_lights = count;
        }
    }
    for i in 0..contraption.height{
        let mut c = Contraption::from_input(content);
        c.generate_light_map(c.width-1, i, Direction::Left);
        let count = c.count_energised();
        if count > max_lights{
            max_lights = count;
        }
    }
    println!("{}", max_lights);
}

#[derive(Debug)]
enum ContraptionSpace{
    Empty,
    Mirror1, // /
    Mirror2, // \
    BeamVert,
    BeamHori
}


struct Contraption{
    spaces: Vec<Vec<ContraptionSpace>>,
    light_map: Vec<Vec<LightSpace>>,
    width: usize,
    height: usize
}

#[derive(Clone, Debug)]
enum LightSpace{
    Energized(Vec<Direction>), // light going left, up, right, and down
    Not
}
//impl Copy for LightSpace{
    //fn copy(&self)
//}

impl Contraption{
    fn from_input(input:&str) -> Contraption{
        let mut light_map: Vec<Vec<LightSpace>> = Vec::new();
        let mut spaces: Vec<Vec<ContraptionSpace>> = Vec::new();
        let mut current_row: Vec<ContraptionSpace> = Vec::new();
        for c in input.chars(){
            match c{
                '.' => current_row.push(ContraptionSpace::Empty),
                '/' => current_row.push(ContraptionSpace::Mirror1),
                '\\' => current_row.push(ContraptionSpace::Mirror2),
                '|' => current_row.push(ContraptionSpace::BeamVert),
                '-' => current_row.push(ContraptionSpace::BeamHori),
                '\n' => {
                    light_map.push(vec![LightSpace::Not; current_row.len()]);
                    spaces.push(current_row);
                    current_row = Vec::new();
                }
                _ => (),
            }
        }
        light_map.push(vec![LightSpace::Not; current_row.len()]);
        let width = current_row.len();
        spaces.push(current_row);
        let height = light_map.len();
        Contraption {
            spaces: spaces,
            light_map: light_map,
            width: width,
            height: height
        }
    }

    fn generate_light_map(&mut self, ix: usize, iy: usize, dir: Direction){
        let mut light_sources:Vec<LightSource> = Vec::new();
        light_sources.push(LightSource{
            direction: dir,
            x: ix, y: iy
        });
        while light_sources.len() > 0{
            let ls = light_sources.pop().unwrap();
            match &self.light_map[ls.y][ls.x]{
                LightSpace::Not => self.light_map[ls.y][ls.x] = LightSpace::Energized(vec![ls.direction]),
                LightSpace::Energized(v) => {
                    //v.push(ls.direction);
                    let mut new_v = v.clone();
                    new_v.push(ls.direction);
                    self.light_map[ls.y][ls.x] = LightSpace::Energized(new_v);
                }
            }
            //self.light_map[ls.y][ls.x] = LightSpace::Energized(vec!([]));
            let new_sources = ls.next_sources(&self.spaces[ls.y][ls.x]);
            for ns in new_sources{
                if let Some(new_light) = self.get_light_safe(ns.x, ns.y){
                    if let LightSpace::Not = new_light{
                        light_sources.push(ns);
                    }
                    else if let LightSpace::Energized(v) = new_light{
                        if !v.contains(&ns.direction){
                            light_sources.push(ns);
                        }
                    }
                }
            }
        }
        //let mut light_spaces: Vec<Vec<LightSpace>> = Vec::with_capacity(self.spaces.len());
        
    }

    fn get_light_safe(&self, x:usize, y:usize) -> Option<&LightSpace>{
        let get_y = self.light_map.get(y);
        if let Some(v) = get_y{
            return v.get(x);
        }
        return None;
    }

    fn _print_light_map(&self){
        let mut str:String = String::from("");
        for row in &self.light_map{
            for space in row{
                match space{
                    LightSpace::Not => str.push('.'),
                    LightSpace::Energized(_) => {
                        str.push('#');
                        //if *v > 1 {
                        //    str.push('#');
                        //}else{
                        //    str.push(char::from_digit(*v, 10).unwrap());
                        //}
                    }
                }
            }
            str.push('\n');
        }
        println!("{}", str);
    }

    fn _print_light_map_adv(&self){
        let mut str:String = String::from("");
        for y in 0..self.light_map.len(){
            for x in 0..self.light_map[y].len(){
                match &self.spaces[y][x]{
                    ContraptionSpace::BeamHori => str.push('-'),
                    ContraptionSpace::BeamVert => str.push('|'),
                    ContraptionSpace::Mirror1 => str.push('/'),
                    ContraptionSpace::Mirror2 => str.push('\\'),
                    ContraptionSpace::Empty => {
                        match &self.light_map[y][x]{
                            LightSpace::Energized(v) => {
                                if v.len() > 1{
                                    str.push(char::from_digit(v.len().try_into().unwrap(), 10).unwrap());
                                }else{
                                    match &v[0]{
                                        Direction::Down => str.push('v'),
                                        Direction::Up => str.push('^'),
                                        Direction::Left => str.push('<'),
                                        Direction::Right => str.push('>'),
                                    }
                                }
                            },
                            LightSpace::Not => str.push('.')
                        }
                    }
                }
                /* 
                match &self.light_map[y][x]{
                    LightSpace::Not => {
                        match &self.spaces[y][x]{
                            ContraptionSpace::BeamHori => str.push('-'),
                            ContraptionSpace::BeamVert => str.push('|'),
                            ContraptionSpace::Mirror1 => str.push('/'),
                            ContraptionSpace::Mirror2 => str.push('\\'),
                            ContraptionSpace::Empty => str.push('.')
                        }
                    },
                    LightSpace::Energized(v) => {
                        if(v.len() > 1){
                            str.push(char::from_digit(v.len().try_into().unwrap(), 10).unwrap());
                        }else{
                            match &v[0]{
                                Direction::Down => str.push('v'),
                                Direction::Up => str.push('^'),
                                Direction::Left => str.push('<'),
                                Direction::Right => str.push('>'),
                            }
                        }
                        //if *v > 1 {
                        //    str.push('#');
                        //}else{
                        //    str.push(char::from_digit(*v, 10).unwrap());
                        //}
                    }
                }
                */
            }
            str.push('\n');
        }
        println!("{}", str);
    }

    fn count_energised(&self) -> u32{
        let mut i = 0;
        for row in &self.light_map{
            for space in row{
                match space{
                    LightSpace::Not => (),
                    LightSpace::Energized(_) => i += 1
                }
            }
        }
        i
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
    fn mirror2(&self) -> Direction{
        match self{
            Direction::Up => Direction::Left,
            Direction::Left => Direction::Up,
            Direction::Down => Direction::Right,
            Direction::Right => Direction::Down
        }
    }
    fn mirror1(&self) -> Direction{
        match self{
            Direction::Up => Direction::Right,
            Direction::Left => Direction::Down,
            Direction::Down => Direction::Left,
            Direction::Right => Direction::Up
        }
    }
    fn next_usize(&self, x:usize, y:usize) -> Option<(usize, usize)>{
        match self{
            Direction::Up => if y > 0 { Some((x, y-1))} else {None},
            Direction::Left => if x > 0 { Some((x-1, y))} else {None},
            Direction::Down => Some((x, y+1)),
            Direction::Right => Some((x+1, y))
        }
    }
}
#[derive(Debug)]
struct LightSource{
    direction: Direction,
    x: usize,
    y: usize
}

impl LightSource{
    fn next_sources(&self, cs:&ContraptionSpace) -> Vec<LightSource>{
        let mut new_lights:Vec<LightSource> = Vec::new();
        match cs{
            ContraptionSpace::Empty => {
                if let Some((x, y)) = self.direction.next_usize(self.x, self.y){
                    new_lights.push(LightSource{
                        direction: self.direction, x:x, y:y
                    })
                }
            },
            ContraptionSpace::BeamVert => {
                match &self.direction{
                    Direction::Left | Direction::Right => {
                        if let Some((x, y)) = Direction::Up.next_usize(self.x, self.y){
                            new_lights.push(LightSource{
                                direction: Direction::Up, x:x, y:y
                            })
                        }
                        if let Some((x, y)) = Direction::Down.next_usize(self.x, self.y){
                            new_lights.push(LightSource{
                                direction: Direction::Down, x:x, y:y
                            })
                        }
                    }
                    _ => {
                        if let Some(ls) = self.pass_empty_space(){
                            new_lights.push(ls);
                        }
                    }
                }
            },
            ContraptionSpace::BeamHori => {
                match &self.direction{
                    Direction::Up | Direction::Down => {
                        if let Some((x, y)) = Direction::Left.next_usize(self.x, self.y){
                            new_lights.push(LightSource{
                                direction: Direction::Left, x:x, y:y
                            })
                        }
                        if let Some((x, y)) = Direction::Right.next_usize(self.x, self.y){
                            new_lights.push(LightSource{
                                direction: Direction::Right, x:x, y:y
                            })
                        }
                    }
                    _ => {
                        if let Some(ls) = self.pass_empty_space(){
                            new_lights.push(ls);
                        }
                    }
                }
            },
            ContraptionSpace::Mirror1 => {
                let new_direction = self.direction.mirror1();
                if let Some(ls) = self.next_source_from_direction(&new_direction){
                    new_lights.push(ls);
                }
            },
            ContraptionSpace::Mirror2 => {
                let new_direction = self.direction.mirror2();
                if let Some(ls) = self.next_source_from_direction(&new_direction){
                    new_lights.push(ls);
                }
            },
            //_ => unreachable!()
        }
        new_lights
    }
    fn next_source_from_direction(&self, dir:&Direction) -> Option<LightSource>{
        if let Some((x, y)) = dir.next_usize(self.x, self.y){
            return Some(LightSource{
                direction: dir.clone(), x:x, y:y
            });
        }
        None
    }
    fn pass_empty_space(&self) -> Option<LightSource>{
        self.next_source_from_direction(&self.direction)
    }
}