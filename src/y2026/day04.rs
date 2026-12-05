extern crate helpf;

mod a;
mod b;

static DAY: &str = "day04";

pub fn solve() {
    let input_path = format!("./input/{}", DAY);
    let input = parse_input(&input_path);
    println!("{}::a: {}", DAY, a::a_testable(&input));
    println!("{}::b: {}", DAY, b::b_testable(&input));
}

fn parse_input(input_path: &String) -> Vec<String> {
    let mut input: Vec<String> = Vec::new();
    if let Ok(lines) = helpf::read_lines(input_path) {
        for line in lines {
            match line {
                Ok(l) => {
                    if l.is_empty() { continue; }
                    input.push(l);
                },
                Err(e) => println!("Err reading line in {}: {:?}", DAY, e),
            }
        }

    } else {
        println!("cant open file in {}", DAY);
    };

    input
}

#[cfg(test)]
mod test {
    use super::*;
    
    #[test]
    fn a() {
        let input = vec![
            "rgbrgbrgbr".to_owned(),
            "?rv".to_owned(),
            "o??v???y".to_owned(),
            "??bg?v??".to_owned(),
            "??b?????".to_owned(),
            "???".to_owned(),
            "r?o".to_owned(),
            "yog??ro".to_owned(),
            "o??orbr?".to_owned(),
            "vrb?b?b?".to_owned(),
            "??????r".to_owned(),
            "?o".to_owned(),
            "y??y???".to_owned(),
        ];
        assert_eq!(a::a_testable(&input), 43);
    }

    #[test]
    fn b() {
        let input = vec![
            "rro??".to_string(),
            "?g".to_string(),
            "?g???".to_string(),
            "??r?????".to_string(),
            "??g?".to_string(),
            "??".to_string(),
            "yy?v?o".to_string(),
            "???v".to_string(),
            "b?g??".to_string(),
            "?y??v?or".to_string(),
            "????r?o".to_string(),
            "??".to_string(),
            "?????".to_string(),
            "?r??v?r".to_string(),
        ];
        assert_eq!(b::b_testable(&input), 16);
    }
}
