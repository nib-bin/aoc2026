use std::collections::HashSet;

extern crate helpf;

mod a;
mod b;

static DAY: &str = "day03";

pub fn solve() {
    let input_path = format!("./input/{}", DAY);
    let input = parse_input(&input_path);
    println!("{}::a: {}", DAY, a::a_testable(&input.0, input.1));
    println!("{}::b: {}", DAY, b::b_testable(&input.0, input.1));
}

fn parse_input(input_path: &String) -> (HashSet<(i64, i64)>, (i64, i64)) {
    let mut trees: HashSet<(i64, i64)> = HashSet::new();
    let mut max: (i64, i64) = (0, 0);

    if let Ok(lines) = helpf::read_lines(input_path) {
        for (i, line) in lines.enumerate() {
            let y = i as i64;
            match line {
                Ok(l) => {
                    if l.is_empty() { continue; }
                    for (j, ch) in l.chars().enumerate() {
                        if ch == '#' {
                            let x = j as i64;
                            trees.insert((x, y));
                            if x > max.0 { max.0 = x; }
                            if y > max.1 { max.1 = y; }
                        }
                    }
                },
                Err(e) => println!("Err reading line in {}: {:?}", DAY, e),
            }
        }

    } else {
        println!("cant open file in {}", DAY);
    };

    (trees, max)
}

#[cfg(test)]
mod test {
    use super::*;
    
    #[test]
    fn a() {
        let mut input = vec![(0, 0), (4, 0), (0, 4), (4, 4)];
        let mut set: HashSet<(i64, i64)> = HashSet::new();
        for i in input { set.insert(i); }
        assert_eq!(a::a_testable(&set, (4, 4)), 1);

        input = vec![
            (0, 0), (2, 0), (3, 0), (4, 0),
            (1, 1), (2, 1), (4, 1), 
            (0, 2), (1, 2), (3, 2), (4, 2),
            (1, 3), (3, 3),
            (1, 4), (2, 4), (4, 4),
        ];
        set.drain();
        for i in input { set.insert(i); }
        assert_eq!(a::a_testable(&set, (4, 4)), 1);

        input = vec![
            (0, 0), (3, 0), 
            (1, 1), (2, 1),
            (1, 2), (2, 2),
            (0, 3), (3, 3),
        ];
        set.drain();
        for i in input { set.insert(i); }
        assert_eq!(a::a_testable(&set, (3, 3)), 2);

        input = vec![
            (1, 0), (2, 0), 
            (1, 1), (2, 1), (4, 1),
            (0, 3), (2, 3), (3, 3),
            (2, 4), (3, 4)
        ];
        set.drain();
        for i in input { set.insert(i); }
        assert_eq!(a::a_testable(&set, (4, 4)), 2);

        input = vec![
            (0, 0), (2, 0), (4, 0),
            (0, 2), (2, 2), (4, 2),
            (0, 4), (2, 4), (4, 4),
        ];
        set.drain();
        for i in input { set.insert(i); }
        assert_eq!(a::a_testable(&set, (4, 4)), 5);

        input = vec![
            (0, 0), (1, 0), (2, 0), (3, 0), (4, 0), 
            (0, 1), (1, 1), (2, 1), (3, 1), (4, 1), 
            (0, 2), (1, 2), (2, 2), (3, 2), (4, 2), 
            (0, 3), (1, 3), (2, 3), (3, 3), (4, 3), 
            (0, 4), (1, 4), (2, 4), (3, 4), (4, 4), 
        ];
        set.drain();
        for i in input { set.insert(i); }
        assert_eq!(a::a_testable(&set, (4, 4)), 30);
    }

    #[test]
    fn b() {
        let mut input = vec![
            (1, 0),
            (4, 1),
            (0, 3),
            (3, 4),
        ];
        let mut set: HashSet<(i64, i64)> = HashSet::new();
        for i in input { set.insert(i); }
        assert_eq!(b::b_testable(&set, (4, 4)), 1);

        input = vec![
            (0, 0), (1, 0), (2, 0), (3, 0), (4, 0), (5, 0), (6, 0),
            (0, 1), (1, 1), (2, 1), (3, 1), (4, 1), (5, 1), (6, 1),
            (0, 2), (1, 2), (2, 2), (3, 2), (4, 2), (5, 2), (6, 2),
            (0, 3), (1, 3), (2, 3), (3, 3), (4, 3), (5, 3), (6, 3),
            (0, 4), (1, 4), (2, 4), (3, 4), (4, 4), (5, 4), (6, 4),
            (0, 5), (1, 5), (2, 5), (3, 5), (4, 5), (5, 5), (6, 5),
            (0, 6), (1, 6), (2, 6), (3, 6), (4, 6), (5, 6), (6, 6),
        ];
        let mut set: HashSet<(i64, i64)> = HashSet::new();
        for i in input { set.insert(i); }
        assert_eq!(b::b_testable(&set, (6, 6)), 196);

        input = vec![
            (2, 0),
            (4, 1),
            (1, 2), (6, 2),
            (3, 3),
            (0, 4), (5, 4),
            (2, 5),
            (4, 6)
        ];
        let mut set: HashSet<(i64, i64)> = HashSet::new();
        for i in input { set.insert(i); }
        assert_eq!(b::b_testable(&set, (6, 6)), 6);
    }
}
