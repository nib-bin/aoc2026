use std::collections::{HashMap, HashSet};

pub fn a_testable(input: &HashMap<i64, HashSet<i64>>) -> i64 {
    let num_lights = input.len();
    let side_len = num_lights.isqrt();

    let mut light_array: Vec<Vec<i64>> = vec![vec![0; side_len]; side_len];
    for light in input.iter() {
        if light.1.len() == 2 {
            light_array[0][0] = *light.0;
            let mut iter = light.1.iter();
            light_array[0][1] = *iter.next().unwrap(); 
            light_array[1][0] = *iter.next().unwrap(); 
            break;
        }
    }


    // fix first edge
    for y in 2..side_len {
        for next in input.get(&light_array[0][y-1]).unwrap().iter() {
            if light_array[0].contains(next) { continue; }
            if input.get(&next).unwrap().len() <= 3 {
                light_array[0][y] = *next;
                break;
            }
        }
    }

    // fix second edge
    for x in 1..side_len-1 {
        for next in input.get(&light_array[x][0]).unwrap().iter() {
            if light_array.iter().fold(false, |a, e| {
                if a {
                    a
                } else {
                    e.contains(&next)
                }
            }) { continue; }
            if input.get(&next).unwrap().len() <= 3 {
                light_array[x+1][0] = *next;
                break;
            }
        }
    }

    // fix the rest
    for x in 1..side_len {
        for y in 1..side_len {
            let north = input.get(&light_array[x][y-1]).unwrap();
            let west = input.get(&light_array[x-1][y]).unwrap();
 
            let mut iter = north.intersection(west);
            let mut new_id = iter.next();
            if *new_id.unwrap() == light_array[x-1][y-1] { new_id = iter.next(); }
            match new_id {
                Some(id) => {
                    light_array[x][y] = *id;
                },
                None => println!("We do not have an id for {}, {}", x, y)
            }
        }
    }

    let halfway = side_len / 2;

    light_array[halfway][halfway]
}
