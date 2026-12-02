use std::{collections::HashMap, fs};

fn main() {
    let input = fs::read_to_string("../inputs/1.txt").expect("Couldn't read the file");

    let mut map = HashMap::new();
    let input = input.trim().split("\n");
    for s in input {
        let s: u32 = s.parse().unwrap();
        map.entry(s)
            .and_modify(|counter| *counter += 1)
            .or_insert(1);
    }

    let mut count_vec: Vec<(&u32, &u32)> = map.iter().collect();
    count_vec.sort_by(|a, b| b.1.cmp(a.1));

    let last_index = count_vec.len() - 1;
    println!(
        "{}",
        count_vec[last_index].0 * count_vec[last_index - 1].0 * count_vec[last_index - 2].0
    );
}
