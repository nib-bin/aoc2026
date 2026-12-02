extern crate helpf;

mod a;
mod b;

static DAY: &str = "day02";

pub fn solve() {
    let input_path = format!("./input/{}", DAY);
    let input = parse_input(&input_path);
    println!("{}::a: {}", DAY, a::a_testable(&input));
    println!("{}::b: {}", DAY, b::b_testable(&input));
}

fn parse_input(input_path: &String) -> String {
    if let Ok(lines) = helpf::read_lines(input_path) {
        for line in lines {
            match line {
                Ok(l) => {
                    if l.is_empty() { continue; }
                    return l;
                },
                Err(e) => println!("Err reading line in {}: {:?}", DAY, e),
            }
        }

    } else {
        println!("cant open file in {}", DAY);
    };

    String::new()
}

#[cfg(test)]
mod test {
    use super::*;
    
    #[test]
    fn a() {
        let mut input = String::from("roygbv");
        assert_eq!(a::a_testable(&input), 11);

        input = String::from("vbgyor");
        assert_eq!(a::a_testable(&input), 30);

        input = String::from("vvvvvv");
        assert_eq!(a::a_testable(&input), 35);
    }

    #[test]
    fn b() {
        let input = String::from("rybryb");
        assert_eq!(b::b_testable(&input), 32);

        let input = String::from("vrvbvg");
        assert_eq!(b::b_testable(&input), 33);

        let input = String::from("groovyyoyo");
        assert_eq!(b::b_testable(&input), 55);

        let input = String::from("roygbvroygbvroygbv");
        assert_eq!(b::b_testable(&input), 103);
    }
}
