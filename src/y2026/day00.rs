extern crate helpf;

mod a;
mod b;

static DAY: &str = "day00";

pub fn solve() {
    let input_path = format!("./input/{}", DAY);
    let input = parse_input(&input_path);
    println!("{}::a: {}", DAY, a::a_testable(&input));
    println!("{}::b: {}", DAY, b::b_testable(&input));
}

fn parse_input(input_path: &String) -> i64 {
    if let Ok(lines) = helpf::read_lines(input_path) {
        for line in lines {
            match line {
                Ok(l) => {
                    if l.is_empty() { continue; }
                },
                Err(e) => println!("Err reading line in {}: {:?}", DAY, e),
            }
        }

    } else {
        println!("cant open file in {}", DAY);
    };

    0
}

#[cfg(test)]
mod test {
    use super::*;
    
    #[test]
    fn a() {
        let input = 0;
        assert_eq!(a::a_testable(&input), 0);
    }

    #[test]
    fn b() {
        let input = 0;
        assert_eq!(b::b_testable(&input), 0);
    }
}
