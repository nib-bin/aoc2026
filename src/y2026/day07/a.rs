use std::collections::HashMap;
use num::integer::div_ceil;
use super::*;

pub fn a_testable(input: &Vec<Instruction>) -> (i64, i64) {
    let mut coordinates: HashMap<String, Coordinates> = HashMap::new();
    let mut to_find: Vec<String> = Vec::new();
    to_find.push("SHOVEL".to_string());

    while !to_find.is_empty() {
        let next = to_find.pop().unwrap();
        for i in input.iter() {
            match i {
                Instruction::DistanceFrom(id, (dist_x, dist_y), b) => {
                    if *id != next { continue; }
                    if coordinates.contains_key(b) {
                        let bc = coordinates.get(b).unwrap();
                        let idc = Coordinates {
                            x: bc.x + dist_x,
                            y: bc.y + dist_y
                        };

                        coordinates.insert(id.to_owned(), idc);
                    } else {
                        to_find.push(next.clone());
                        to_find.push(b.to_owned())
                    }
                    break;
                },
                Instruction::Position(loc) => {
                    if *loc.id != next { continue; }
                    coordinates.insert(loc.id.clone(), loc.position.clone());
                },
                Instruction::Between(id, a, b) => {
                    if *id != next { continue; }
                    if coordinates.contains_key(a) && coordinates.contains_key(b) {
                        let ac = coordinates.get(a).unwrap();
                        let bc = coordinates.get(b).unwrap();
                        let idc = Coordinates {
                            x: div_ceil(ac.x + bc.x, 2),
                            y: div_ceil(ac.y + bc.y, 2),
                        };

                        coordinates.insert(id.to_owned(), idc);
                        break;
                    }
                    to_find.push(next.clone());
                    if !coordinates.contains_key(a) {
                        to_find.push(a.clone());
                    } 
                    if !coordinates.contains_key(b) {
                        to_find.push(b.clone());
                    } 
                    break;
                }
            }
        }
    }

    let shovel = coordinates.get("SHOVEL");
    match shovel {
        Some(s) => (s.x, s.y),
        None => (0,0)
    }
}
