
use std::collections::BinaryHeap;
use std::cmp::Ordering;
use std::option;

use crate::gen::gen;

macro_rules! ternary {
    ($c:expr, $v:expr, $v1:expr) => {
        if $c {$v} else {$v1}
    };
}

pub fn run(){
    let input = gen::get_from_arg("clumsy_crucible").expect("No input file");

    //part_1(&input);
    part_2(&input);
}

fn part_1(input: &String){
    let mut crucible = CrucibleGrid::new();
    for line in input.split('\n'){
        crucible.add_line(line.trim());
    }
    crucible.set_goal();
    let path = crucible.minimal_heat_path();
    println!("{:?}", path);
}

fn part_2(input: &String){
    let mut crucible = CrucibleGrid::new();
    for line in input.split('\n'){
        crucible.add_line(line.trim());
    }
    crucible.set_goal();
    let path = crucible.ultra_crucible(4, 10);
    println!("{:?}", path);
}
#[derive(Debug, Copy, Clone, Eq, PartialEq)]
enum Direction{
    Left, Up, Right, Down
}
impl Direction{
    fn opposite(&self) -> Self{
        match self{
            Direction::Down => Direction::Up,
            Direction::Left => Direction::Right,
            Direction::Right => Direction::Left,
            Direction::Up => Direction::Down
        }
    }
}

#[derive(Debug, Copy, Clone, Eq, PartialEq)]
struct Position{
    x: usize, y: usize
}
impl Position{
    fn move_direction_copy(&self, d:Direction, max_x: usize, max_y:usize) -> Option<Position>{
        match d{
            Direction::Down if self.y + 1 < max_y => Some(Position {x: self.x, y: self.y+1}),
            Direction::Left if self.x > 0 => Some(Position {x : self.x-1, y: self.y}),
            Direction::Up if self.y > 0 => Some(Position {x: self.x, y: self.y-1}),
            Direction::Right if self.x + 1 < max_x => Some(Position{x : self.x+1, y: self.y}),
            _ => None
        }
    }
}

#[derive(Debug, Copy, Clone, Eq, PartialEq)]
struct Solver{
    position: Position,
    value: u32,
    astar: u32,
    direction: Direction,
    combo: usize
}

impl Ord for Solver{
    fn cmp(&self, other: &Self) -> Ordering {
        other.value.cmp(&self.value)
    }
}

impl PartialOrd for Solver {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

#[derive(Debug)]
struct CrucibleGrid{
    grid: Vec<Vec<u32>>,
    width: usize,
    height: usize,
    goal: Position,
}

impl CrucibleGrid{
    fn new() -> CrucibleGrid{
        CrucibleGrid{
            grid: Vec::new(),
            width: 0, height: 0,
            goal: Position{x: 0, y: 0}
        }
    }
    fn add_line(&mut self, line: &str){
        let mut v = Vec::new();
        for c in line.chars(){
            v.push(c.to_digit(10).unwrap());
        }
        self.width = v.len();
        self.grid.push(v);
        self.height += 1;
    }
    fn set_goal(&mut self){
        self.goal.x = self.width - 1;
        self.goal.y = self.height - 1;
    }
    fn distance_from_goal(&self, pos:&Position) -> u32{
        (self.goal.x - pos.x + self.goal.y - pos.y) as u32
    }

    fn minimal_heat_path(&self) -> Vec<Solver>{
        let mut solution = Vec::new();
        let mut heap: BinaryHeap<Solver> = BinaryHeap::new();
        let origin = Position{x:0, y:0};
        heap.push(Solver{
            position: origin.clone(), 
            astar: self.distance_from_goal(&origin),
            value: 0, 
            direction: Direction::Right, 
            combo: 0
        });
        heap.push(Solver{
            position: origin.clone(), 
            astar: self.distance_from_goal(&origin),
            value: 0, 
            direction: Direction::Down, 
            combo: 0
        });
        //add direction and combo to visited array?
        let mut visited_v2: Vec<Vec<Vec<usize>>> = vec![vec![vec![4; 4]; self.width]; self.height];
        let mut visited: Vec<Vec<bool>> = vec![vec![false; self.width]; self.height];
        visited[0][0] = true;
        /*for y in 0..self.height{
            let mut vec = Vec::with_capacity(self.width);
            vec.fill(false);
            visited.push(vec);
        }*/
        //println!("{:?}", visited);
        let mut end_solver: Option<Solver> = None;
        while !heap.is_empty(){
            let solver = heap.pop().unwrap();
            if solver.position == self.goal{
                end_solver = Some(solver);
                break;
            }
            let next_directions = self.dirs(&solver, 0, 4);
            for dir in next_directions{
                let option_position = solver.position.move_direction_copy(dir, self.width, self.height);
                if let Some(next_position) = option_position{
                    let next_combo = ternary!(dir == solver.direction, solver.combo+1, 1);
                    if next_combo < visited_v2[next_position.y][next_position.x][dir as usize] {
                        if next_combo < 4{
                            let next_value = solver.value + self.grid[next_position.y][next_position.x];
                            let next_solver = Solver{
                                position: next_position,
                                value: next_value,
                                astar: next_value + self.distance_from_goal(&next_position),
                                direction: dir,
                                combo: next_combo
                            };
                            heap.push(next_solver);
                            //visited[next_position.y][next_position.x] = true;
                            visited_v2[next_position.y][next_position.x][dir as usize] = next_combo;
                        }
                    }
                }
            }
            
            //heap.push(solver);
        }
        //println!("{:?}", heap);
        if let Some(solver) = end_solver{
            solution.push(solver);
        }
        solution
    }
    fn next_direction(&self, solve:&Solver) -> Vec<Direction>{
        let mut next = Vec::new();
        if solve.position.x > 0 && solve.direction != Direction::Right{
            next.push(Direction::Left);
        }
        if solve.position.x < self.width - 1 && solve.direction != Direction::Left{
            next.push(Direction::Right);
        }
        if solve.position.y > 0 && solve.direction != Direction::Down{
            next.push(Direction::Up);
        }
        if solve.position.y < self.height - 1 && solve.direction != Direction::Up{
            next.push(Direction::Down);
        }
        next
    }

    fn ultra_crucible(&self, min: usize, max: usize) -> Option<Solver>{
        //let mut solution = Vec::new();
        let mut heap: BinaryHeap<Solver> = BinaryHeap::new();
        let origin = Position{x:0, y:0};
        heap.push(Solver{
            position: origin.clone(), 
            astar: self.distance_from_goal(&origin),
            value: 0, 
            direction: Direction::Right, 
            combo: 0
        });
        heap.push(Solver{
            position: origin.clone(), 
            astar: self.distance_from_goal(&origin),
            value: 0, 
            direction: Direction::Down, 
            combo: 0
        });
        let mut visited_v2: Vec<Vec<Vec<Vec<bool>>>> = vec![vec![vec![vec![false; max+1]; 4]; self.width]; self.height];
        //let mut visited: Vec<Vec<bool>> = vec![vec![false; self.width]; self.height];
        //visited[0][0] = true;
        let mut end_solver: Option<Solver> = None;
        while !heap.is_empty(){
            let solver = heap.pop().unwrap();
            if solver.position == self.goal && solver.combo >= min{
                end_solver = Some(solver);
                break;
            }
            //if solver.combo > 10{
            //    continue;
            //}
            let next_directions = self.dirs(&solver, min, max);
            //println!("{:?}", next_directions);
            println!("{}", solver.value);
            for dir in next_directions{
                let option_position = solver.position.move_direction_copy(dir, self.width, self.height);
                if let Some(next_position) = option_position{
                    let next_combo = ternary!(dir == solver.direction, solver.combo+1, 1);
                    if !visited_v2[next_position.y][next_position.x][dir as usize][next_combo]{
                        let next_value = solver.value + self.grid[next_position.y][next_position.x];
                        let next_solver = Solver{
                            position: next_position,
                            value: next_value,
                            astar: next_value + self.distance_from_goal(&next_position),
                            direction: dir,
                            combo: next_combo
                        };
                        heap.push(next_solver);
                        visited_v2[next_position.y][next_position.x][dir as usize][next_combo] = true;
                    }
                }
            }
        }
        end_solver
    }
    fn dirs(&self, solve:&Solver, min:usize, max:usize) -> Vec<Direction>{
        let mut next = Vec::new();
        for dir in [Direction::Left, Direction::Right, Direction::Down, Direction::Up]{
            if dir == solve.direction{
                if solve.combo < max{
                    next.push(dir); 
                }
            }else if dir.opposite() == solve.direction{

            }else if solve.combo >= min {
                next.push(dir);
            }
        }
        next
    }
    fn next_direction_ultra(&self, solve:&Solver, min: usize, max: usize) -> Vec<Direction>{
        let mut next = Vec::new();
        if solve.combo >= max{ return next; };
        if solve.combo < min{
            if solve.position.x > min - solve.combo && solve.direction == Direction::Left{
                next.push(Direction::Left);
            }
            else if solve.position.x < self.width - min + solve.combo && solve.direction == Direction::Right{
                next.push(Direction::Right);
            }
            else if solve.position.y > min - solve.combo && solve.direction == Direction::Up{
                next.push(Direction::Up);
            }
            else if solve.position.y < self.height - min + solve.combo && solve.direction == Direction::Down{
                next.push(Direction::Down);
            }
        } else{
            if solve.direction == Direction::Left{
                if solve.position.x > 0{
                    next.push(Direction::Left);
                }
                if solve.position.y + min < self.height {
                    next.push(Direction::Down); 
                }
                if solve.position.y > min{
                    next.push(Direction::Up); 
                }
            }else if solve.direction == Direction::Down{
                if solve.position.y + 1 < self.height{
                    next.push(Direction::Down);
                }
                if solve.position.x + min < self.width{
                    next.push(Direction::Right);
                }
                if solve.position.x> min{
                    next.push(Direction::Left);
                }
            }
            else if solve.direction == Direction::Right{
                if solve.position.x + 1 < self.width{
                    next.push(Direction::Right);
                }
                if solve.position.y + min < self.height {
                    next.push(Direction::Down); 
                }
                if solve.position.y > min{
                    next.push(Direction::Up); 
                }
            }
            else if solve.direction == Direction::Up{
                if solve.position.y > 0{
                    next.push(Direction::Up);
                }
                if solve.position.x + min < self.width{
                    next.push(Direction::Right);
                }
                if solve.position.x> min{
                    next.push(Direction::Left);
                }
            }
            /*
            if solve.position.x > 0 && solve.direction != Direction::Right{
                next.push(Direction::Left);
            }
            if solve.position.x < self.width - 1 && solve.direction != Direction::Left{
                next.push(Direction::Right);
            }
            if solve.position.y > 0 && solve.direction != Direction::Down{
                next.push(Direction::Up);
            }
            if solve.position.y < self.height - 1 && solve.direction != Direction::Up{
                next.push(Direction::Down);
            } */
        }
        next
    }
}