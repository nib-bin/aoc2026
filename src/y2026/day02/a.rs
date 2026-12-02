pub fn a_testable(input: &String) -> i64 {
    let waypoints = String::from("roygbv");

    let mut current_char = 'r'; 

    let mut total = 0;
    for ch in input.chars() {
        let current = waypoints.find(current_char).unwrap() as i64;
        let next = waypoints.find(ch).unwrap() as i64;

        if next - current > 0 {
            total += next - current;
        } else if next == current {
            total += waypoints.len() as i64;
        } else {
            total += (waypoints.len()as i64 - current) + next;
        }

        current_char = ch;
    }

    total as i64
}
