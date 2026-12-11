use std::collections::HashSet;

pub fn day5() {
    let input = "[bksp] [2] [9] [0->4] [*9] [/2] [oct] [*6] [1->9]";
    let buttons = input.split(" ");
    let mut numbers: HashSet<u32> = HashSet::new();

    for button in buttons.clone() {
        let mut time=0;
        time=press_button(button,time);
        numbers.insert(time);
        for button in buttons.clone(){
            let mut copied_time=time;
            copied_time=press_button(button,copied_time);
            numbers.insert(copied_time);
            for button in buttons.clone(){
                let mut another_copied_time=copied_time;
                another_copied_time=press_button(button,another_copied_time);
                numbers.insert(another_copied_time);
            }
        }
    }
    let mut sum =0;
    let mut sorted:Vec<u32>=numbers.into_iter().collect::<Vec<_>>();
    sorted.sort();
    for time in sorted{
        println!("Possible time {:?}",time);
        sum+=time;
    }
    println!("sum of all this numbers is: {:?}",sum)
}

fn press_button(button: &str, time: u32) -> u32 {
    match button {
        "[bksp]" => bksp(time),
        "[2]" => a(2, time),
        "[9]" => a(9, time),
        "[0->4]" => a_to_b(0, 4, time),
        "[*9]" => a_star(9, time),
        "[/2]" => a_dash(2, time),
        "[oct]" => oct(time),
        "[*6]" => a_star(6, time),
        "[1->9]" => a_to_b(1, 9, time),
        _ => time,
    }
}
fn a(number: u32, time: u32) -> u32 {
    if time == 0 {
        number
    } else {
        time * 10 + number
    }
}
fn a_star(number: u32, time: u32) -> u32 {
    time * number
}
fn a_dash(number: u32, time: u32) -> u32 {
    time / number
}
fn a_to_b(a: u32, b: u32, time: u32) -> u32 {
    let mut new_time:String = String::new();
    let chars:Vec<char>= time.to_string().chars().collect();
    for c in chars{
        if c.to_digit(10).unwrap() == a{
            new_time+=&b.to_string()
        }else{
            new_time.push(c)
        }
    }
    new_time.parse::<u32>().unwrap()
}
fn oct(time: u32) -> u32 {
    format!("{time:o}").parse::<u32>().unwrap()
}
fn bksp(time: u32) -> u32 {
    if time < 10 {
        return 0;
    }
    time / 10
}
#[cfg(test)]
mod tests {
    use super::*;
    use test_case::test_case;
    #[test_case(3,0,3;"0 then 3 eq 3")]
    #[test_case(3,3,33;"3 then 3 eq 33")]
    fn a_test(number: u32, time: u32, result: u32) {
        assert_eq!(a(number, time), result)
    }
    #[test_case(11,0,0;"0 then *11 eq 0")]
    #[test_case(11,123,1353;"123 then *11 eq 1353")]
    fn a_star_test(number: u32, time: u32, result: u32) {
        assert_eq!(a_star(number, time), result)
    }
    #[test_case(7,118,16;"118 then /7 eq 16")]
    #[test_case(7,16,2;"16 then /7 eq 1353")]
    fn a_dash_test(number: u32, time: u32, result: u32) {
        assert_eq!(a_dash(number, time), result)
    }
    #[test_case(26,2;"26 then bksp eq 2")]
    #[test_case(2,0;"2 then bksp eq 0")]
    fn bksp_test(time: u32, result: u32) {
        assert_eq!(bksp(time), result)
    }
    #[test_case(1,8,101,808;"101 then 1->8 eq 808")]
    #[test_case(0,8,0,8;"0 then 0->8 eq 8")]
    fn a_to_b_test(a: u32, b: u32, time: u32, result: u32) {
        assert_eq!(a_to_b(a, b, time), result)
    }
    #[test_case(123,173;"123 then oct eq 173")]
    #[test_case(173,255;"173 then oct eq 255")]
    fn oct_test(time: u32, result: u32) {
        assert_eq!(oct(time), result)
    }
}
