extern crate helpf;

mod a;
mod b;

static DAY: &str = "day07";

#[derive(Debug, Clone)]
struct Coordinates {
    x: i64,
    y: i64,
}

#[derive(Debug, Clone)]
struct Location {
    id: String,
    position: Coordinates
}

#[derive(Debug, Clone)]
enum Instruction {
    Position(Location),                         // A is at Coordinates
    DistanceFrom(String, (i64, i64), String),   // A is dist_x, dist_y from B
    Between(String, String, String)                     // A is between B and C. Exactly halfway.
}

pub fn solve() {
    let input_path = format!("./input/{}", DAY);
    let input = parse_input(&input_path);
    println!("{}::a: {:?}", DAY, a::a_testable(&input));
    println!("{}::b: {:?}", DAY, b::b_testable(&input));
}

fn parse_input(input_path: &String) -> Vec<Instruction> {
    let mut instructions: Vec<Instruction> = Vec::new();
    if let Ok(lines) = helpf::read_lines(input_path) {
        for line in lines {
            match line {
                Ok(l) => {
                    if l.is_empty() { continue; }

                    let mut split = l.split_whitespace();
                    let name = split.next().unwrap().to_owned();
                    if l.contains("is at") {
                        let mut coords = split.next_back().unwrap().split(",");
                        let x = coords.next().unwrap().parse::<i64>().unwrap();
                        let y = coords.next().unwrap().parse::<i64>().unwrap();

                        let location = Location { id: name, position: Coordinates { x, y } };
                        let instruction = Instruction::Position(location);
                        instructions.push(instruction);
                    } else if l.contains("is between") {
                        let b = split.next_back().unwrap().to_owned();
                        split.next_back();
                        let a = split.next_back().unwrap().to_owned();

                        let instruction = Instruction::Between(name, a, b);
                        instructions.push(instruction);
                    } else if l.contains("from") {
                        let b = split.next_back().unwrap().to_owned();
                        split.next_back();
                        let mut dist = split.next_back().unwrap().split(",");
                        let dist_x = dist.next().unwrap().parse::<i64>().unwrap();
                        let dist_y = dist.next().unwrap().parse::<i64>().unwrap();

                        let instruction = Instruction::DistanceFrom(name, (dist_x, dist_y), b);
                        instructions.push(instruction);
                    }
                },
                Err(e) => println!("Err reading line in {}: {:?}", DAY, e),
            }
        }

    } else {
        println!("cant open file in {}", DAY);
    };

    instructions
}

#[cfg(test)]
mod test {
    use super::*;
    
    #[test]
    fn a() {
        let input: Vec<Instruction> = vec![
            Instruction::Position(Location { id: "A".to_string(), position: Coordinates {x:10605,y:13707}}),
            Instruction::DistanceFrom("B".to_string(), (17, -161), "A".to_string()),
            Instruction::DistanceFrom("C".to_string(), (-91, 60), "D".to_string()),
            Instruction::Position(Location { id: "E".to_string(), position: Coordinates {x:10379,y:13888}}),
            Instruction::DistanceFrom("G".to_string(), (0, -0), "H".to_string()),
            Instruction::Between("SHOVEL".to_string(), "F".to_string(), "C".to_string()),
            Instruction::Position(Location { id: "F".to_string(), position: Coordinates {x:9960,y:13817}}),
            Instruction::Between("D".to_string(), "E".to_string(), "B".to_string()),
        ];
        assert_eq!(a::a_testable(&input), (10185, 13797));
    }

    #[test]
    fn b() {
        let input: Vec<Instruction> = vec![];
        assert_eq!(b::b_testable(&input), (0,0));
    }
}
