use std::fs::read_to_string;

fn get_waypoint_value(waypoint: char) -> i32 {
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
    let mut current_position = get_waypoint_value('r');
    for w in lines[0].chars() {
        let next_position = get_waypoint_value(w);
        if next_position > current_position {
            distance += next_position - current_position;
        } else {
            distance += 6 - (current_position - next_position);
        }
        current_position = next_position;
    }

    println!("{}", distance);
}
