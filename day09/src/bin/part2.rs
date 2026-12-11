use std::{collections::HashSet, fs::read_to_string};

#[derive(Debug, PartialEq, Eq)]
enum Direction {
    UP,
    DOWN,
    LEFT,
    RIGHT
}

fn can_go_direction(i: usize, j: usize, dir: Direction, grid: &Vec<Vec<u8>>) -> (bool, u8) {
    let mut check ;
    if dir == Direction::UP {
        if i <= 0 { return (false, b'0'); }
        check = grid[i - 1][j];
        if check == b'.' || check == b'|' || check == b'F' || check == b'7' {
            return (true, check);
        }
    }
    if dir == Direction::DOWN {
        if i >= grid.len() - 1 { return (false, b'0'); }
        check = grid[i + 1][j];
        if check == b'.' || check == b'|' || check == b'L' || check == b'J' {
            return (true, check);
        }
    }
    if dir == Direction::LEFT {
        if j <= 0 { return (false, b'0'); }
        check = grid[i][j - 1];
        if check == b'.' || check == b'-' || check == b'F' || check == b'L' {
            return (true, check);
        }
    }
    if dir == Direction::RIGHT {
        if j >= grid[0].len() - 1 { return (false, b'0'); }
        check = grid[i][j + 1];
        if check == b'.' || check == b'-' || check == b'7' || check == b'J' {
            return (true, check);
        }
    }
    
    return (false, b'0');
}

const TILES: &[u8] = &[b'|', b'-', b'F', b'7', b'L', b'J'];
fn get_tiles_from_mask(tile_mask: u8) -> Vec<u8> {
    let mut tiles = Vec::new();
    for i in 0..6 {
        let digit = (tile_mask >> i) & 1;

        if digit == 1 { tiles.push(TILES[6 - i - 1]); }
    }

    tiles
}

// | - F 7 L J
fn possible_tiles_mask(i: usize, j: usize, grid: &Vec<Vec<u8>>) -> u8 {
    let mut mask: u8 = 0b111111;
    if grid[i][j] != b'.' {
        return 0b000000;
    }

    let (u, tile_up) = can_go_direction(i, j, Direction::UP, grid);
    if !u { mask &= 0b011100; }
    if u && tile_up != b'.' { mask &= 0b100011; }
    
    let (r, tile_right) = can_go_direction(i, j, Direction::RIGHT, grid);
    if !r { mask &= 0b100101; }
    if r && tile_right != b'.' { mask &= 0b011010; }
    
    let (d, tile_down) = can_go_direction(i, j, Direction::DOWN, grid);
    if !d { mask &= 0b010011; }
    if d && tile_down != b'.' { mask &= 0b101100; }
    
    let (l, tile_left) = can_go_direction(i, j, Direction::LEFT, grid);
    if !l { mask &= 0b101010; }
    if l && tile_left != b'.' { mask &= 0b010101; }

    return mask;
}

#[allow(dead_code)]
fn print_grid(grid: &Vec<Vec<u8>>) {
    println!("");
    for row in grid {
        println!("{}", str::from_utf8(row).unwrap());
    }
}

fn is_valid(init_x: usize, init_y: usize, grid: &Vec<Vec<u8>>) -> bool {
    let mut non_wall_nodes = 0;
    for i in 0..grid.len() {
        for j in 0..grid[i].len() {
            if grid[i][j] != b'#' {
                non_wall_nodes += 1
            }
        }
    }

    let mut stack: Vec<(usize, usize)> = Vec::new();
    let mut visited: HashSet<(usize, usize)> = HashSet::new();
    let mut nodes = 0;
    stack.push((init_x, init_y));
    while !stack.is_empty() {
        let (i, j) = stack.pop().unwrap();
        visited.insert((i, j));
        nodes += 1;
        let cur = grid[i][j];
        let neighbors = match cur {
            b'|' => [(i - 1, j), (i + 1, j)],
            b'-' => [(i, j - 1), (i, j + 1)],
            b'F' => [(i, j + 1), (i + 1, j)],
            b'7' => [(i, j - 1), (i + 1, j)],
            b'L' => [(i - 1, j), (i, j + 1)],
            b'J' => [(i - 1, j), (i, j - 1)],
            b'.' => { return true; },
            _ => [(0, 0), (0, 0)]
        };
        if visited.contains(&neighbors[0]) && visited.contains(&neighbors[1]) {
            break;
        } else if visited.contains(&neighbors[0]) {
            stack.push(neighbors[1]);
        } else {
            stack.push(neighbors[0]);
        }
    }

    return nodes == non_wall_nodes;
}

fn next_dot(x: usize, y: usize, grid: &mut Vec<Vec<u8>>) -> (usize, usize) {
    if grid[x][y] == b'.' {
        if x > 0 && grid[x - 1][y] == b'.' { return (x - 1, y); }
        if x < grid.len() - 1 && grid[x + 1][y] == b'.' { return (x + 1, y); }
        if y > 0 && grid[x][y - 1] == b'.' { return (x, y - 1); }
        if y < grid[0].len() - 1 && grid[x][y + 1] == b'.' { return (x, y + 1); }
    }

    let (mut x, mut y) = (0, 0);
    for i in 0..grid.len() {
        for j in 0..grid[i].len() {
            if grid[i][j] == b'.' {
                (x, y) = (i, j);
                break;
            }
        }
        if x > 0 || y > 0 { break; }
    }

    (x, y)
}

fn populate(mut x: usize, mut y: usize, grid: &mut Vec<Vec<u8>>) -> bool {
    // print_grid(grid);
    let mut valid = false;
    if grid[x][y] != b'.' {
        (x, y) = next_dot(x, y, grid);

        if x == 0 && y == 0 { return is_valid(x, y, grid); }
    }

    let tiles: Vec<u8> = get_tiles_from_mask(possible_tiles_mask(x, y, &grid));
    for tile in tiles {
        grid[x][y] = tile;
        if is_valid(x, y, grid) {
            let (nx, ny) = next_dot(x, y, grid);
            if populate(nx, ny, grid) {
                valid = true;
                break;
            }
        }
        grid[x][y] = b'.';
    }

    return valid;
}

fn main() {
    let input = read_to_string("src/input").unwrap();
    let lines: Vec<Vec<u8>> = input.lines().map(|line| line.as_bytes().to_vec()).collect();

    let mut grid = lines.clone();
    let mut new_grid;
    let mut new_nodes_added = true;

    while new_nodes_added {
        new_grid = grid.clone();
        new_nodes_added = false;
        for i in 0..grid.len() {
            let row = &grid[i];
            for j in 0..row.len() {
                let tile = row[j];
                if tile != b'.' { continue; }
                let possible = possible_tiles_mask(i, j, &grid);
                let tiles = get_tiles_from_mask(possible);
                if tiles.len() == 1 {
                    new_grid[i][j] = tiles[0];
                    new_nodes_added = true;
                }
            }
        }
        grid = new_grid.clone();
    }

    print_grid(&grid);
    populate(0, 0, &mut grid);
    print_grid(&grid);

    let mut time = 0;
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
                _ => continue
            };
        }
    }

    println!("{}", time);
}
