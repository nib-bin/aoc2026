use std::collections::HashSet;

use super::Button;

fn press_b(buttons: &Vec<Button>, value: i64, values: &mut HashSet<i64>) {
    for b in buttons.iter() {
        let mut v = value.clone();

        b.press(&mut v);

        if v.to_string().len() <= 4 {
            if values.insert(v) {
                press_b(buttons, v, values);
            }
        }
    }
}

pub fn b_testable(input: &Vec<Button>) -> i64 {
    let mut numbers: HashSet<i64> = HashSet::new();

    press_b(&input, 0, &mut numbers);

    numbers.iter().sum()
}
