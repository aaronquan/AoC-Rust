use crate::gen::gen;
use regex::Regex;
pub fn run(){
    let contents = gen::get_from_arg("lens_library");
    if let Some(c) = contents{
        part_2(&c);
    }
}


struct HashBox{
    boxes: Vec<Box>
}

impl HashBox{
    fn init()->HashBox{
        let cap = 256;
        let mut boxes = Vec::with_capacity(cap);
        for _ in 0..cap{
            boxes.push(Box{contents: Vec::with_capacity(9)});
        }
        HashBox { boxes: boxes}
    }
    fn apply_instruction(&mut self, instr:Instruction){
        match instr{
            Instruction::Dash { label } => {
                let hash_value = hash(&label);
                self.boxes[hash_value as usize].sub(&label);
            },
            Instruction::Equals { label, focal_length } => {
                let hash_value = hash(&label);
                self.boxes[hash_value as usize].add(label, focal_length);
            }
        }
    }
    fn get_focusing_power(&self) -> u32{
        let mut v = 0;
        for i in 0..self.boxes.len(){
            v += self.boxes[i].value()*(i as u32+1);
            //eprintln!("{}", self.boxes[i].value()*(i as u32+1));
        }
        v
    }
    fn to_string(&self) -> String{
        let mut str_list:Vec<String> = Vec::new();
        for i in 0..self.boxes.len(){
            if self.boxes[i].contents.len() > 0{
                str_list.push(format!("Box {}: {}", i.to_string(), &self.boxes[i].to_string()));
            }
        }
        str_list.join("\n")
    }
}

struct Box{
    contents: Vec<BoxContents>
}

impl Box{
    fn add(&mut self, label:String, focal_length: u8){
        let mut rep:Option<usize> = None;
        for i in 0..self.contents.len(){
            if self.contents[i].label == label{
                rep = Some(i);
                break;
            }
        }
        let new_box_contents = BoxContents{label: label.to_owned(), focal_length: focal_length};
        match rep{
            Some(i) => self.contents[i] = new_box_contents,
            None => self.contents.push(new_box_contents)
        }
    }
    fn sub(&mut self, label:&str){
        let mut del:Option<usize> = None;
        for i in 0..self.contents.len(){
            if self.contents[i].label == label{
                del = Some(i);
                break;
            }
        }
        if let Some(i) = del{
            self.contents.remove(i);
        }
    }
    fn value(&self) -> u32{
        let mut v = 0;
        for i in 0..self.contents.len(){
            v += self.contents[i].value()*(i as u32 + 1);
        }
        v
    }
    fn to_string(&self) -> String{
        self.contents.iter().map(|contents| contents.to_string()).collect::<Vec<_>>().join(" ")
    }
}

struct BoxContents{
    label: String,
    focal_length: u8
}
impl BoxContents{
    fn value(&self) -> u32{
        self.focal_length as u32
    }
    fn to_string(&self) -> String{
        format!("[{} {}]", self.label, self.focal_length)
    }
}


enum Instruction{
    Dash{label: String},
    Equals{label:String, focal_length: u8}
}

fn part_2(inp:&str){
    let mut hash_box = HashBox::init();
    for s in inp.split(','){
        let instruction = parse_label(&s);
        hash_box.apply_instruction(instruction);

    }
    println!("{}", hash_box.to_string());
    println!("{}", hash_box.get_focusing_power().to_string());
}

fn parse_label(s:&str) -> Instruction{
    let reg_equals = Regex::new("^([a-z]+)=([0-9])$").unwrap();

    let Some(caps) = reg_equals.captures(s) else{

        let reg_minus = Regex::new("^([a-z]+)-$").unwrap();
        match reg_minus.captures(s){
            Some(caps) => {
                return Instruction::Dash{label: caps[1].to_owned()};
            }
            None => panic!("invalid input")
        }
    };
    return Instruction::Equals{label: caps[1].to_owned(), focal_length: caps[2].parse::<u8>().unwrap()};
}

pub fn _add_seq_string(seq:&str) -> u32{
    let mut total = 0;
    for s in seq.split(','){
        total += hash(s) as u32;
    }
    total
}

pub fn hash(s:&str) -> u8 {
    let mut value: u32 = 0;
    for c in s.chars(){
        value += c as u32;
        value *= 17;
        value %= 256;
    }
    value as u8
}