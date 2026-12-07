use crate::read_input::read_input;
use std::collections::HashMap;

pub fn day4p2(file_path: &str) {
    let qrcodes = read_input(file_path);
    let mut barcode:String=String::new();
    for line in qrcodes.lines() {
        barcode+=line
    }
    println!("sum of instructions is: {:?}", count_instructions(&*barcode));
}
fn count_instructions(barcode: &str) -> i32 {
    println!("checking barcode length :{:?}",barcode.len());
    let chars: Vec<char> = barcode.chars().collect();
    for i in 1..barcode.len() {
        println!("checking instruction length :{:?}",i);
        let mut colors: HashMap<i32, char> = HashMap::new();
        for j in 0..barcode.len(){
            let key = j as i32 % i as i32;
            if colors.contains_key(&key) {
                println!("checking match{:?} vs {:?}",chars[j],colors[&key]);
                if colors[&key] == '?' {
                    colors.insert(key, chars[j]);
                } else {
                    if chars[j] != '?' && chars[j] != colors[&key] {
                        println!("didnt match, breaking");
                        break;
                    }
                }
            } else {
                colors.insert(key, chars[j]);
            }
            if j == barcode.len() - 1 {
                print!("found match with length :{:?}",i);
                return i as i32;
            }
        }
    }
    barcode.len() as i32
}

#[cfg(test)]
mod tests {
    use super::*;
    use test_case::test_case;
    #[test_case("rgbrgbrgbr",3;"rgbrgbrgbr eq 3")]
    #[test_case("?rv",2;"?rv eq 2")]
    #[test_case("o??v???y",5;"o??v???y eq 5")]
    #[test_case("??bg?v??",4;"??bg?v?? eq 4")]
    #[test_case("??b?????",1;"??b????? eq 1")]
    #[test_case("???",1;"??? eq 1")]
    #[test_case("r",1;"r eq 1")]
    #[test_case("?",1;"? eq 1")]
    #[test_case("rg",2;"rg eq 2")]
    #[test_case("rr",1;"rr eq 1")]
    #[test_case("rgb",3;"rgb eq 3")]
    #[test_case("rgbr",3;"rgbr eq 3")]
    #[test_case("rgrgrg",2;"rgrgrg eq 2")]
    #[test_case("rgrgr",2;"rgrgr eq 2")]
    #[test_case("rrrrrg",6;"rrrrrg eq 6")]
    #[test_case("grrrrr",6;"grrrrr eq 6")]
    #[test_case("r?????g",4;"r?????g eq 4")]
    #[test_case("r?g?b?",3;"r?g?b? eq 3")]
    #[test_case("?r?g",3;"?r?g eq 3")]
    #[test_case("?g?r?g",3;"?g?r?g eq 3")]
    #[test_case("??r??g",2;"??r??g eq 2")]
    #[test_case("rg?rg?rg?",3;"rg?rg?rg? eq 3")]
    #[test_case("r?g?r?",3;"r?g?r? eq 3")]
    #[test_case("?gr?gr?",3;"?gr?gr? eq 3")]
    #[test_case("???g???r",3;"???g???r eq 3")]
    #[test_case("ovyvoovy",5;"ovyvoovy eq 5")]
    #[test_case("bvbgbvbg",4;"bvbgbvbg eq 4")]
    #[test_case("",0;"empty eq 0")]

    fn day4_p1(barcode: &str, result: i32) {
        assert_eq!(count_instructions(barcode), result)
    }
    #[test_case("rgbrgbrgbr
?rv
o??v???y
??bg?v??
??b?????
???
",16;"rgbrgbrgbr,?rv,o??v???y,??bg?v??,??b?????,??? eq 16")]
    #[test_case("r
g
",2;"r,g eq 2")]
    #[test_case("rg
r?
?
",4;"rg,r?,? eq 4")]
    fn day4_sum(qrcodes:&str,result: i32){
        let mut sum=0;
        for line in qrcodes.lines() {
            sum += count_instructions(line);
        }
        assert_eq!(sum, result)

    }

}
