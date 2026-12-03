use std::collections::HashSet;

pub fn b_testable(input: &HashSet<(i64, i64)>, max: (i64, i64)) -> i64 {
    let mut squares = 0;

    for tree in input.iter() {
        for x in 1..=(max.0 - tree.0) {
            if input.contains(&(tree.0 + x, tree.1)) 
            && input.contains(&(tree.0, tree.1 + x))
            && input.contains(&(tree.0 + x, tree.1 + x)) {
                squares += 1;
            } 

            for y in 1..=(max.1 - tree.1) {
                if input.contains(&(tree.0 + x, tree.1 + y)) 
                && input.contains(&(tree.0 + x - y, tree.1 + y + x))
                && input.contains(&(tree.0 + x - y - x, tree.1 + y + x - y)) {
                    squares += 1;
                }
            }
        }
    }

    squares
}
