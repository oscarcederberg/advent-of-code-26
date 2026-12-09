use std::collections::{HashSet, VecDeque};

#[allow(unused_imports)]
use advent_of_code_26::trace;
use Tile::*;

const TEST: &str = include_str!("../../input/09/test.txt");
const INPUT: &str = include_str!("../../input/09/input.txt");

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Tile {
    Obstruction,
    Damaged,
    Vertical,
    Horizontal,
    FShape,
    SevenShape,
    LShape,
    JShape
}

const NEIGHBORS: [(isize, isize); 4] = [
    (-1, 0),
    (1, 0),
    (0, -1),
    (0, 1),
];

fn add_neighbors(queue: &mut VecDeque<(usize, usize)>, grid: &Vec<Vec<Tile>>, row: usize, col: usize) {
    let (rows, cols) = (grid.len(), grid[0].len());
    for (dx, dy) in NEIGHBORS {
        let new_row = row as isize + dx;
        let new_col = col as isize + dy;
        if new_row >= 0 && new_row < rows as isize && new_col >= 0 && new_col < cols as isize {
            if grid[new_row as usize][new_col as usize] == Damaged {
                queue.push_back((new_row as usize, new_col as usize));
            }
        }
    }
}

fn cost(tile: Tile, row: usize, col: usize) -> usize {
    let base_cost = match tile {
        Vertical => 2,
        Horizontal => 3,
        FShape => 5,
        SevenShape => 7,
        LShape => 11,
        JShape => 13,
        _ => unreachable!("invalid tile for cost: {:?} at {},{}", tile, row, col),
    };
    let position_factor = 1 + row + 1000 * col;

    base_cost * position_factor
}

fn determine_tile(grid: &Vec<Vec<Tile>>, row: usize, col: usize) -> Tile {
    let mut connections = HashSet::new();
    let mut obstructions = HashSet::new();

    for (dy, dx) in NEIGHBORS {
        let new_row = row as isize + dy;
        let new_col = col as isize + dx;
        if new_row >= 0 && new_row < grid.len() as isize && new_col >= 0 && new_col < grid[0].len() as isize {
            let neighbor_tile = grid[new_row as usize][new_col as usize];
            if neighbor_tile == Damaged {
                continue;
            }

            let obstruction = match neighbor_tile {
                Obstruction => true,
                Horizontal | LShape | JShape if dy == -1 => true,
                Vertical | FShape | LShape if dx == 1 => true,
                Horizontal | FShape | SevenShape if dy == 1 => true,
                Vertical | SevenShape | JShape if dx == -1 => true,
                _ => false,
            };

            if obstruction {
                obstructions.insert((dy, dx));
                continue;
            }

            let connection = match neighbor_tile {
                Vertical | FShape | SevenShape if dy == -1 => true,
                Horizontal | SevenShape | JShape if dx == 1 => true,
                Vertical | LShape | JShape if dy == 1 => true,
                Horizontal | FShape | LShape if dx == -1 => true,
                _ => false,
            };

            if connection {
                connections.insert((dy, dx));
            }
        } else {
            obstructions.insert((dy, dx));
        }
    }

    if connections.len() != 2 {
        if obstructions.len() != 2 {
            Damaged
        } else if obstructions.contains(&(-1, 0)){
            if obstructions.contains(&(0, 1)) {
                SevenShape
            } else if obstructions.contains(&(1, 0)) {
                Horizontal
            } else {
                FShape
            }
        } else if obstructions.contains(&(0, 1)) {
            if obstructions.contains(&(1, 0)) {
                JShape
            } else {
                Vertical
            }
        } else {
            LShape
        }
    } else if connections.contains(&(-1, 0)) {
        if connections.contains(&(0, 1)) {
            LShape
        } else if connections.contains(&(1, 0)) {
            Vertical
        } else  {
            JShape
        }
    } else if connections.contains(&(0, 1)) {
        if connections.contains(&(1, 0)) {
          FShape
        } else {
            Horizontal
        }
    } else {
        SevenShape
    }
}

fn print_board(grid: &Vec<Vec<Tile>>) {
    for row in grid {
        let string = row.iter().map(|&tile| {
            match tile {
                Obstruction => '#',
                Damaged => '.',
                Vertical => '|',
                Horizontal => '-',
                FShape => 'F',
                SevenShape => '7',
                LShape => 'L',
                JShape => 'J',
            }
        }).collect::<String>();
        trace!("{}", string);
    }
}

fn part_1(input: &str) -> String {
    let mut grid: Vec<Vec<Tile>> = input.lines().map(|line| {
        line.chars().map(|char| {
            match char {
                '#' => Obstruction,
                '.' => Damaged,
                '|' => Vertical,
                '-' => Horizontal,
                'F' => FShape,
                '7' => SevenShape,
                'L' => LShape,
                'J' => JShape,
                _ => panic!("Unknown tile: {}", char),
            }
        }).collect()
    }).collect();

    let (rows, cols) = (grid.len(), grid[0].len());
    let mut queue = VecDeque::new();
    let mut microseconds = 0;

    for (row, col, tile) in [(0, 0, FShape), (0, cols - 1, SevenShape), (rows - 1, 0, LShape), (rows - 1, cols - 1, JShape)] {
        if grid[row][col] != Damaged {
            continue;
        }
        grid[row][col] = tile;
        add_neighbors(&mut queue, &grid, row, col);
    }

    for row in 0..rows {
        for col in 0..cols {
            let tile = grid[row][col];
            if tile != Damaged {
                add_neighbors(&mut queue, &grid, row, col);
            }
        }
    }

    while let Some((row, col)) = queue.pop_front() {
        if grid[row][col] != Damaged {
            continue;
        }

        let tile = determine_tile(&grid, row, col);

        if tile == Damaged {
            continue;
        }

        grid[row][col] = tile;
        add_neighbors(&mut queue, &grid, row, col);
    }

    for row in 0..rows {
        for col in 0..cols {
            let tile = grid[row][col];
            if tile != Damaged && tile != Obstruction {
                microseconds += cost(tile, row, col);
            }
        }
    }

    print_board(&grid);

    format!("{} microseconds to print", microseconds)
}

fn part_2(input: &str) -> String {
    format!("")
}

fn main() {
    println!("day 09");
    println!("part 1 (test): {}", part_1(TEST));
    println!("part 2 (test): {}", part_2(TEST));
    println!("part 1: {}", part_1(INPUT));
    println!("part 2: {}", part_2(INPUT));
}
