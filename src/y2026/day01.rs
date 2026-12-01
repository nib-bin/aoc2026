extern crate helpf;

mod a;
mod b;

static DAY: &str = "day01";

pub fn solve() {
    let input_path = format!("./input/{}", DAY);
    println!("{}::a: {}", DAY, a::a_testable(&input_path));
    println!("{}::b: {}", DAY, b::b_testable(&input_path));
}

fn parse_input(input_path: &String) -> Vec<i64> {
    let mut input: Vec<i64> = Vec::new();
    if let Ok(lines) = helpf::read_lines(input_path) {
        for line in lines {
            match line {
                Ok(l) => {
                    if l.is_empty() { continue; }

                    match l.parse::<i64>() {
                        Ok(num) => {
                            input.push(num);
                        },
                        Err(e) => println!("{}", e),
                    }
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
        assert_eq!(a::a_testable(&format!("./input/{}test", DAY)), 186276);
    }

    #[test]
    fn b() {
        assert_eq!(b::b_testable(&format!("./input/{}test", DAY)), 193050);
    }
}
