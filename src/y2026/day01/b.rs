use super::parse_input;

pub fn b_testable(input_path: &String) -> i64 {
    let zero = parse_input(input_path);

    zero.len() as i64
}
