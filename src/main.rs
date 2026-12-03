
mod read_input;
mod day2;
mod day2p2;
mod day3;
use day3::day3;
use std::env;
fn main(){
    let args: Vec<String> = env::args().collect();
    let file_path= &args[1];
    println!("In file {file_path}");
    day3(file_path)
}