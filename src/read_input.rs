use std::fs;

pub fn read_input(path:&str)->String{
    let contents = fs::read_to_string(path).expect("Should have been able to read the file");
    println!("With text: \n{contents}");
    contents
}