
use std::fs;
use std::env;
pub fn get_from_arg(problem:&str) -> Option<String>{
    let data_path = "data/";
    let args: Vec<String> = env::args().collect();
    if args.len() > 1{
        let file_name = format!("{}.in", &args[1]);
        let file_path = format!("{}{}/{}", data_path, problem, file_name);
        return Some(fs::read_to_string(file_path).expect("File doesn't exist"));
    }
    None
}

pub fn write_output_from_arg(problem:&str, output:&String){
    let data_path = "data/";
    let args: Vec<String> = env::args().collect();
    if args.len() > 1{
        let file_name = format!("{}.out", &args[1]);
        let file_path = format!("{}{}/{}", data_path, problem, file_name);
        fs::write(file_path, output).expect("Couldn't write file");
    }
}

pub fn read_input(day:u32, year:u32) -> Option<String>{
    let day_str = format!("d{}", day);
    let year_str = format!("y{}", year);
    let path = format!("input/{}/{}", year_str, day_str);
    let args: Vec<String> = env::args().collect();
    if args.len() >= 2{
        let file_name = format!("{}.in", &args[1]);
        let file_path = format!("{}/{}", path, file_name);
        println!("{}", file_path);
        return Some(fs::read_to_string(file_path).expect("File doesn't exist"));
    }
    None
}

pub fn write_output_file_name(problem:&str, output:&String, file_name:&str){
    let data_path = "data/";
    let args: Vec<String> = env::args().collect();
    if args.len() > 1{
        let file_name = format!("{}.out", file_name);
        let file_path = format!("{}{}/{}", data_path, problem, file_name);
        fs::write(file_path, output).expect("Couldn't write file");
    }
}

pub struct Grid<T>{
    data: Vec<Vec<T>>,
    height: Option<usize>,
    width: Option<usize>
}

impl<T> Grid<T>{
    pub fn new() -> Grid<T>{
        Grid { 
            data: Vec::new(), 
            height: None, 
            width: None 
        }
    }
    pub fn add_row(&mut self, row:Vec<T>){
        if let Some(mut w) = self.width{
            if row.len() > w{
                self.width = Some(row.len());
            }
        }else{
            self.width = Some(row.len());
        }

        self.data.push(row);
        if let Some(h) = &self.height{
            self.height = Some(h+1);
        }else{
            self.height = Some(1);
        }
    }
    pub fn row_vec(&self) -> Vec<Vec<&T>>{
        let mut v:Vec<Vec<&T>> = Vec::new();
        if let Some(height) = self.height{
            for y in 0..height{
                let mut row = Vec::new();
                for x in 0..self.width.unwrap(){
                    row.push(&self.data[y][x]);
                }  
                v.push(row);
            }
        }
        v
    }
    pub fn get_row(&self, y:usize) -> &Vec<T>{
        &self.data[y]
    }
    pub fn col_vec(&self) -> Vec<Vec<&T>>{
        let mut v:Vec<Vec<&T>> = Vec::new();
        if let Some(height) = self.height{
            for x in 0..self.width.unwrap(){
                let mut col = Vec::new();
                for y in 0..height{
                    col.push(&self.data[y][x]);
                }  
                v.push(col);
            }
        }
        v
    }
    pub fn get_column(&self, x:usize) -> Vec<&T>{
        let mut v = Vec::new();
        for n in &self.data{
            v.push(&n[x]);
        }
        v
    }
    pub fn fill_with_capacity<F>(width:usize, height:usize, mut fn_value: F) -> Grid<T> where F: FnMut() -> T{
        let mut init_data: Vec<Vec<T>> = Vec::with_capacity(height);
        for i in 0..height{
            let mut data_row = Vec::with_capacity(width);
            data_row.fill_with(&mut fn_value);
            init_data.push(data_row);
        }
        /*
        let mut closure = || {
            let mut s = Vec::with_capacity(width);
            s.fill_with(fn_value);
            s
        };*/
        //init_data.fill_with(closure);
        Grid{
            data: init_data,
            height: Some(height),
            width: Some(width),
        }
    }
}