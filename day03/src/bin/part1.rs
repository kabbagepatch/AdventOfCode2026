use std::fs::read_to_string;

fn main() {
    let input = read_to_string("src/input").unwrap();
    let lines: Vec<&[u8]> = input.lines().map(|line| line.as_bytes()).collect();
    
    let mut n_squares = 0;
    let n_rows = lines.len();
    let n_cols = lines[0].len();
    for i1 in 0..n_rows - 1 {
        for j1 in 0..n_cols - 1 {
            if lines[i1][j1] != b'#' {
                continue;
            }
            let mut i2 = i1 + 1;
            let mut j2 = j1 + 1;
            while i2 < n_rows && j2 < n_cols {
                if lines[i1][j2] == b'#'
                 && lines[i2][j1] == b'#'
                 && lines[i2][j2] == b'#' {
                    n_squares += 1;
                }

                i2 += 1;
                j2 += 1;
            }
        }
    }

    println!("{}", n_squares);
}
