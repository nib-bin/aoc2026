extern crate helpf;

use std::collections::{HashMap, HashSet};

mod a;
mod b;

static DAY: &str = "day06";

pub fn solve() {
    let input_path = format!("./input/{}", DAY);
    let input = parse_input(&input_path);
    println!("{}::a: {}", DAY, a::a_testable(&input));
    println!("{}::b: {}", DAY, b::b_testable(&input));
}

fn parse_input(input_path: &String) -> HashMap<i64, HashSet<i64>> {
    let mut lights: HashMap<i64, HashSet<i64>> = HashMap::new();
    if let Ok(lines) = helpf::read_lines(input_path) {
        for line in lines {
            match line {
                Ok(l) => {
                    if l.is_empty() { continue; }

                    let mut split = l.split('-');
                    let id = split.next().unwrap().parse::<i64>().unwrap();
                    let connected: HashSet<i64> = split.next().unwrap().split(',').map(|e| e.parse::<i64>().unwrap()).collect();

                    let li = lights.entry(id).or_insert(HashSet::new());
                    let mut set: HashSet<i64> = HashSet::new();
                    for n in li.union(&connected) {
                        set.insert(*n);
                    }

                    *li = set.clone();
                    if set.len() > 4 { println!("Set too long: {:?}", set); }
                    for s in set.iter() {
                        let mut new: HashSet<i64> = HashSet::new();
                        new.insert(id.clone());
                        lights.entry(*s).and_modify(|e|{ e.insert(id); }).or_insert(new);
                    }
                },
                Err(e) => println!("Err reading line in {}: {:?}", DAY, e),
            }
        }

    } else {
        println!("cant open file in {}", DAY);
    };

    lights
}

#[cfg(test)]
mod test {
    use super::*;
    
    #[test]
    fn a() {
        let mut input: HashMap<i64, HashSet<i64>> = HashMap::new();
        input.entry(1).or_insert(HashSet::from([4,6,3]));
        input.entry(2).or_insert(HashSet::from([9,5]));
        input.entry(3).or_insert(HashSet::from([1,8]));
        input.entry(4).or_insert(HashSet::from([1,9]));
        input.entry(5).or_insert(HashSet::from([7,6,2]));
        input.entry(6).or_insert(HashSet::from([9,8,1,5]));
        input.entry(7).or_insert(HashSet::from([8,5]));
        input.entry(8).or_insert(HashSet::from([3,6,7]));
        input.entry(9).or_insert(HashSet::from([2,4,6]));
        assert_eq!(a::a_testable(&input), 6);
    }

    #[test]
    fn b() {
        let input = HashMap::new();
        assert_eq!(b::b_testable(&input), 0);
    }
}
