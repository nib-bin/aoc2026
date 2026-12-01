use std::collections::HashMap;

pub fn b_testable(input: &Vec<i64>) -> i64 {
    let mut map: HashMap<i64, i64> = HashMap::new();

    for i in input {
        let n = map.entry(*i).or_insert(0);
        *n += 1;
    }
    
    let mut keyvals: Vec<_> = map.iter().collect();

    keyvals.sort_by(|a, b| a.1.cmp(&b.1));

    let mut result = 1;
    for i in 0..3 {
        result *= keyvals[i].0;
    }

    result
}
