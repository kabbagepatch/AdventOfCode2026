use std::{collections::{HashSet, VecDeque}, fs::read_to_string};

fn distance_between_lights(light1: usize, light2: usize, light_map: &Vec<Vec<usize>>) -> usize {
    let mut queue: VecDeque<(usize, usize)> = VecDeque::new();
    let mut visited: HashSet<usize> = HashSet::new();

    queue.push_back((light1, 0));
    visited.insert(light1);

    while !queue.is_empty() {
        let (node, dist) = queue.pop_front().unwrap();
        let neighbors = &light_map[node];
        if node == light2 {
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

fn populate_distance_map(light: usize, light_map: &Vec<Vec<usize>>, distances: &mut Vec<usize>) {
    let mut queue: VecDeque<(usize, usize)> = VecDeque::new();
    let mut visited: HashSet<usize> = HashSet::new();

    queue.push_back((light, 0));
    visited.insert(light);
    while !queue.is_empty() {
        let (node, dist) = queue.pop_front().unwrap();
        distances[node] = dist;
        let neighbors = &light_map[node];
        for n in neighbors {
            if !visited.contains(n) {
                visited.insert(*n);
                queue.push_back((*n, dist + 1));
            }
        }
    }
}

fn main() {
    let input = read_to_string("src/input").unwrap();
    let lines: Vec<&str> = input.lines().collect();

    let max_id: usize = if lines.len() < 10 { 10 } else { 2100 };
    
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
    
    let mut corners: Vec<usize> = Vec::new();
    for (i, l) in light_map.iter().enumerate() {
        if l.len() == 2 {
            corners.push(i);
        }
    }
    println!("{:?}", corners);

    let mut distances0: Vec<usize> = vec![0; max_id];
    populate_distance_map(corners[0], &light_map, &mut distances0);
    let mut distances1: Vec<usize> = vec![0; max_id];
    populate_distance_map(corners[1], &light_map, &mut distances1);
    let mut distances2: Vec<usize> = vec![0; max_id];
    populate_distance_map(corners[2], &light_map, &mut distances2);
    let mut distances3: Vec<usize> = vec![0; max_id];
    populate_distance_map(corners[3], &light_map, &mut distances3);

    /* Trilateration(ish) */

    let light = 2026;
    let mut points = [(47,30), (29,59), (56,35)];
    // let light = 7;
    // let points = [(11,20), (10,22), (12,20)];
    let p1 = points[0].clone();
    for i in 0..3 {
        points[i].0 = points[i].0 - p1.0;
        points[i].1 = points[i].1 - p1.1;
    }
    println!("{:?}", points);

    let d1 = distance_between_lights(light, 1, &light_map);
    let d2 = distance_between_lights(light, 2, &light_map);
    let d3 = distance_between_lights(light, 3, &light_map);
    let distances = [d1, d2, d3];
    println!("{:?}", distances);

    let mut circles: [HashSet<(i32, i32)>; 3] = [(); 3].map(|_| HashSet::new());
    for i in 0..3 {
        let p = points[i];
        let d = distances[i];
        for dx in 0..(d*2 + 1) {
            let dx: i32 = d  as i32 - dx as i32;
            let dy: i32 = (d as i32 - dx.abs()) as i32;
            circles[i].insert((p.0 + dx, p.1 + dy));
            circles[i].insert((p.0 + dx, p.1 - dy));
        }
    }

    let common_elements: HashSet<&(i32, i32)> = circles[0].intersection(&circles[2]).collect();
    let mut common: Vec<(i32, i32)> = Vec::new();
    for p in &circles[1] {
        if common_elements.contains(p) {
            common.push((p.0 + p1.0, p.1 + p1.1));
        }
    }
    common.sort();
    println!("\n{:?}", common);
}
