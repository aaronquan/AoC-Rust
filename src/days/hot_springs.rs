
use std::collections::HashMap;

use crate::gen::gen;
pub fn run(){
    let input = gen::get_from_arg("hot_springs").expect("No input file");

    //part_1(&input);
    part_2(&input);
}

fn part_1(input: &String){
    let mut hot_spring = HotSpring::new();
    for line in input.split('\n'){
        hot_spring.add_line(line.trim());
    }
    hot_spring.sum_spring_arrangements2();
    //"???.###".chars();
    //ConditionRecord::break_up("???.###".chars().collect(), 1, vec![1, 3]);
    //ConditionRecord::break_up("????.######..#####.".chars().collect(), 1, vec![6, 5]);
}

fn part_2(input: &String){
    let mut hot_spring = HotSpring::new();
    for line in input.split('\n'){
        hot_spring.add_line_part2(line.trim());
    }
    hot_spring.sum_spring_arrangements2();
}

fn sum(v:&Vec<u32>) -> u32{
    let mut s = 0;
    for i in v{
        s += i;
    }
    s
}
fn sum_usize(v:&Vec<usize>) -> usize{
    let mut s = 0;
    for i in v{
        s += i;
    }
    s
}

#[derive(Hash, PartialEq, Eq)]
struct Hashable{
    c: String,
    o: Vec<usize>
}

#[derive(Hash, PartialEq, Eq)]
struct ConditionRecord{
    condition: Vec<char>,
    springs: Vec<usize>,
    //cache: HashMap<Hashable, usize>
}

impl ConditionRecord{
    fn new(line: &str) -> Self{
        let mut parts = line.split(' ');
        let chars = parts.next().unwrap().chars().collect();
        let springs: Vec<usize> = parts.next().unwrap().split(',')
        .map(|s| s.parse::<usize>().unwrap()).collect();
        Self{
            condition: chars,
            springs: springs,
            //cache: HashMap::new()
        }
    }
    fn count() -> u32{
        //for c in self.condition{

        //}
        0
    }
    fn gen_possiblilities(&self) -> Vec<Vec<char>>{
        let mut rec: Vec<Vec<char>> = Vec::new();
        rec.push(Vec::new());
        for c in &self.condition{
            match c{
                '.' => {
                    for ref mut r in rec.iter_mut(){
                        r.push('.');
                    }
                },
                '#' => {
                    for ref mut r in rec.iter_mut(){
                        r.push('#');
                    }
                },
                '?' => {
                    let mut strs = Vec::new();
                    for r in &rec{
                        let mut cl = r.clone();
                        let mut cl2 = r.clone();
                        cl.push('.');
                        cl2.push('#');
                        strs.push(cl);
                        strs.push(cl2);
                    }
                    rec = strs;
                },
                _ => ()
            }
        }
        rec
    }
    fn check(&self, chars: &Vec<char>) -> bool{
        let mut expect = self.springs.iter();
        let mut combo = 0;
        for c in chars{
            match c{
                '#' => combo += 1, 
                '.' => {
                    if combo > 0{
                        if let Some(v) = expect.next(){
                            if combo != *v{
                                return false;
                            }
                            combo = 0;
                        }else{
                            return false;
                        }
                    }
                },
                _ => ()
            }
        }
        if combo > 0{
            if let Some(v) = expect.next(){
                if combo != *v{
                    return false;
                }
            }else{
                return false;
            }
        }
        expect.next() == None
    }
    fn check_static(chars: &Vec<char>, springs: &Vec<usize>) -> bool{
        let mut expect = springs.iter();
        let mut combo = 0;
        for c in chars{
            match c{
                '#' => combo += 1, 
                '.' => {
                    if combo > 0{
                        if let Some(v) = expect.next(){
                            if combo != *v{
                                return false;
                            }
                            combo = 0;
                        }else{
                            return false;
                        }
                    }
                },
                _ => ()
            }
        }
        if combo > 0{
            if let Some(v) = expect.next(){
                if combo != *v{
                    return false;
                }
            }else{
                return false;
            }
        }
        expect.next() == None
    }
    /* 
    fn hashed_possibilities(a: Vec<char>, b: Vec<usize>){
        let mut hm: HashMap<ConditionRecord, u32> = HashMap::new();
        hm.insert(ConditionRecord{condition: vec!['#'], springs: vec![1]}, 1);
        hm.insert(ConditionRecord{condition: vec!['?'], springs: vec![1]}, 1);
        //hm.insert(ConditionRecord{condition: vec!['.'], springs: vec![0]}, 1);
        let coll = "".to_owned();
        for c in a{
            
        }
    }
    fn break_up(inp: Vec<char>, count: usize, rem: Vec<usize>){
        let mut nhashes = 0;
        let mut nquestions = 0;
        let rem_sum = sum_usize(&rem)+rem.len()-1;
        //let mut possibles = Vec::new();
        let last_char = '?';
        let last_string = "";
        let possible_breaks: Vec<Vec<char>> = Vec::new();
        let must_string_build: Vec<char> = Vec::new();
        for i in count+1..inp.len(){
            match inp[i]{
               '#' => {
                    if nhashes == count{
                        //above count if last also '#'
                    }
                    nhashes+=1;
                } 
                '?' => {
                    if nhashes >= 1{
                        //must he a hash
                        nhashes+=1;
                    }
                    if nhashes == count{
                        //must be .
                    }
                    nquestions+=1;
                },
                '.' => {
                    if nhashes < count{
                        break; // no valid solution
                    }
                    nhashes = 0;
                }
                _ => ()
            }
            if i >= count+1{    
                //println!("{:?}", &inp[i..inp.len()]);
                let remaining_string: Vec<char> = inp[i..inp.len()].iter().map(|c| *c).collect();
                println!("{:?}", &remaining_string);
                //if !Self::check_static( &v, &rem){
                //    break;
                //}
                if rem_sum > remaining_string.len(){
                    break;
                }
                if nhashes+nquestions >= count{
                    println!("{:?}", &inp[0..i-1]);
                }
            }
        };
    }
    */
    //expects valid input
    fn num_choices(inp: Vec<char>, count: usize) -> usize{
        //let nchoices = 0;
        inp.len()-(count-1)
        //nchoices
    }
    fn do_redo(chars: &Vec<char>, springs: &Vec<usize>) -> usize{
        let mut hash: HashMap<(Vec<char>, Vec<usize>), usize> = HashMap::new();
        ConditionRecord::redo(chars, springs, &mut hash)
    }
    fn redo(chars: &Vec<char>, springs: &Vec<usize>, hash: &mut HashMap<(Vec<char>, Vec<usize>), usize>) -> usize{
        //let mut hash = HashMap::new();
        if chars.is_empty(){
           if springs.is_empty(){ return 1;} else { return 0;}
        }
        if springs.is_empty(){
            if chars.contains(&'#'){
                return 0;
            }else{
                return 1;
            }
        }
        let n  = (chars.clone(), springs.clone());
        if hash.contains_key(&n){
            return *hash.get(&n).unwrap();
        }
        let mut result = 0;
        if chars[0] == '.' || chars[0] == '?'{
            result += Self::redo( &chars[1..].iter().cloned().collect(), &springs, hash);
        }
        if chars[0] == '?' || chars[0] == '#'{
            if springs[0] <= chars.len() && !&chars[..springs[0]].contains(&'.') 
            && (springs[0] == chars.len() || chars[springs[0]] != '#'){
                let mut c: Vec<char> = chars[springs[0]..].iter().cloned().collect();
                if springs[0]+1 <= chars.len(){
                    c = chars[springs[0]+1..].iter().cloned().collect();
                }
                result += Self::redo( &c, 
                &springs[1..].iter().cloned().collect(), hash);
            }
        }

        hash.insert((chars.clone(), springs.clone()), result);
        return result;
    }
    
}

struct HotSpring{
    records: Vec<ConditionRecord>
}
impl HotSpring{
    fn new() -> Self{
        HotSpring{
            records: Vec::new()
        }
    }
    fn add_line(&mut self, line:&str){
        self.records.push(ConditionRecord::new(line));
    }
    fn add_line_part2(&mut self, line:&str){
        let mut parts = line.split(" ");
        let mut st: String = parts.next().unwrap().to_owned();
        st.push('?');
        st = st.repeat(5);
        st.pop();
        let mut st2: String = parts.next().unwrap().to_owned();
        st2.push(',');
        st2 = st2.repeat(5);
        st2.pop();

        let fin = format!("{} {}", st, st2);
        println!("{fin}");
        self.records.push(ConditionRecord::new(&fin));
    }
    fn check_spring(&self) -> (){
        for rec in &self.records{
            let pos = rec.gen_possiblilities();
            println!("npos: {:?}", pos.len());
            //println!("{:?}", pos);
            let mut count = 0;
            for p in pos{
                if rec.check(&p){
                    count+=1;
                }
            }
            println!("{:?}", count);
        }
    }
    fn sum_spring_arrangements(&self){
        let mut sum = 0;
        for rec in &self.records{
            let pos = rec.gen_possiblilities();
            println!("npos: {:?}", pos.len());
            //println!("{:?}", pos);
            let mut count = 0;
            for p in pos{
                if rec.check(&p){
                    count+=1;
                }
            }
            println!("{:?}", count);
            sum += count;
        }
        println!("{:?}", sum);
    }
    fn sum_spring_arrangements2(&self) -> usize{
        let mut sum = 0;
        for rec in &self.records{
            sum += ConditionRecord::do_redo(&rec.condition, &rec.springs);
        }
        println!("{:?}", sum);
        sum
    }
}