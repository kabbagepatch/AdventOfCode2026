use std::{collections::{HashMap, HashSet}, fs::read_to_string};

fn main() {
    let input = read_to_string("src/input").unwrap();
    let lines: Vec<&str> = input.lines().collect();

    let mut diff_map: HashMap<(String, String), String> = HashMap::new();
    let mut between_map: HashMap<(String, String), String> = HashMap::new();
    let mut edge_map: HashMap<(String, String), String> = HashMap::new();
    let mut same: Vec<HashSet<String>> = Vec::new();
    for line in &lines {
        let mut existing = "".to_string();
        let mut new = "";

        if line.contains("from") {
            let (l1, right) = line.split_once(" from ").unwrap();
            let (left, diff) = l1.split_once(" is ").unwrap();
            if let Some(check) = diff_map.get(&(left.to_string(), diff.to_string())) {
                existing = check.clone();
                new = right;
            } else if let Some(check) = diff_map.get(&(diff.to_string(), right.to_string())) {
                existing = check.clone();
                new = left;
            } else {
                diff_map.insert((left.to_string(), diff.to_string()), right.to_string());
                diff_map.insert((diff.to_string(), right.to_string()), left.to_string());
            }
        } else if line.contains("between") {
            let (mid, refs) = line.split_once(" is between ").unwrap();
            let (left, right) = refs.split_once(" and ").unwrap();

            if let Some(check) = between_map.get(&(left.to_string(), right.to_string())) {
                existing = check.clone();
                new = mid;
            } else {
                between_map.insert((left.to_string(), right.to_string()), mid.to_string());
                between_map.insert((right.to_string(), left.to_string()), mid.to_string());
            }

            if let Some(check) = edge_map.get(&(left.to_string(), mid.to_string())) {
                existing = check.clone();
                new = right;
            } else if let Some(check) = edge_map.get(&(right.to_string(), mid.to_string())) {
                existing = check.clone();
                new = left;
            } else {
                edge_map.insert((left.to_string(), mid.to_string()), right.to_string());
                edge_map.insert((right.to_string(), mid.to_string()), left.to_string());
            }
        }

        if !existing.is_empty() && !new.is_empty() && existing != new {
            let mut inserted = false;
            for set in &mut same {
                if set.contains(&existing) {
                    set.insert(new.to_string());
                    inserted = true;
                }
            }
            if !inserted {
                let mut new_set: HashSet<String> = HashSet::new();
                new_set.insert(existing.to_string());
                new_set.insert(new.to_string());
                same.push(new_set);
            }
        }
    }

    for line in &lines {
        if line.contains("between") {
            let (mid, refs) = line.split_once(" is between ").unwrap();
            let (left, right) = refs.split_once(" and ").unwrap();

            for set in &mut same {
                if set.contains(left) && set.contains(right) {
                    set.insert(mid.to_string());
                }
            }
        }
    }

    let mut locations: HashMap<String, (i32,i32)> = HashMap::new();
    while !locations.contains_key("X") {
        for line in &lines {
            let mut name = "";
            let mut insert_type = "";
            let mut x = -1;
            let mut y = -1;
            if line.contains("is at") {
                let (left, point) = line.split_once(" is at ").unwrap();
                if locations.contains_key(left) {
                    continue;
                }
                insert_type = "direct";
                name = left;
                let coords = point.split_once(',').unwrap();
                x = coords.0.parse::<i32>().unwrap();
                y = coords.1.parse::<i32>().unwrap();
            } else if line.contains("from") {
                let (l1, right) = line.split_once(" from ").unwrap();
                let (left, diff) = l1.split_once(" is ").unwrap();
                if locations.contains_key(left) && locations.contains_key(right) {
                    continue;
                }
                let (dx, dy) = diff.split_once(',').unwrap();
                let dx = dx.parse::<i32>().unwrap();
                let dy = dy.parse::<i32>().unwrap();
                if let Some(coords) = locations.get(right) {
                    insert_type = "relative";
                    name = left;
                    x = coords.0 + dx;
                    y = coords.1 + dy;
                } else if let Some(coords) = locations.get(left) {
                    insert_type = "relative r";  
                    name = right;
                    x = coords.0 - dx;
                    y = coords.1 - dy;
                }
            } else if line.contains("between") {
                let (mid, refs) = line.split_once(" is between ").unwrap();
                let (left, right) = refs.split_once(" and ").unwrap();
                if locations.contains_key(mid) && locations.contains_key(left) && locations.contains_key(right) {
                    continue;
                }

                if locations.contains_key(left) && locations.contains_key(right) {
                    insert_type = "between";
                    let loc_l = locations.get(left).unwrap();
                    let loc_r = locations.get(right).unwrap();
                    name = mid;
                    (x, y) = ((loc_l.0 + loc_r.0) / 2, (loc_l.1 + loc_r.1) / 2);
                } else if locations.contains_key(mid) && locations.contains_key(left) {
                    insert_type = "between r";
                    let loc_name = locations.get(mid).unwrap();
                    let loc_l = locations.get(left).unwrap();
                    name = right;
                    (x, y) = (2 * loc_name.0 - loc_l.0, 2 * loc_name.1 - loc_l.1);
                } else if locations.contains_key(mid) && locations.contains_key(right) {
                    insert_type = "between l";
                    let loc_name = locations.get(mid).unwrap();
                    let loc_r = locations.get(right).unwrap();
                    name = left;
                    (x, y) = (2 * loc_name.0 - loc_r.0, 2 * loc_name.1 - loc_r.1);
                }
            }

            if !name.is_empty() {
                locations.insert(name.to_string(), (x, y));
                println!("{} inserted via {}. Total: {}", name, insert_type, locations.len());
            }
        }

        for (name, (x, y)) in locations.clone() {
            for set in &mut same {
                if set.contains(&name) {
                    for s in set.iter() {
                        if *s != name && !locations.contains_key(s) {
                            locations.insert(s.to_string(), (x, y));
                            println!("{} inserted via copy. Total: {}", s, locations.len());
                        }
                    }
                    break;
                }
            }
        }
    }

    println!("{:?}", locations.get("SHOVEL").unwrap());
    println!("{:?}", locations.get("X"));
}
