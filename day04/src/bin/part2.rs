use std::fs::read_to_string;

fn test_sequence_len(seq: &Vec<u8>, len: usize) -> bool {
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
    let line: Vec<u8> = lines.into_iter().flatten().copied().collect();

    let mut total = 0;
    for i in 1..line.len() + 1 {
        if test_sequence_len(&line, i) {
            total += i;
            break;
        }
    }

    println!("{}", total);
}
