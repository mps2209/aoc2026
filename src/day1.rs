use std::collections::HashMap;
use std::env;
use crate::read_input::read_input;

pub fn day1(file_path:&str){
    let result = count_cga(read_input(file_path));
}

pub fn count_cga(contents: String) -> i32 {
    let mut top1:(&str,i32)=("",0);
    let mut top2:(&str,i32)=("",0);
    let mut top3:(&str,i32)=("",0);
    let mut scores = HashMap::new();
    for line in contents.lines() {
        let count = scores.entry(line).or_insert(1);
        *count += 1;
    }
    for (key,value) in scores{
        if value<top1.1{
            top1=(key,value)
        }else if value>top2.1 {
            top2=(key,value)
        }else if value>top3.1 {
            top3=(key,value)
        }
    }
    let  result=getint(top1.0)*getint(top2.0)*getint(top3.0);
    println!(
        "\nFinal tops: top1={:?}, top2={:?}, top3={:?}, product={}",
        top1, top2, top3, result
    );
    result
}
pub fn getint(content:&str)->i32{
    content.parse::<i32>().unwrap()
}