use std::collections::HashSet;

use super::Button;

pub fn a_testable(input: &Vec<Button>) -> i64 {
    let mut numbers: HashSet<i64> = HashSet::new();

    let length = input.len();
    for i in 0..length {
        for j in 0..length {
            for k in 0..length {
                let mut value: i64 = 0;
                input[i].press(&mut value);
                input[j].press(&mut value);
                input[k].press(&mut value);
                numbers.insert(value);
            }
        }
    }

    numbers.iter().sum()
}
