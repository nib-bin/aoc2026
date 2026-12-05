use std::collections::HashMap;

pub fn b_testable(input: &Vec<String>) -> i64 {
    let mut instructions:i64 = 0;
    let mut barcode: String = String::new();

    for s in input {
        barcode.push_str(s);
    }

    let mut used_chars: HashMap<(usize, char), Vec<usize>> = HashMap::new(); 

    for (i, c) in barcode.chars().enumerate() {
        // if not ?, find all possible positions. if i is x check all multiples of x
        match c {
            '?' => {
            },
            _ => {
                used_chars.entry((i, c)).or_insert(vec![]);

                for shortest_set in 2..=barcode.len() {
                    let pos_in_key = i % shortest_set;
                    let mut can_have_pos = true;
                    for p in (pos_in_key..barcode.len()).step_by(shortest_set) {
                        let bc = barcode.chars().nth(p).unwrap();
                        if !(bc == '?' || bc == c) {
                            can_have_pos = false;
                            break;
                        }
                    }

                    if can_have_pos {
                        used_chars.entry((i, c)).and_modify(|vec| vec.push(shortest_set));
                    } 
                }
            }
        }
    }

    let mut i = 0;
    loop {
        let mut contains = true;
        for (_, shortest_set) in used_chars.iter_mut() {
            shortest_set.sort();

            if !shortest_set.contains(&i) {
                contains = false;
                break;
            }
        }
        if contains {
            instructions += i as i64;
            break;
        }
        i += 1;
    }

    instructions
}
