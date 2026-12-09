use super::*;

pub fn b_testable(seed: &Seed) -> String {
    let padding: usize = 100000000000000;
    let target_len = seed.passwd_start + padding;

    // nth triangle number: n(n+1) ~= 100000000000000....
    //                        2

     

    seed.seed.clone()
}
