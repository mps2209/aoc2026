mod day1;

use std::env;
use std::fs;
use day1::count_cga;
fn main(){
    let args: Vec<String> = env::args().collect();
    let file_path= &args[1];
    println!("In file {file_path}");

    let contents = fs::read_to_string(file_path).expect("Should have been able to read the file");
    println!("With text: \n{contents}");
    let result= count_cga(&*contents);
    println!("result is: {result}")

}