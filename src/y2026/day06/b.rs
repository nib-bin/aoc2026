use std::collections::{HashMap, HashSet};

pub fn b_testable(input: &HashMap<i64, HashSet<i64>>) -> (i64, i64) {
    let num_lights = input.len();
    let side_len = num_lights.isqrt();

    let mut light_array: Vec<Vec<i64>> = vec![vec![0; side_len]; side_len];
    let mut corners: Vec<(i64, HashSet<i64>)> = Vec::new();
    for light in input.iter() {
        if light.1.len() == 2 {
            corners.push((light.0.clone(), light.1.clone()));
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


    // Check if id1 and id2 has the same distance as id1_target and id2_target. 
    // if not, flip x and y and rotate 90. Check again and do this 3 times. 
    // Check if all three points have the right distances, if so, translate them to the target
    // coordinates. 
    let id1_target: (i64, i64) = (47, 30);
    let id2_target: (i64, i64) = (29, 59);
    let id3_target: (i64, i64) = (56, 35);
    let id1t_id2t: (i64, i64) = (id1_target.0 - id2_target.0, id1_target.1 - id2_target.1);
    let id2t_id3t: (i64, i64) = (id2_target.0 - id3_target.0, id2_target.1 - id3_target.1);

    let mut id1: (i64, i64) = (0, 0);
    let mut id2: (i64, i64) = (0, 0);
    let mut id3: (i64, i64) = (0, 0);
    let mut id2026: (i64, i64) = (0, 0);
    for x in 0..side_len {
        for y in 0..side_len {
            let id = light_array[x][y];
            let xi = x as i64;
            let yi = y as i64;
            match id {
                1 => { id1 = (xi, yi); },
                2 => { id2 = (xi, yi); },
                3 => { id3 = (xi, yi); },
                2026 => { id2026 = (xi, yi); },
                _ => ()
            }
        }
    }

    //rotate 90 deg clockwise

    let mut result = (0,0);
    for i in 1..=4 {
        for _ in 1..=4 {
            let x1 = id1.0;
            id1.0 = id1.1;
            id1.1 = -x1;

            let x2 = id2.0;
            id2.0 = id2.1;
            id2.1 = -x2;

            let x3 = id3.0;
            id3.0 = id3.1;
            id3.1 = -x3;

            let x2026 = id2026.0;
            id2026.0 = id2026.1;
            id2026.1 = -x2026;

            if id1.0-id2.0 == id1t_id2t.0 
            && id1.1-id2.1 == id1t_id2t.1
            && id2.0-id3.0 == id2t_id3t.0 
            && id2.1-id3.1 == id2t_id3t.1 {
                let x_dist = id1_target.0 - id1.0;
                let y_dist = id1_target.1 - id1.1;

                result = (id2026.0+x_dist, id2026.1+y_dist);
            }
        }
        match i {
            1 | 3 => {
                // flip_x
                id1.0 = side_len as i64 - id1.0; 
                id2.0 = side_len as i64 - id2.0; 
                id3.0 = side_len as i64 - id3.0; 
                id2026.0 = side_len as i64 - id2026.0; 
            },
            2 | 4 => {
                // flip y
                id1.1 = side_len as i64 - id1.1;
                id2.1 = side_len as i64 - id2.1;
                id3.1 = side_len as i64 - id3.1; 
                id2026.1 = side_len as i64 - id2026.1; 
            },
            _ => ()
        } 
    }


    result
}
