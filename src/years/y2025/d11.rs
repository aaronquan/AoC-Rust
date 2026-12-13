use crate::gen::gen;
use std::{collections::{HashMap, HashSet}, time};
pub fn run(){
  let now = time::Instant::now();
  //p1();
  p2();
  let elapsed_time = now.elapsed();
  println!("Running part took {} milliseconds.", elapsed_time.as_millis());
}

fn dfs<'a>(curr: &'a str, conn_count: &mut HashMap<&'a str, usize>, server: &HashMap<&str, Vec<&'a str>>){
  //println!("{}", curr);
  if let Some(count) = conn_count.get_mut(curr){
    *count+=1;
  }else{
    conn_count.insert(curr, 1);
  }
  for v in &server[curr]{
    dfs(v, conn_count, server);
  }
}

fn p1(){
  let input = gen::read_input(11, 2025).expect("No input file found");
  let mut curr = "you";
  let mut server_rack = HashMap::new();
  let mut outs = Vec::new();
  for line in input.lines(){
    let mut sp = line.split(": ");
    let key = sp.next().unwrap();
    let mut connections = Vec::new();
    let mut sp_conn = sp.next().unwrap().split(' ');
    while let Some(s) = sp_conn.next(){
      if s == "out"{
        outs.push(key);
      }else{
        connections.push(s);
      }
    }
    server_rack.insert(key, connections);
  }
  println!("{:?}", &server_rack);
  let mut conn_count = HashMap::new();
  dfs(curr, &mut conn_count, &server_rack);
  println!("{:?}", &conn_count);
  let mut paths = 0;
  for out in outs{
    if conn_count.contains_key(out){
      paths+=conn_count[out];
    }
  }
  println!("{}", paths);
}


fn dfs2<'a>(curr: &'a str, count: &mut HashMap<&'a str, usize>, server: &HashMap<&str, Vec<&'a str>>, end: &'a str) -> usize{
  if count.contains_key(curr){
    return count[curr];
  }
  if curr == end{
    return 1;
  }
  if !server.contains_key(curr){
    return 0;
  }
  let mut total = 0;
  for v in &server[curr]{
    total += dfs2(v, count, server, end);
  }
  count.insert(curr, total);
  return total;
}

fn p2(){
  let input = gen::read_input(11, 2025).expect("No input file found");
  let mut server_rack = HashMap::new();
  let mut outs = Vec::new();
  for line in input.lines(){
    let mut sp = line.split(": ");
    let key = sp.next().unwrap();
    let mut connections = Vec::new();
    let mut sp_conn = sp.next().unwrap().split(' ');
    while let Some(s) = sp_conn.next(){
      if s == "out"{
        outs.push(key);
      }
      connections.push(s);
    }
    server_rack.insert(key, connections);
  }
  let mut counts = HashMap::new();
  //let mut path = Vec::new();
  let svr_to_dac = dfs2("svr", &mut counts, &server_rack, "dac");
  counts = HashMap::new();
  let svr_to_fft = dfs2("svr", &mut counts, &server_rack, "fft");
  counts = HashMap::new();
  let fft_to_dac = dfs2("fft", &mut counts, &server_rack, "dac");
  counts = HashMap::new();
  let dac_to_fft = dfs2("dac", &mut counts, &server_rack, "fft");
  counts = HashMap::new();
  let fft_to_out = dfs2("fft", &mut counts, &server_rack, "out");
  counts = HashMap::new();
  let dac_to_out = dfs2("dac", &mut counts, &server_rack, "out");
  
  let svr_dac_fft_out = svr_to_dac * dac_to_fft * fft_to_out;
  println!("{} {} {}", svr_to_dac, dac_to_fft, fft_to_out);
  println!("{}", svr_dac_fft_out);

  let svr_fft_dac_out = svr_to_fft * fft_to_dac * dac_to_out;

  println!("{} {} {}", svr_to_fft, fft_to_dac, dac_to_out);
  println!("{}", svr_fft_dac_out);


  println!("{}", svr_dac_fft_out + svr_fft_dac_out);
}