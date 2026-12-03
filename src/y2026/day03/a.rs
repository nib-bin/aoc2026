use std::collections::HashSet;

pub fn a_testable(input: &HashSet<(i64, i64)>, max: (i64, i64)) -> i64 {
    let mut squares = 0;

    for tree in input.iter() {
        for x in 1..=(max.0 - tree.0) {
            if input.contains(&(tree.0 + x, tree.1)) 
            && input.contains(&(tree.0, tree.1 + x))
            && input.contains(&(tree.0 + x, tree.1 + x)) {
                squares += 1;
            } 
        }
    }

    squares
}
