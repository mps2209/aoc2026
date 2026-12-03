
mod read_input;
mod day3p2;

use day3p2::day3p2;
use std::env;
use std::time::{SystemTime, UNIX_EPOCH};

fn main(){
    let start = SystemTime::now().duration_since(UNIX_EPOCH).unwrap();
    let args: Vec<String> = env::args().collect();
    let file_path= &args[1];
    println!("In file {file_path}");
    day3p2(file_path);
    let end = SystemTime::now().duration_since(UNIX_EPOCH).unwrap();
    println!("ran from :{:?} until :{:?}",start,end);

}