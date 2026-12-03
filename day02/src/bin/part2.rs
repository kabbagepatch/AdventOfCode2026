use std::fs::read_to_string;

fn get_waypoint_value(waypoint: char) -> usize {
    match waypoint {
        'r' => return 0,
        'o' => return 1,
        'y' => return 2,
        'g' => return 3,
        'b' => return 4,
        'v' => return 5,
        _ => return 0
    }
}

fn main() {
    let input = read_to_string("src/input").unwrap();
    let lines: Vec<&str> = input.lines().collect();

    let mut distance = 0;
    let mut counts = [0; 6];
    for w in lines[0].chars() {
        counts[get_waypoint_value(w)] += 1;
    }

    let mut most_recent_position = 0;
    // start with the 'r's since that's where the robot starts
    if counts[0] > 0 {
        distance += counts[0] * 6;
        most_recent_position = 0;
    }
    // go in reverse from there, from b to o
    for i in (1..6).rev() {
        if counts[i] > 0 {
            distance += (counts[i] - 1) * 6;
            distance += if most_recent_position == 0 { i as i32 } else { 6 - (most_recent_position - i as i32) };
            most_recent_position = i as i32;
        }
    }

    println!("{}", distance);
}
