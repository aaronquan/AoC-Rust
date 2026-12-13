use std::cmp;
use crate::gen::gen;

pub fn run(){
    let input = gen::get_from_arg("pipe_maze").unwrap();
    //part_1(&input);
    part_2(&input);
}
fn part_1(input:&String){
    let mut maze = PipeMaze::new();
    maze.parse_maze_string(input);
    println!("{}", maze.maze_as_string());
    let steps = maze.max_steps() / 2;
    println!("{}", steps);
}

fn part_2(input:&String){
    let mut maze = PipeMaze::new();
    maze.parse_maze_string(input);
    //
    let looped = maze.looped_count();
    println!("{}", looped);
}

#[derive(Debug)]
struct Position{
    x: usize,
    y: usize
}
impl Position{
    fn next_position_given_direction(&self, dir:&Direction, width:usize, height:usize) -> Option<Position>{
        match dir{
            Direction::Down => {
                if self.y + 1 < height{
                    Some(Position{x:self.x, y:self.y+1})
                }else{
                    None
                }
            },
            Direction::Left => {
                if self.x >= 1{
                    Some(Position{x:self.x-1, y:self.y})
                }else{
                    None
                }
            },
            Direction::Right => {
                if self.x + 1 < width{
                    Some(Position{x:self.x+1, y:self.y})
                }else{
                    None
                }
            }
            Direction::Up => {
                if self.y >= 1{
                    Some(Position{x: self.x, y:self.y-1})
                }else{
                    None
                }
            }
            _ => None
        }
    }
    fn adjacents(&self, width:usize, height:usize) -> Vec<Position>{
        let mut adjacents = Vec::new();
        if self.y + 1 < height{
            adjacents.push(Position{x:self.x, y:self.y+1});
        }
        if self.x + 1 < width{
            adjacents.push(Position{x:self.x+1, y:self.y});
        }
        if self.x >= 1{
            adjacents.push(Position{x:self.x-1, y:self.y});
        }
        if self.y >= 1{
            adjacents.push(Position{x: self.x, y:self.y-1});
        }
        adjacents
    }
}

#[derive(Debug, Clone)]
enum Direction{
    Left, Right, Up, Down
}
impl Direction{
    fn next(){

    }
}
enum Pipe{
    Start, Vertical, Horizontal, NorthEastBend, NorthWestBend,
    SouthWestBend, SouthEastBend, Ground
}
impl Pipe{
    fn from_char(c: char) -> Option<Self>{
        match c{
            'S' => Some(Pipe::Start),
            '|' => Some(Pipe::Vertical),
            '-' => Some(Pipe::Horizontal),
            'L' => Some(Pipe::NorthEastBend),
            'J' => Some(Pipe::NorthWestBend),
            '7' => Some(Pipe::SouthWestBend),
            'F' => Some(Pipe::SouthEastBend),
            '.' => Some(Pipe::Ground),
            _ => None
        }
    }
    fn as_char(&self) -> char{
        match &self{
            Pipe::Start => 'S',
            Pipe::Vertical => '|',
            Pipe::Horizontal => '-',
            Pipe::NorthEastBend => 'L',
            Pipe::NorthWestBend => 'J',
            Pipe::SouthEastBend => 'F',
            Pipe::SouthWestBend => '7',
            Pipe::Ground => '.'
        }
    }
    fn next_direction(&self, direction:&Direction) -> Option<Direction>{
        match self{
            Pipe::Vertical => {
                match direction{
                    Direction::Down => Some(Direction::Down),
                    Direction::Up => Some(Direction::Up),
                    _ => None
                }
            },
            Pipe::Horizontal => {
                match direction{
                    Direction::Left => Some(Direction::Left),
                    Direction::Right => Some(Direction::Right),
                    _ => None
                }
            },
            Pipe::NorthEastBend => {
                match direction{
                    Direction::Down => Some(Direction::Right),
                    Direction::Left => Some(Direction::Up),
                    _ => None
                }
            },
            Pipe::NorthWestBend => {
                match direction{
                    Direction::Down => Some(Direction::Left),
                    Direction::Right => Some(Direction::Up),
                    _ => None
                }
            },
            Pipe::SouthEastBend => {
                match direction{
                    Direction::Up => Some(Direction::Right),
                    Direction::Left => Some(Direction::Down),
                    _ => None
                }
            },
            Pipe::SouthWestBend => {
                match direction{
                    Direction::Up => Some(Direction::Left),
                    Direction::Right => Some(Direction::Down),
                    _ => None
                }
            }
            _ => None
        }
    }
    fn can_move(&self, direction:&Direction) -> bool{
        match self{
            Pipe::Start => false,
            Pipe::Vertical => {
                match direction{
                    Direction::Up | Direction::Down => true,
                    _ => false
                }
            },
            Pipe::Horizontal => {
                match direction{
                    Direction::Left | Direction::Right => true,
                    _ => false
                }
            },
            Pipe::NorthEastBend => {
                match direction{
                    Direction::Right | Direction::Up => true,
                    _ => false
                }
            },
            Pipe::NorthWestBend => {
                match direction{
                    Direction::Left | Direction::Up => true,
                    _ => false
                }
            }
            _ => false
        }
    }
    fn from_directions(out_dir:&Direction, in_dir:&Direction) -> Option<Self>{
        match out_dir {
            Direction::Down => {
                match in_dir {
                    Direction::Up => Some(Pipe::Vertical),
                    Direction::Left => Some(Pipe::SouthEastBend),
                    Direction::Right => Some(Pipe::SouthWestBend),
                    _ => None
                }
            },
            Direction::Up => {
                match in_dir {
                    Direction::Down => Some(Pipe::Vertical),
                    Direction::Left => Some(Pipe::NorthEastBend),
                    Direction::Right => Some(Pipe::NorthWestBend),
                    _ => None
                }
            },
            Direction::Right => {
                match in_dir {
                    Direction::Left => Some(Pipe::Horizontal),
                    Direction::Down => Some(Pipe::NorthEastBend),
                    Direction::Up => Some(Pipe::SouthEastBend),
                    _ => None
                }
            }
            Direction::Left => {
                match in_dir {
                    Direction::Right => Some(Pipe::Horizontal),
                    Direction::Down => Some(Pipe::NorthWestBend),
                    Direction::Up => Some(Pipe::SouthWestBend),
                    _ => None
                }
            }
            _ => None
        }
    }
}

struct PipeMaze{
    width: usize,
    height: usize,
    maze: Vec<Vec<Pipe>>,
    start:Position
}
impl PipeMaze{
    fn new() -> Self{
        Self { maze: Vec::new(), width: 0, height: 0, start: Position{x:0, y:0}}
    }
    fn parse_maze_string(&mut self, s:&String){
        let lines:Vec<&str> = s.lines().collect();

        for y in 0..lines.len(){
            let line = lines[y];
            let mut maze_row = Vec::new();
            let chars: Vec<char> = line.chars().collect();
            for x in 0..chars.len(){
                let c = chars[x];
                if let Some(pipe) = Pipe::from_char(c){
                    match pipe{
                        Pipe::Start => self.start = Position{x, y},
                        _ => ()
                    }
                    maze_row.push(pipe);
                }
            }
            self.width = cmp::max(maze_row.len(), self.width);
            self.height += 1;
            self.maze.push(maze_row);
        }
    }
    fn maze_as_string(&self) -> String{
        let mut lines = Vec::new();
        for row in &self.maze{
            let mut line = "".to_owned();
            for pipe in row{
                line.push(pipe.as_char());
            }
            lines.push(line);
        }
        lines.join("\n")
    }
    fn max_steps(&self) -> usize{
        let mut steps = 0;
        let directions = vec![Direction::Left, Direction::Up, Direction::Down, Direction::Right];
        for dir in directions{
            let mut current_steps = 0;
            let mut position = Position{x:self.start.x, y: self.start.y};
            let mut direction = dir;
            let mut found = false;
            while let Some(next_pos) = position.next_position_given_direction(&direction, self.width, self.height){
                //println!("{:?}", position);
                if next_pos.x == self.start.x && next_pos.y == self.start.y{
                    //println!("looped");
                    found = true;
                    break;
                }
                position = next_pos;
                if let Some(d) = self.maze[position.y][position.x].next_direction(&direction){
                    
                    direction = d;
                }else{
                    break;
                }
                current_steps += 1;
            }
            if found {
                steps = current_steps;
                break;
            }
        }
        steps + 1
    }

    fn looped_count(&mut self) -> usize{
        let mut steps = 0;
        let directions = vec![Direction::Left, Direction::Up, Direction::Down, Direction::Right];
        let mut has_pipe_grid: Vec<Vec<bool>> = vec![vec![false; self.width]; self.height];
        let mut first_direction;
        for dir in directions{
            first_direction = dir.clone();
            let mut current_steps = 0;
            let mut position = Position{x:self.start.x, y: self.start.y};
            let mut direction = dir;
            let mut found = false;
            let mut positions = Vec::new();
            positions.push(Position{x:self.start.x, y: self.start.y});
            while let Some(next_pos) = position.next_position_given_direction(&direction, self.width, self.height){
                //println!("{:?}", position);
                positions.push(Position{x: next_pos.x, y: next_pos.y});
                if next_pos.x == self.start.x && next_pos.y == self.start.y{
                    //println!("looped");
                    found = true;
                    break;
                }
                position = next_pos;
                if let Some(d) = self.maze[position.y][position.x].next_direction(&direction){
                    direction = d;
                }else{
                    break;
                }
                current_steps += 1;
            }
            if found {
                for pos in positions{
                    has_pipe_grid[pos.y][pos.x] = true;
                    //self.maze[pos.y][]
                }
                println!("{:?}", &first_direction);
                println!("{:?}", &direction);
                self.maze[self.start.y][self.start.x] = Pipe::from_directions(&first_direction, &direction).unwrap();
                //println!("{:?}", Pipe::from_directions(&first_direction, &direction).unwrap().as_char());
                println!("{}", self.maze_as_string());
                steps = current_steps;
                break;
            }

        }
        // remove scrap pipes
        for y in 0..self.height{
            for x in 0..self.width{
                if !has_pipe_grid[y][x]{
                    self.maze[y][x] = Pipe::Ground;
                }
            }
        }
        println!();
        println!("{}", self.maze_as_string());
        let mut looped = 0;
        for y in 0..self.height{
            let mut wraps = 0;
            let mut last_bend: Option<Pipe> = None;
            for x in 0..self.width{
                if !has_pipe_grid[y][x]{
                    if wraps % 2 == 1{
                        looped += 1;
                    }
                }
                match self.maze[y][x]{
                    Pipe::Vertical => wraps += 1,
                    Pipe::NorthEastBend => last_bend = Some(Pipe::NorthEastBend),
                    Pipe::SouthEastBend => last_bend = Some(Pipe::SouthEastBend),
                    Pipe::NorthWestBend => {
                        if let Some(last) = &last_bend{
                            match last{
                                Pipe::SouthEastBend => wraps += 1,
                                _ => ()
                            }
                        }
                    },
                    Pipe::SouthWestBend => {
                        if let Some(last) = &last_bend{
                            match last{
                                Pipe::NorthEastBend => wraps += 1,
                                _ => ()
                            }
                        }
                    }
                    _ => ()
                }
            }
        }

        //trying flood fill (does not account for all cases)
        /* 
        print_bool_grid(&has_pipe_grid);

        println!();
        //flood fill grid outsides
        let last_y = self.height-1;
        for x in 0..self.width{
            if !has_pipe_grid[0][x]{
                flood_fill_grid(&mut has_pipe_grid, Position{x:x, y: 0}, self.width, self.height);
            }
            if !has_pipe_grid[last_y][x]{
                flood_fill_grid(&mut has_pipe_grid, Position{x:x, y: last_y}, self.width, self.height);
            }   
        }
        let last_x = self.width-1;
        for y in 0..self.height{
            if !has_pipe_grid[y][0]{
                flood_fill_grid(&mut has_pipe_grid, Position{x:0, y: y}, self.width, self.height);
            }
            if !has_pipe_grid[y][last_x]{
                flood_fill_grid(&mut has_pipe_grid, Position{x:last_x, y: y}, self.width, self.height);
            }
        }

        print_bool_grid(&has_pipe_grid);
        for row in has_pipe_grid{
            for b in row{
                if !b{
                    looped += 1;
                }
            }
        }*/
        looped
    }
}

fn flood_fill_grid(grid: &mut Vec<Vec<bool>>, position:Position, width:usize, height:usize){
    grid[position.y][position.x] = true;
    let mut positions = Vec::new();
    positions.push(Position{x: position.x, y: position.y});
    //println!("{:?}", positions);
    while !positions.is_empty(){
        let pos = positions.pop().unwrap();
        //println!("{:?}", pos);
        grid[pos.y][pos.x] = true;
        let adj = pos.adjacents(width, height);
        for adj_pos in adj{
            if !grid[adj_pos.y][adj_pos.x]{
                positions.push(adj_pos);
            }
        }
    }
}

fn print_bool_grid(grid: &Vec<Vec<bool>>){
    for row in grid{
        let mut line = "".to_owned();
        for b in row{
            if *b{
                line.push('T');
            }else{
                line.push('F');
            }
        }
        println!("{line}");
    }
}