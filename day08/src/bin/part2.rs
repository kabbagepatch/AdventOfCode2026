use std::fs::{read_to_string};

fn main() {
    let input = read_to_string("src/input").unwrap();
    let lines: Vec<&str> = input.lines().collect();
    
    let seed = lines[0].split_once(": ").unwrap().1;
    let mut extended_seed: Vec<u8> = seed.as_bytes().to_vec();
    let password_start = lines[1].split_once(": ").unwrap().1.parse::<usize>().unwrap() + 100000000000000;
    let password_length = lines[2].split_once(": ").unwrap().1.parse::<usize>().unwrap();
    let mut seed_length_needed = password_start + password_length;

    for _i in 0..2 {
        let mut step = 0;
        let mut seed_length = (step + 1)*(step + 2) / 2;
        while seed_length < seed_length_needed {
            seed_length = (step + 1)*(step + 2) / 2 + 5;
            step += 1;
        }
        step -= 1;
        let steps_needed = step;
        // println!("Step {} at {}: ", steps_needed, seed_length);

        seed_length_needed = steps_needed + seed_length - (seed_length_needed - password_length) + 2;
        // println!("New seed length needed {}", seed_length_needed);
    }

    let mut step = 0;
    while extended_seed.len() < 15000 {
        for i in (step..step+step+1).rev() {
            extended_seed.push(extended_seed[i]);
        }
        step += 1;
    }

    println!("{:?}", str::from_utf8(&extended_seed[seed_length_needed-password_length-1..seed_length_needed]).unwrap());
}
