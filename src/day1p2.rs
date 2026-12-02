use std::collections::HashMap;

pub fn count_cga_day2(contents: String) -> i32 {
    let mut top1:(&str,i32)=("",0);
    let mut top2:(&str,i32)=("",0);
    let mut top3:(&str,i32)=("",0);
    let mut scores = HashMap::new();
    for line in contents.lines() {
        let count = scores.entry(line).or_insert(1);
        *count += 1;
    }
    let highest= scores.values().max();
    match highest {
        Some(x) =>{
            top1.1= *x;
            top2.1= *x;
            top3.1= *x;
        },
        None    => println!("Couldnt find max"),
    }

    for (key,value) in scores{
        if value<top1.1{
            top2=top1;
            top1=(key,value)

        }else if value<top2.1{
            top3=top2;
            top2=(key,value)
        }
        else if value<top3.1{
            top3=(key,value)
        }
    }
    println!(
        "\nFinal tops: top1={:?}, top2={:?}, top3={:?}",
        top1, top2, top3
    );
    let  result=getint(top1.0)*getint(top2.0)*getint(top3.0);

    result
}
pub fn getint(content:&str)->i32{
    content.parse::<i32>().unwrap()
}