extern crate helpf;

mod a;
mod b;

static DAY: &str = "day05";

#[derive(Debug)]
enum Button {
    Append(i64),
    Multiply(i64),
    DivideFloor(i64),
    Replace(i64, i64),
    Octal,
    BackSpace,
}

impl Button {
    fn press(&self, value: &mut i64) {
        match self {
            Button::Append(this) => {
                let mut v = value.to_string();
                v.push_str(&this.to_string());
                *value = v.parse::<i64>().unwrap();
            },
            Button::Multiply(n) => {
                *value *= n;
            },
            Button::DivideFloor(n) => {
                *value /= n;
            },
            Button::Replace(this, with) => {
                let s = value.to_string().replace(&this.to_string(), &with.to_string());
                *value = s.parse::<i64>().unwrap();
            },
            Button::Octal => {
                *value = format!("{:o}", value).parse::<i64>().unwrap();
            },
            Button::BackSpace => {
                let mut s = value.to_string();
                s.pop();

                if s.is_empty() {
                    *value = 0;
                } else {
                    *value = s.parse::<i64>().unwrap();
                }
            },
        }
    } 
}

pub fn solve() {
    let input_path = format!("./input/{}", DAY);
    let input = parse_input(&input_path);
    println!("{}::a: {}", DAY, a::a_testable(&input));
    println!("{}::b: {}", DAY, b::b_testable(&input));
}

fn parse_input(input_path: &String) -> Vec<Button> {
    let mut buttons: Vec<Button> = Vec::new();
    if let Ok(lines) = helpf::read_lines(input_path) {
        for line in lines {
            match line {
                Ok(l) => {
                    if l.is_empty() { continue; }
                    let split = l.split_whitespace();

                    for s in split {
                        if s.contains("*") {
                            let v = s.chars().nth(2).unwrap().to_digit(10).unwrap() as i64;
                            let b = Button::Multiply(v);

                            buttons.push(b);
                        } else if s.contains("/") {
                            let v = s.chars().nth(2).unwrap().to_digit(10).unwrap() as i64;
                            let b = Button::DivideFloor(v);

                            buttons.push(b);
                        } else if s.contains("->") {
                            let from = s.chars().nth(1).unwrap().to_digit(10).unwrap() as i64;
                            let to = s.chars().nth(4).unwrap().to_digit(10).unwrap() as i64;
                            let b = Button::Replace(from, to);

                            buttons.push(b);
                        } else if s.contains("oct") {
                            buttons.push(Button::Octal);
                        } else if s.contains("bksp") {
                            buttons.push(Button::BackSpace);
                        } else {
                            let v = s.chars().nth(1).unwrap().to_digit(10).unwrap() as i64;
                            buttons.push(Button::Append(v));
                        }
                    }
                },
                Err(e) => println!("Err reading line in {}: {:?}", DAY, e),
            }
        }

    } else {
        println!("cant open file in {}", DAY);
    };

    buttons
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn octal() {
        let b = Button::Octal;
        let mut value = 123;

        b.press(&mut value);

        assert_eq!(value, 173);

        b.press(&mut value);
        assert_eq!(value, 255);
    }
    
    #[test]
    fn a() {
        let mut input = Vec::new();
        input.push(Button::Append(9));
        input.push(Button::Multiply(9));
        input.push(Button::DivideFloor(2));
        input.push(Button::Replace(1,9));
        input.push(Button::Octal);
        input.push(Button::BackSpace);

        assert_eq!(a::a_testable(&input), 4268);
    }

    #[test]
    fn b() {
        let mut input = Vec::new();
        input.push(Button::Append(9));
        input.push(Button::Multiply(9));
        input.push(Button::DivideFloor(2));
        input.push(Button::Replace(1,9));
        input.push(Button::Octal);
        input.push(Button::BackSpace);

        assert_eq!(b::b_testable(&input), 35332647);
    }
}
