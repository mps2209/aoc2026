use crate::read_input::read_input;
use std::collections::HashSet;
use std::time::{SystemTime, UNIX_EPOCH};

pub fn day3p2(file_path: &str) {
    let start = SystemTime::now().duration_since(UNIX_EPOCH).unwrap();
    let map = read_input(file_path);
    let squares = count_squares(&*map);
    println!("amount of squares in input : {:?}", squares);
    let end = SystemTime::now().duration_since(UNIX_EPOCH).unwrap();
    println!("ran from :{:?} until :{:?}",start,end);
}
pub fn count_squares(input: &str) -> i32 {
    let mut squares: HashSet<String> = HashSet::new();
    let mut lines: Vec<&str> = Vec::new();
    for line in input.lines() {
        lines.push(line);
    }
    let length = lines.first().unwrap().len();
    let mut y = 0;
    for line in &lines {
        let mut x = 0;
        for c in line.chars() {
            if c == '.' {
            } else if c == '#' {
                for j in y..lines.len() {
                    let chars: Vec<char> = lines[j].chars().collect();
                    for i in 0..length {
                        if i == x && j == y {
                            continue;
                        } else if chars[i] == '#' {
                            //println!("found # checking square");
                            let result = check_square_from_coordinate(
                                &lines,
                                (x as i32, y as i32),
                                (i as i32, j as i32),
                            );
                            for square in result {
                                squares.insert(square.clone());
                            }
                        }
                    }
                }
            }
            x += 1;
        }
        y += 1;
    }
    for square in &squares{
        //println!("Square{:?}",square);
    }
    squares.len() as i32
}

fn check_square_from_coordinate(map: &Vec<&str>, s1: (i32, i32), s2: (i32, i32)) -> HashSet<String> {
    let mut squares: HashSet<String> = HashSet::new();
    let direction = (s2.0 - s1.0, s2.1 - s1.1);
    let clockwise = (direction.1, -direction.0);
    let counter_clockwise = (-direction.1, direction.0);
    let mut y1 = s1.1 + clockwise.1;
    let mut y2 = s2.1 + clockwise.1;
    let mut x1 = s1.0 + clockwise.0;
    let mut x2 = s2.0 + clockwise.0;
    if y1 >= 0 && y1 < (map.len() - 1) as i32 && y2 >= 0 && y2 < (map.len() - 1) as i32 {
        let row1: Vec<char> = map[y1 as usize].chars().collect();
        let row2: Vec<char> = map[y2 as usize].chars().collect();
        if x1 >= 0 && x1 < row1.len() as i32 && x2 >= 0 && x2 < row2.len() as i32 {
            if row1[x1 as usize] == '#' && row2[x2 as usize] == '#' {
                let p1=(s1.0,s1.1);
                let p2=(s2.0,s2.1);
                let p3=(x1,y1);
                let p4=(x2,y2);
                let mut square=[p1,p2,p3,p4];
                square.sort();
                let square_formated = format!(
                    "p1:{:?}/{:?}p2:{:?}/{:?}p3:{:?}/{:?}p4:{:?}/{:?}",
                    square[0].0,square[0].1,square[1].0,square[1].1,square[2].0,square[2].1,square[3].0,square[3].1
                );
                squares.insert(square_formated);
            }
        }
    }
    y1 = s1.1 + counter_clockwise.1;
    y2 = s2.1 + counter_clockwise.1;
    x1 = s1.0 + counter_clockwise.0;
    x2 = s2.0 + counter_clockwise.0;
    if y1 >= 0 && y1 < (map.len() - 1) as i32 && y2 >= 0 && y2 < (map.len() - 1) as i32 {
        let row1: Vec<char> = map[y1 as usize].chars().collect();
        let row2: Vec<char> = map[y2 as usize].chars().collect();
        if x1 >= 0 && x1 < row1.len() as i32 && x2 >= 0 && x2 < row2.len() as i32 {
            if row1[x1 as usize] == '#' && row2[x2 as usize] == '#' {
                let p1=(s1.0,s1.1);
                let p2=(s2.0,s2.1);
                let p3=(x1,y1);
                let p4=(x2,y2);
                let mut square=[p1,p2,p3,p4];
                square.sort();
                let square_formated = format!(
                    "p1:{:?}/{:?}p2:{:?}/{:?}p3:{:?}/{:?}p4:{:?}/{:?}",
                    square[0].0,square[0].1,square[1].0,square[1].1,square[2].0,square[2].1,square[3].0,square[3].1
                );
                squares.insert(square_formated);
            }
        }
    }
    squares
}

#[cfg(test)]
mod tests {
    use super::*;
    use test_case::test_case;
    #[test_case("#...#
.....
.....
.....
#...#
",1;"example 1")]
    #[test_case(".#...
....#
.....
#....
...#.
",1;"example 2")]
    #[test_case("..#..
.....
#...#
.....
..#..
",1;"example 3")]
    #[test_case("....#..
.......
#......
.......
......#
.......
..#....
",1;"example 4")]
    #[test_case("#..#..#
.......
.......
#..#..#
.......
.......
#..#..#
",6;"example 5")]
    #[test_case("#######
#######
#######
#######
#######
#######
#######
",196;"example 6")]
    fn day3_p2_test_example_should_be_one(map: &str, result: i32) {
        assert_eq!(count_squares(map), result)
    }
}
