extern crate helpf;

mod a;
mod b;

static DAY: &str = "day01";

pub fn solve() {
    let input = parse_input(&format!("./input/{}", DAY));
    
    println!("{}::a: {}", DAY, a::a_testable(&input));
    println!("{}::b: {}", DAY, b::b_testable(&input));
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
        let input = vec![57, 57, 55, 57, 76, 78, 57, 45, 43, 78, 43, 76, 43, 78, 57, 45, 57, 76, 43, 43, 76];
        assert_eq!(a::a_testable(&input), 186276);
    }

    #[test]
    fn b() {
        let input = vec![57, 57, 55, 57, 76, 78, 57, 45, 43, 78, 43, 76, 43, 78, 57, 45, 57, 76, 43, 43, 76];
        assert_eq!(b::b_testable(&input), 193050);
    }
}
