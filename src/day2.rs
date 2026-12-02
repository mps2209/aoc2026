use crate::read_input::read_input;
use std::collections::HashMap;

pub fn day2(file_path: &str) {
    let program = read_input(file_path);
    for line in program.lines(){
        let mut distance = 0;
        let mut current = 'r';
        for c in line.chars() {
            distance += calculate_distance(current, c);
            current = c;
        }
        println!("total distance of program {:?} is: {:?}", line, distance);
    }

}

fn calculate_distance(current: char, next: char) -> i32 {
    let mut waypoints = HashMap::new();
    waypoints.insert('r', 1);
    waypoints.insert('o', 2);
    waypoints.insert('y', 3);
    waypoints.insert('g', 4);
    waypoints.insert('b', 5);
    waypoints.insert('v', 6);

    let current_pos = waypoints.get(&current).copied().unwrap_or(0);
    let next_pos = waypoints.get(&next).copied().unwrap_or(0);
    if current_pos == next_pos {
        6;
    }
    if next_pos > current_pos {
        next_pos - current_pos
    } else {
        (6-current_pos)+ next_pos
    }
}
