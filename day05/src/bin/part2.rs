use std::{collections::{HashSet}, fs::read_to_string};

fn get_result(value: i32, instruction: &str) -> i32 {
    let display = format!("{}", value);
    let instruction_bytes = instruction.as_bytes();
    if instruction_bytes[0] == b'*' || instruction_bytes[0] == b'/' {
        let operand = instruction[1..instruction.len()].parse::<i32>().unwrap();
        if instruction_bytes[0] == b'*' {
            return value * operand;
        }
        return value / operand;
    }
    if instruction == "oct" {
        return format!("{:o}", value).parse::<i32>().unwrap();
    }
    if instruction == "bksp" {
        let new_value = &display[0..display.len() - 1];
        if new_value.is_empty() {
            return 0;
        }
        return display[0..display.len() - 1].parse::<i32>().unwrap();
    }
    if instruction.contains("->") {
        let (l, r) = instruction.split_once("->").unwrap();
        return display.replace(l, r).parse::<i32>().unwrap();
    }

    if display == "0" {
        return instruction.parse::<i32>().unwrap();
    }
    format!("{}{}", display, instruction).parse::<i32>().unwrap()
}

fn update_display(display: i32, instruction: &str) -> i32 {
    let result = get_result(display, instruction);
    if result > 9999 {
        return display;
    }

    result
}

fn main() {
    let input = read_to_string("src/input").unwrap();
    let lines: Vec<&str> = input.lines().collect();
    let instructions: Vec<&str> = lines[0]
        .split_whitespace()
        .map(|s| &s[1..s.len()-1])
        .collect();

    let mut unique_values: HashSet<i32> = HashSet::new();
    unique_values.insert(0);

    loop {
        let mut new_unique_values: HashSet<i32> = HashSet::new();
        for d in unique_values.clone() {
            for i in &instructions {
                let new_display = update_display(d, i);
                new_unique_values.insert(new_display);
            }
        }

        let prev_size = unique_values.len();
        unique_values.extend(new_unique_values);

        if prev_size == unique_values.len() {
            let total: i32 = unique_values.iter().sum();
            println!("{}", total);
            break;
        }
    }
}
