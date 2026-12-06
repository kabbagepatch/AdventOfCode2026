use std::fs::read_to_string;
use std::collections::HashSet;

#[allow(dead_code)]
fn get_shortest_substring_len(seq: &[u8]) -> usize {
    let mut shortest_len = 1;
    let mut shortest_ind = 0;
    let mut main_ind = 0;
    while main_ind < seq.len() {
        if seq[shortest_ind] == seq[main_ind] {
            shortest_ind = (shortest_ind + 1) % shortest_len;
        } else {
            shortest_len = main_ind + 1;
            shortest_ind = 0;
        }
        main_ind += 1;
    }

    return shortest_len;
}

#[allow(dead_code)]
fn get_unique_colors(seq: &[u8]) -> HashSet<u8> {
    seq.iter().filter(|c| **c != b'?').copied().collect()
}

fn test_substring_len(seq: &[u8], len: usize) -> bool {
    for i in 0..len {
        let mut position = i;
        let mut base_char = seq[position];
        while position < seq.len() {
            let test_char = seq[position];
            if base_char == b'?' {
                base_char = test_char;
            } else if test_char != b'?' && test_char != base_char {
                return false;
            }
            position += len;
        }
    }

    return true;
}

fn main() {
    let input = read_to_string("src/input").unwrap();
    let lines: Vec<&[u8]> = input.lines().map(|line| line.as_bytes()).collect();

    let mut total = 0;
    for line in lines {
        for i in 1..line.len() + 1 {
            if test_substring_len(line, i) {
                total += i;
                break;
            }
        }
    }

    println!("{}", total);
}
