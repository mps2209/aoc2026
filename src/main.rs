
mod read_input;
mod day3p2;

use day3p2::day3p2;
use std::env;
fn main(){
    let args: Vec<String> = env::args().collect();
    let file_path= &args[1];
    println!("In file {file_path}");
    day3p2(file_path)
}