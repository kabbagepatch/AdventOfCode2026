use std::{collections::{HashSet, VecDeque}, fs::read_to_string};

fn distance_from_edge(light: usize, light_map: &Vec<Vec<usize>>) -> usize {
    let mut queue: VecDeque<(usize, usize)> = VecDeque::new();
    let mut visited: HashSet<usize> = HashSet::new();

    queue.push_back((light, 0));
    visited.insert(light);
    while !queue.is_empty() {
        let (node, dist) = queue.pop_front().unwrap();
        let neighbors = &light_map[node];
        if neighbors.len() <= 3 {
            return dist;
        }
        for n in neighbors {
            if !visited.contains(n) {
                visited.insert(*n);
                queue.push_back((*n, dist + 1));
            }
        }
    }

    return 0;
}

fn main() {
    let input = read_to_string("src/input").unwrap();
    let lines: Vec<&str> = input.lines().collect();

    let max_id: usize = if lines.len() < 10 { 10 } else { 2500 };
    
    let mut light_map: Vec<Vec<usize>> = vec![vec![]; max_id];
    for line in lines {
        let (id, connections) = line.split_once('-').unwrap();
        let id = id.parse::<usize>().unwrap();
        let connections: Vec<usize> = connections
            .split(',')
            .map(|c| c.parse::<usize>().unwrap())
            .collect();
        for c in connections {
            light_map[id].push(c);
            light_map[c].push(id);
        }
    }

    let mut center_light = 0;
    let mut center_light_d = 0;
    for (i, l) in light_map.iter().enumerate() {
        if l.is_empty() {
            continue;
        }

        let d = distance_from_edge(i, &light_map);
        if d > center_light_d {
            center_light = i;
            center_light_d = d;
        }
    }

    println!("Node: {}. Distance: {}", center_light, center_light_d);
}
