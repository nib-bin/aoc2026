use std::collections::{HashMap, HashSet};

pub fn a_testable(input: &Vec<String>) -> i64 {
    let mut instructions:i64 = 0;

    for barcode in input {
        let chars: Vec<(usize, char)> = barcode.chars().enumerate().collect();
        let mut used_chars: HashMap<(usize, char), Vec<usize>> = HashMap::new(); 
        let mut cs: HashSet<char> = HashSet::new();

        for (i, c) in chars.iter() {
            match c {
                '?' => (),
                _ => {
                    used_chars.entry((*i, *c)).or_insert(vec![]);
                    cs.insert(*c);
                }
            }
        }
        if cs.len() <= 1 {
            instructions += 1;
            continue;
        }


        for (i, c) in chars {
            // if not ?, find all possible positions. if i is x check all multiples of x
            match c {
                '?' => {
                },
                _ => {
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
        
        for i in 0..10 {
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
        }
    }

    instructions as i64
}
