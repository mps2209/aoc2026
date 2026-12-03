use std::collections::HashSet;
use std::fmt::format;
use crate::read_input::read_input;

pub fn day3(file_path: &str) {
    let map = read_input(file_path);
    let squares=count_squares(&*map);
    println!("amount of squares in input : {:?}",squares);
}
pub fn count_squares(input: &str)->i32{
    let mut lines:Vec<&str>=Vec::new();
    let mut squares:HashSet<String>=HashSet::new();
    for line in input.lines(){
        lines.push(line);
    }
    let length=lines.first().unwrap().len();
    let mut y=0;
    for line in &lines{
        let mut x=0;
        for c in line.chars(){
            if c=='.'{
            }else if c == '#'{
                let chars:Vec<char> = line.chars().collect();
                for i in x+1..length {
                    if chars[i]=='#'{
                        println!("found # checking square");
                        if check_square_from_coordinate(&lines, x, i, y){
                            let square=format!("x1:{}x2:{}y1:{}y2:{}",x,i,y,y+(i-x));
                            println!("found square checking inserting:{:?}",square);
                            squares.insert(square);
                        }else{
                            println!("no square")
                        }

                    }
                }
            }
            x+=1;
        }
        y+=1;
    }
    let result= squares.len() as i32;
    result
}

fn check_square_from_coordinate(map:&Vec<&str>, x1:usize, x2:usize, y:usize) ->bool{
    println!("checking for square at x1:{:?}x2:{:?}y1:{:?}y2:{:?}",x1,x2,y,y+(x2-x1));
    let second_row=y+(x2-x1);
    if second_row>map.len()-1{
        println!("square would be out of bounds");
        return false
    }
    let chars:Vec<char> = map.get(second_row).unwrap().chars().collect();
    println!("Characters at row :{:?} are: {:?} and {:?}",second_row,chars[x1],chars[x2]);
    chars[x1]=='#' && chars[x2]=='#'
}

#[cfg(test)]
mod tests{
    use test_case::test_case;
    use super::*;
    #[test_case("#...#
.....
.....
.....
#...#
",1;"example 1")]
    #[test_case(".#..#
.....
.....
.#..#
.....
",1;"example 2")]
    #[test_case(".....
.....
.##..
.##..
.....
",1;"example 3")]
    #[test_case("#.###
.##.#
##.##
.#.#.
.##.#
",1;"example 4")]
    #[test_case("#..#
.##.
.##.
#..#
",2;"example 4")]
    #[test_case("#.#.#
.....
#.#.#
.....
#.#.#
",5;"example 5")]
    #[test_case("#####
#####
#####
#####
#####
",30;"example 5")]
    fn test_example_should_be_one(map:&str,result:i32){
            assert_eq!(count_squares(map),result)
    }
}