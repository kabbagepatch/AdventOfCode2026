use std::fs::read_to_string;

fn main() {
    let input = read_to_string("src/input").unwrap();
    let lines: Vec<&str> = input.lines().collect();

    const LARGEST_ID: usize = 1000;

    let mut id_counts = vec![0; LARGEST_ID];

    for line in lines {
        let id = line.parse::<usize>().unwrap();
        id_counts[id] += 1;
    }

    let mut largest_counts = [(0, 0), (0, 0), (0, 0)];
    for (id, count) in id_counts.iter().enumerate() {
        let c0 = largest_counts[0];
        let c1 = largest_counts[1];
        let c2 = largest_counts[2];

        if count > &c0.1 {
            largest_counts[0] = (id, *count);
            largest_counts[1] = c0;
            largest_counts[2] = c1;
        } else if count > &c1.1 {
            largest_counts[1] = (id, *count);
            largest_counts[2] = c1;
        } else if count > &c2.1 {
            largest_counts[2] = (id, *count);
        }
    }

    println!("{}", largest_counts[0].0 * largest_counts[1].0 * largest_counts[2].0);
}
