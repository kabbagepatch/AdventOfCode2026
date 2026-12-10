use std::fs::read_to_string;

#[derive(Debug, PartialEq, Eq)]
enum Direction {
    UP,
    DOWN,
    LEFT,
    RIGHT
}

fn can_go_direction(i: usize, j: usize, dir: Direction, grid: &Vec<Vec<u8>>, check_dot: bool) -> bool {
    let mut check = b'0';
    if dir == Direction::UP {
        if i <= 0 { return false; }
        check = grid[i - 1][j];
        if check == b'|' || check == b'F' || check == b'7' {
            return true;
        }
    }
    if dir == Direction::DOWN {
        if i >= grid.len() - 1 { return false; }
        check = grid[i + 1][j];
        if check == b'|' || check == b'L' || check == b'J' {
            return true;
        }
    }
    if dir == Direction::LEFT {
        if j <= 0 { return false; }
        check = grid[i][j - 1];
        if check == b'-' || check == b'F' || check == b'L' {
            return true;
        }
    }
    if dir == Direction::RIGHT {
        if j >= grid[0].len() - 1 { return false; }
        check = grid[i][j + 1];
        if check == b'-' || check == b'7' || check == b'J' {
            return true;
        }
    }

    if check_dot && check == b'.' {
        if dir == Direction::UP || dir == Direction::DOWN {
            if can_go_direction(i, j, Direction::LEFT, grid, false)
            && can_go_direction(i, j, Direction::RIGHT, grid, false) { 
                return false;
            }
        }
        if dir == Direction::UP || dir == Direction::LEFT {
            if can_go_direction(i, j, Direction::DOWN, grid, false)
            && can_go_direction(i, j, Direction::RIGHT, grid, false) { 
                return false;
            }
        }
        if dir == Direction::UP || dir == Direction::RIGHT {
            if can_go_direction(i, j, Direction::LEFT, grid, false)
            && can_go_direction(i, j, Direction::DOWN, grid, false) { 
                return false;
            }
        }
        if dir == Direction::DOWN || dir == Direction::RIGHT {
            if can_go_direction(i, j, Direction::LEFT, grid, false)
            && can_go_direction(i, j, Direction::UP, grid, false) { 
                return false;
            }
        }
        if dir == Direction::DOWN || dir == Direction::LEFT {
            if can_go_direction(i, j, Direction::RIGHT, grid, false)
            && can_go_direction(i, j, Direction::UP, grid, false) { 
                return false;
            }
        }
        if dir == Direction::LEFT || dir == Direction::RIGHT {
            if can_go_direction(i, j, Direction::UP, grid, false)
            && can_go_direction(i, j, Direction::DOWN, grid, false) { 
                return false;
            }
        }

        return true;
    }
    
    return false;
}

#[allow(dead_code)]
fn print_grid(grid: &Vec<Vec<u8>>) {
    for row in grid {
        println!("{}", str::from_utf8(row).unwrap());
    }
}

fn main() {
    let input = read_to_string("src/input").unwrap();
    let lines: Vec<Vec<u8>> = input.lines().map(|line| line.as_bytes().to_vec()).collect();

    let mut grid = lines.clone();
    let mut new_grid;
    let mut new_nodes_added = true;
    let mut time = 0;
    while new_nodes_added {
        new_grid = grid.clone();
        new_nodes_added = false;
        for i in 0..grid.len() {
            let row = &grid[i];
            for j in 0..row.len() {
                let tile = row[j];
                if tile != b'.' { continue; }

                let u = can_go_direction(i, j, Direction::UP, &grid, true);
                let r = can_go_direction(i, j, Direction::RIGHT, &grid, true);
                let d = can_go_direction(i, j, Direction::DOWN, &grid, true);
                let l = can_go_direction(i, j, Direction::LEFT, &grid, true);
                let mask = (u8::from(u) << 3) | (u8::from(r) << 2) | (u8::from(d) << 1) | u8::from(l);
                match mask {
                    0b1111 => continue,
                    0b1100 => new_grid[i][j] = b'L',    // up and right only
                    0b1010 => new_grid[i][j] = b'|',    // up and down only
                    0b1001 => new_grid[i][j] = b'J',    // up and left only
                    0b0110 => new_grid[i][j] = b'F',    // right and down only
                    0b0101 => new_grid[i][j] = b'-',    // right and left only
                    0b0011 => new_grid[i][j] = b'7',    // down and left only
                    _ => continue,
                }

                new_nodes_added = true;
            }
        }
        grid = new_grid.clone();
    }

    let mut n_dots = 0;
    for i in 0..grid.len() {
        let row = &grid[i];
        for j in 0..row.len() {
            let tile = row[j];
            let position_factor = 1 + i + j * 1000;
            match tile {
                b'|' => time += 2 * position_factor,
                b'-' => time += 3 * position_factor,
                b'F' => time += 5 * position_factor,
                b'7' => time += 7 * position_factor,
                b'L' => time += 11 * position_factor,
                b'J' => time += 13 * position_factor,
                b'.' => n_dots += 1,
                _ => continue
            };
        }
    }

    println!("{}", time);
    println!("{}", n_dots);
    print_grid(&grid);
}
