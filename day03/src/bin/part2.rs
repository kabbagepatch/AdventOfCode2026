use std::{fs::read_to_string};

struct Point {
    x: usize,
    y: usize,
}

fn get_distance(p1: &Point, p2: &Point) -> usize {
    p2.x.abs_diff(p1.x).pow(2) + p2.y.abs_diff(p1.y).pow(2)
}

fn is_almost_square(p1: &Point, p2: &Point, p3: &Point) -> bool {
    let mut d = [
        get_distance(p1, p2),
        get_distance(p1, p3),
        get_distance(p2, p3),
    ];

    d.sort();

    d[0] > 0 && d[0] == d[1] && d[0] * 2 == d[2]
}

fn is_square(p1: &Point, p2: &Point, p3: &Point, p4: &Point) -> bool {
    let mut d = [
        get_distance(p1, p2),
        get_distance(p1, p3),
        get_distance(p1, p4),
        get_distance(p2, p3),
        get_distance(p2, p4),
        get_distance(p3, p4),
    ];

    d.sort();

    d[0] > 0 && d[0] == d[1] && d[1] == d[2] && d[2] == d[3] && d[4] == d[5] && d[4] == 2 * d[0]
}

fn has_tree(p: &Point, grid: &Vec<&[u8]>) -> bool {
    grid[p.x][p.y] == b'#'
}

fn main() {
    let input = read_to_string("src/input").unwrap();
    let grid: Vec<&[u8]> = input.lines().map(|line| line.as_bytes()).collect();
    
    let mut n_squares = 0;
    let n_rows = grid.len();
    let n_cols = grid[0].len();
    let coords: Vec<Point> = (0..n_rows).flat_map(|i| {
        return (0..n_cols).map(move |j| Point {x: i, y: j})
    }).filter(|p| has_tree(&p, &grid)).collect();

    for i in 0..coords.len() {
        let p1 = &coords[i];
        for j in i+1..coords.len() {
            let p2 = &coords[j];
            for k in j+1..coords.len() {
                let p3 = &coords[k];
                if !is_almost_square(p1, p2, p3) { continue; }
                for l in k+1..coords.len() {
                    let p4 = &coords[l];
                    if is_square(p1, p2, p3, p4) {
                        n_squares += 1;
                    }
                }
            }
        }
    }

    println!("{}", n_squares);
}
