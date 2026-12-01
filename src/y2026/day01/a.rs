use std::collections::HashMap;
use super::parse_input;

pub fn a_testable(input_path: &String) -> i64 {
    let input = parse_input(input_path);
    let mut map: HashMap<i64, i64> = HashMap::new();

    for i in input {
        let n = map.entry(i).or_insert(0);
        *n += 1;
    }
    
    let mut keyvals: Vec<(i64, i64)> = Vec::new();
    for (k, v) in map.iter() {
        keyvals.push((*k, *v));
    }

    keyvals.sort_by(|a, b| b.1.cmp(&a.1));

    let mut result = 1;
    for i in 0..3 {
        result *= keyvals[i].0;
    }

    result
}
