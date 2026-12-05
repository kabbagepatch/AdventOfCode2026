use std::{collections::HashSet, fs::read_to_string};

fn update_display(display: &str, instruction: &str) -> String {
    let value = display.parse::<i32>().unwrap();
    let instruction_bytes = instruction.as_bytes();
    if instruction_bytes[0] == b'*' || instruction_bytes[0] == b'/' {
        let operand = instruction[1..instruction.len()].parse::<i32>().unwrap();
        if instruction_bytes[0] == b'*' {
            return format!("{}", value * operand);
        }
        return format!("{}", value / operand);
    }
    if instruction == "oct" {
        return format!("{:o}", value);
    }
    if instruction == "bksp" {
        let new_value = &display[0..display.len() - 1];
        if new_value.is_empty() {
            return "0".to_string();
        }
        return display[0..display.len() - 1].to_string();
    }
    if instruction.contains("->") {
        let (l, r) = instruction.split_once("->").unwrap();
        return display.replace(l, r);
    }

    if display == "0" {
        return instruction.to_string();
    }
    format!("{}{}", display, instruction)
}

fn main() {
    let input = read_to_string("src/input").unwrap();
    let lines: Vec<&str> = input.lines().collect();
    let instructions: Vec<&str> = lines[0]
        .split_whitespace()
        .map(|s| &s[1..s.len()-1])
        .collect();
    
    let initial_display = "0";
    let mut unique_values: HashSet<i32> = HashSet::new();
    unique_values.insert(0);
    for i in &instructions {
        let result = update_display(initial_display, i);
        unique_values.insert(result.parse::<i32>().unwrap());
    }
    for i in &instructions {
        for j in &instructions {
            let result = update_display(initial_display, i);
            let result = update_display(&result, j);
            unique_values.insert(result.parse::<i32>().unwrap());
        }
    }

    for i in &instructions {
        for j in &instructions {
            for k in &instructions {
                let result = update_display(initial_display, i);
                let result = update_display(&result, j);
                let result = update_display(&result, k);
                unique_values.insert(result.parse::<i32>().unwrap());
            }
        }
    }

    let total: i32 = unique_values.iter().sum();
    println!("{}", total);
}
