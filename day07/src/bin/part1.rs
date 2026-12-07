use std::{collections::HashMap, fs::read_to_string};

fn main() {
    let input = read_to_string("src/input").unwrap();
    let lines: Vec<&str> = input.lines().collect();

    let mut locations: HashMap<String, (i32,i32)> = HashMap::new();
    while !locations.contains_key("SHOVEL") {
        for line in &lines {
            if line.contains("is at") {
                let (name, point) = line.split_once(" is at ").unwrap();
                if locations.contains_key(name) {
                    continue;
                }
                let (x, y) = point.split_once(',').unwrap();
                let x = x.parse::<i32>().unwrap();
                let y = y.parse::<i32>().unwrap();

                locations.insert(name.to_string(), (x, y));
            } else if line.contains("from") {
                let (l1, reference) = line.split_once(" from ").unwrap();
                let (name, diff) = l1.split_once(" is ").unwrap();
                if locations.contains_key(name) || !locations.contains_key(reference) {
                    continue;
                }
                let (x, y) = locations.get(reference).unwrap();
                let (dx, dy) = diff.split_once(',').unwrap();
                let dx = dx.parse::<i32>().unwrap();
                let dy = dy.parse::<i32>().unwrap();

                locations.insert(name.to_string(), (x + dx, y + dy));
            } else if line.contains("between") {
                let (name, refs) = line.split_once(" is between ").unwrap();
                let (ref_l, ref_r) = refs.split_once(" and ").unwrap();
                if locations.contains_key(name) || !locations.contains_key(ref_l) || !locations.contains_key(ref_r)  {
                    continue;
                }
                let loc_l = locations.get(ref_l).unwrap();
                let loc_r = locations.get(ref_r).unwrap();

                locations.insert(name.to_string(), ((loc_l.0 + loc_r.0) / 2, (loc_l.1 + loc_r.1) / 2));
            }
        }
    }

    println!("{:?}", locations.get("SHOVEL").unwrap());
}
