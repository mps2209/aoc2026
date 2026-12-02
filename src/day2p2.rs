use crate::read_input::read_input;
use std::collections::HashMap;

pub fn day2p2(file_path: &str) {
    let program = read_input(file_path);

    for line in program.lines() {
        let mut distance = 0;
        let mut current = 'r';
        let rs = line.chars().filter(|c| *c == 'r').count() as i32 ;
        let vs = line.chars().filter(|c| *c == 'v').count() as i32 - 1;
        let bs = line.chars().filter(|c| *c == 'b').count() as i32 - 1;
        let gs = line.chars().filter(|c| *c == 'g').count() as i32 - 1;
        let ys = line.chars().filter(|c| *c == 'y').count() as i32 - 1;
        let os = line.chars().filter(|c| *c == 'o').count() as i32 - 1;
        let mut skipped = 0;
        if rs >= 0 {
            distance += rs * 6;
        }
        if vs >= 0 {
            distance += vs * 6;
            distance += 5;
        } else {
            skipped += 1;
        }
        if bs >= 0 {
            distance += bs * 6;
            distance += 5 - skipped;
            skipped=0;
        } else {
            skipped += 1;
        }
        if gs >= 0 {
            distance += gs * 6;
            distance += 5 - skipped;
            skipped=0;

        } else {
            skipped += 1;
        }
        if ys >= 0 {
            distance += ys * 6;
            distance += 5 - skipped;
            skipped=0;

        } else {
            skipped += 1;
        }
        if os >= 0 {
            distance += os * 6;
            distance += 5 - skipped;
            skipped=0;

        }
        println!("total distance of program {:?} is: {:?}", line, distance);
    }
}
