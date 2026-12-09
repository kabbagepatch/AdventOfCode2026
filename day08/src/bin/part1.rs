use std::fs::read_to_string;

fn main() {
    let input = read_to_string("src/input").unwrap();
    let lines: Vec<&str> = input.lines().collect();
    
    let seed = lines[0].split_once(": ").unwrap().1;
    let mut extended_seed: Vec<u8> = seed.as_bytes().to_vec();
    let password_start = lines[1].split_once(": ").unwrap().1.parse::<usize>().unwrap();
    let password_length = lines[2].split_once(": ").unwrap().1.parse::<usize>().unwrap();

    let mut step = 0;
    while extended_seed.len() < (password_start + password_length) {
        for i in (step..step+step+1).rev() {
            extended_seed.push(extended_seed[i]);
        }
        step += 1;
    }

    println!("{:?}", str::from_utf8(&extended_seed[password_start-1..password_start-1+password_length]).unwrap());
}
