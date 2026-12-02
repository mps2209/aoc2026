
mod read_input;
mod day2;
mod day2p2;

use std::env;
use day2p2::day2p2;
fn main(){
    let args: Vec<String> = env::args().collect();
    let file_path= &args[1];
    println!("In file {file_path}");
    day2p2(file_path)
}