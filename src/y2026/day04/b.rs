
pub fn b_testable(input: &Vec<String>) -> i64 {
    let mut instructions:i64 = 0;
    let mut barcode: String = String::new();

    for s in input {
        barcode.push_str(s);
    }

    'outer: for i in 1..barcode.len() {
        
        let prev = &barcode[0..i];

        
        for j in (i..barcode.len()).step_by(prev.len()) {
            let length = barcode.len().min(j+prev.len());
            for (i, c) in barcode[j..length].chars().enumerate() {
                match c {
                    '?' => (),
                    _ => {
                        let ch = prev.chars().nth(i).unwrap();
                        if ch != '?' && ch != c {
                            continue 'outer;
                        }
                    }
                }

            }
        }

        instructions += i as i64;
        break;
    }

    instructions
}
