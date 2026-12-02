pub fn b_testable(input: &String) -> i64 {
    let waypoints = String::from("roygbv");

    let mut rs: i64 = 0;
    let mut os: i64 = 0;
    let mut ys: i64 = 0;
    let mut gs: i64 = 0;
    let mut bs: i64 = 0;
    let mut vs: i64 = 0;

    for ch in input.chars() {
        match ch {
            'r' => rs += 1,
            'o' => os += 1,
            'y' => ys += 1,
            'g' => gs += 1,
            'b' => bs += 1,
            'v' => vs += 1,
            _ => ()
        }
    }

    let mut total = 0;
    let length = waypoints.len() as i64;
    let mut dist = 5;

    total += rs * length;
    if vs != 0 {
        total += dist;
        total += (vs-1) * length;
        dist = 5;
    } else { dist -= 1; }
    if bs != 0 {
        total += dist;
        total += (bs-1) * length;
        dist = 5;
    } else { dist -= 1; }
    if gs != 0 {
        total += dist;
        total += (gs-1) * length;
        dist = 5;
    } else { dist -= 1; }
    if ys != 0 {
        total += dist;
        total += (ys-1) * length;
        dist = 5;
    } else { dist -= 1; }
    if os != 0 {
        total += dist;
        total += (os-1) * length;
    }

    total as i64
}
