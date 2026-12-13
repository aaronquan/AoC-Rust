use crate::gen::gen;



pub fn run(){
    let input = gen::get_from_arg("cosmic_expansion").unwrap();
    //part_1(&input);
    part_2(&input);
}

pub fn part_1(input:&String){
    let mut gal_field = GalaxyField::new();
    for line in input.lines(){
        gal_field.add_line(line);
    }
    println!("{}", gal_field.as_string());
    gal_field.expand();
    println!("{}", gal_field.as_string());

    println!("{}", gal_field.find_steps_between_all_galaxies());
}

pub fn part_2(input:&String){
    let mut meg = MegaExpandGalaxy::new();
    meg.from_input(input);
    meg.find_expands();
    println!("{}", meg.find_expand_steps(1000000));
}

struct MegaExpandGalaxy{
    galaxies: Vec<ExpandGalaxy>,
    original_field: Vec<Vec<FieldSpace>>,
    expanded: bool
}
impl MegaExpandGalaxy{
    fn new() -> Self{
        Self { galaxies: Vec::new(), original_field: Vec::new(), expanded: false }
    }
    fn from_input(&mut self, input:&String){
        let mut y = 0;
        for line in input.lines(){
            let cs:Vec<char> = line.chars().collect();
            let mut field_row = Vec::new();
            for x in 0..cs.len(){
                match &cs[x]{
                    '#' => {
                        self.galaxies.push(ExpandGalaxy::new(x, y));
                        field_row.push(FieldSpace::Galaxy(y+1));
                    },
                    '.' => field_row.push(FieldSpace::Space),
                    _ => ()
                }
            }
            self.original_field.push(field_row);
            y += 1;
        }
    }
    fn find_expand_steps(&self, multi:usize) -> usize{
        let mut steps = 0;
        for i in 0..self.galaxies.len(){
            for j in i..self.galaxies.len(){
                steps += self.galaxies[j].n_steps(&self.galaxies[i], multi);
            }   
        }
        steps
    }
    fn find_expands(&mut self){
        if !self.expanded{
            self.expanded = true;
            self.find_expands_vertical();
            self.find_expands_horizontal();
        }
       println!("{:?}", self.galaxies);
    }
    fn find_expands_horizontal(&mut self){
        if self.original_field.len() == 0 { return; }
        for x in 0..self.original_field[0].len(){
            let mut has_galaxy = false;
            for y in 0..self.original_field.len(){
                match self.original_field[y][x]{
                    FieldSpace::Galaxy(_) => {
                        has_galaxy = true;
                        break;
                    },
                    _ => ()
                }
            }
            if !has_galaxy{
                for galaxy in &mut self.galaxies{
                    galaxy.expand_x(x);
                }
            }
        }
    }
    fn find_expands_vertical(&mut self){
        if self.original_field.len() == 0 { return; }
        for y in 0..self.original_field.len(){
            let mut has_galaxy = false;
            for x in 0..self.original_field[y].len(){
                match self.original_field[y][x]{
                    FieldSpace::Galaxy(_) => {
                        has_galaxy = true;
                        break;
                    },
                    _ => ()
                }
            }
            if !has_galaxy{
                for galaxy in &mut self.galaxies{
                    galaxy.expand_y(y);
                }
            }
        }
    }
}
#[derive(Debug)]
struct ExpandGalaxy{
    x: usize,
    y: usize,
    x_expands: usize,
    y_expands: usize  
}
impl ExpandGalaxy{
    fn new(x:usize, y:usize) -> Self{
        Self {x, y, x_expands: 0, y_expands: 0}
    }
    fn expand_x(&mut self, x:usize){
        if self.x > x{
            self.x_expands += 1;
        }
    }
    fn expand_y(&mut self, y:usize){
        if self.y > y{
            self.y_expands += 1;
        }
    }
    fn get_x(&self, multi:usize) -> usize{
        self.x + (self.x_expands * (multi - 1))
    }
    fn get_y(&self, multi:usize) -> usize{
        self.y + (self.y_expands * (multi - 1))
    }
    fn n_steps(&self, gal:&ExpandGalaxy, multi:usize) -> usize{
        self.get_x(multi).abs_diff(gal.get_x(multi)) + self.get_y(multi).abs_diff(gal.get_y(multi))
    }
}
struct Galaxy{
    x: usize,
    y: usize
}
impl Galaxy{
    fn new(x:usize, y:usize) -> Self{
        Self {x, y}
    }
    fn n_steps(&self, gal:&Galaxy) -> usize{
        self.x.abs_diff(gal.x) + self.y.abs_diff(gal.y)
    }
}

#[derive(Debug, PartialEq, Eq, Clone, Copy)]
enum FieldSpace{
    Space,
    Galaxy(usize)
}
impl FieldSpace{
    fn from_char(c: char, id: usize) -> Option<Self>{
        match c{
            '#' => Some(FieldSpace::Galaxy(id)),
            '.' => Some(FieldSpace::Space),
            _ => None
        }
    }
    fn to_char(&self) -> char{
        match self{
            FieldSpace::Galaxy(_) => '#',
            FieldSpace::Space => '.',
        } 
    }
}

#[derive(Debug)]
struct GalaxyField{
    space: Vec<Vec<FieldSpace>>,
    current_galaxy_id: usize
}

impl GalaxyField{
    fn new() ->Self{
        return Self{space: Vec::new(), current_galaxy_id: 1}
    }
    fn add_line(&mut self, line:&str){
        let mut row = Vec::new();
        for c in line.chars(){
            if let Some(space) = FieldSpace::from_char(c, self.current_galaxy_id){
                row.push(space);
            }
        }
        self.space.push(row);
    }
    fn collect_galaxies(&self) -> Vec<Galaxy>{
        if self.space.len() == 0 { return Vec::new()};
        let mut galaxies = Vec::new();
        for y in 0..self.space.len(){
            for x in 0..self.space[y].len(){
                match self.space[y][x]{
                    FieldSpace::Galaxy(_) => galaxies.push(Galaxy::new(x, y)),
                    _ => ()
                }
            }
        }
        galaxies
    }
    fn find_steps_between_all_galaxies(&self) -> usize{
        let mut steps = 0;
        let galaxies = self.collect_galaxies();
        for i in 0..galaxies.len(){
            for j in i..galaxies.len(){
                steps += galaxies[i].n_steps(&galaxies[j]);
            }   
        }
        steps
    }
    fn expand_horizontal(&mut self){
        if self.space.len() == 0 { return; }
        let mut line_nums = Vec::new();
        for x in 0..self.space[0].len(){
            let mut has_galaxy = false;
            for y in 0..self.space.len(){
                match self.space[y][x]{
                    FieldSpace::Galaxy(_) => {
                        has_galaxy = true;
                        break;
                    },
                    _ => ()
                }
            }
            if !has_galaxy{
                line_nums.push(x);
            }
        }
        for n in line_nums.into_iter().rev(){
            for row in &mut self.space{
                row.insert(n, FieldSpace::Space);
            }
        }
    }
    fn expand_vertical(&mut self){
        if self.space.len() == 0 { return; }
        let mut line_nums = Vec::new();
        for y in 0..self.space.len(){
            let mut has_galaxy = false;
            for x in 0..self.space[y].len(){
                match self.space[y][x]{
                    FieldSpace::Galaxy(_) => {
                        has_galaxy = true;
                        break;
                    },
                    _ => ()
                }
            }
            if !has_galaxy{
                line_nums.push(y);
            }
        }
        for n in line_nums.into_iter().rev(){
            let new_line = vec![FieldSpace::Space; self.space[0].len()];
            self.space.insert(n, new_line);
        }
    }
    fn expand(&mut self){
        self.expand_horizontal();
        self.expand_vertical();
    }
    fn as_string(&self) -> String{
        let mut strings = Vec::new();
        for row in &self.space{
            let mut row_str = "".to_owned();
            for field in row{
                row_str.push(field.to_char());
            }
            strings.push(row_str);
        }
        strings.join("\n").to_owned()
    }
}