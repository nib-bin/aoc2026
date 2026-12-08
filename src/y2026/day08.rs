extern crate helpf;

mod a;
mod b;

static DAY: &str = "day08";

#[derive(Debug)]
struct Seed {
    seed: String,
    passwd_start: usize,
    passwd_len: usize,
}

pub fn solve() {
    let input_path = format!("./input/{}", DAY);
    let input = parse_input(&input_path);
    println!("{}::a: {}", DAY, a::a_testable(&input));
    println!("{}::b: {}", DAY, b::b_testable(&input));
}

fn parse_input(input_path: &String) -> Seed {
    let mut seed: Seed = Seed { seed: String::new(), passwd_start: 0, passwd_len: 0 };
    if let Ok(lines) = helpf::read_lines(input_path) {
        for line in lines {
            match line {
                Ok(l) => {
                    if l.is_empty() { continue; }

                    if l.contains("Seed") {
                        let split = l.split_ascii_whitespace().collect::<Vec<_>>();
                        seed.seed = split[1].to_string();
                    } else if l.contains("start") {
                        let split = l.split_ascii_whitespace().collect::<Vec<_>>();
                        seed.passwd_start = split[2].parse::<usize>().unwrap() - 1;
                    } else if l.contains("length") {
                        let split = l.split_ascii_whitespace().collect::<Vec<_>>();
                        seed.passwd_len = split[2].parse::<usize>().unwrap();
                    }
                },
                Err(e) => println!("Err reading line in {}: {:?}", DAY, e),
            }
        }

    } else {
        println!("cant open file in {}", DAY);
    };

    seed
}

#[cfg(test)]
mod test {
    use super::*;
    
    #[test]
    fn a() {
        let input = Seed {
            seed: "abcde".to_string(),
            passwd_start: 59,
            passwd_len: 8
        };

        assert_eq!(a::a_testable(&input), "dceacbed");
    }

    #[test]
    fn b() {
        let input = Seed {
            seed: "abcde".to_string(),
            passwd_start: 59,
            passwd_len: 8
        };

        assert_eq!(b::b_testable(&input), "edebcaac");
    }
}
