use super::*;

pub fn a_testable(seed: &Seed) -> String {
    let mut string_ext = String::new();
    let target_len = seed.passwd_start + seed.passwd_len;
    
    string_ext += &seed.seed;

    for i in 0..target_len {
        let to_add: String = string_ext[i..=i+i].to_string().chars().rev().collect();
        string_ext += &to_add;

        if string_ext.len() > target_len {
            break;
        }
    }
   
    string_ext[seed.passwd_start..seed.passwd_start+seed.passwd_len].to_string()
}
