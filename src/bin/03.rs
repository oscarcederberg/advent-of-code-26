use std::collections::HashSet;

#[allow(unused_imports)]
use advent_of_code_26::trace;
use itertools::Itertools;

const TEST_1: &str = include_str!("../../input/03/test_1.txt");
const TEST_2: &str = include_str!("../../input/03/test_2.txt");
const INPUT: &str = include_str!("../../input/03/input.txt");

fn part_1(input: &str) -> String {
    let (max_col, max_row) = (input.lines().next().unwrap().len(), input.lines().count());
    let mut cols = vec![HashSet::new(); max_col];
    let mut rows = vec![HashSet::new(); max_row];

    input.lines().enumerate().for_each(|(y, line)| {
        line.chars().enumerate().for_each(|(x, c)| {
            if c == '#' {
                cols[x].insert(y);
                rows[y].insert(x);
            }
        });
    });

    let squares = cols.iter().enumerate().fold(0, |squares, (x, col)| {
        col.iter().fold(squares, |squares, &y| {
            rows[y].iter().fold(squares, |squares, &x2| {
                if x2 <= x {
                    return squares;
                }

                cols[x2].iter().fold(squares, |squares, &y2| {
                    if y2 <= y {
                        return squares;
                    }

                    if rows[y2].contains(&x) && cols[x].contains(&y2) && x2 - x == y2 - y {
                        return squares + 1;
                    }
                    squares
                })
            })
        })
    });
    format!("{} squares", squares)
}

fn part_2(input: &str) -> String {
    let trees = input
        .lines()
        .enumerate()
        .flat_map(|(y, line)| {
            line.chars()
                .enumerate()
                .fold(HashSet::new(), |mut set, (x, c)| {
                    if c == '#' {
                        set.insert((x as isize, y as isize));
                    }
                    set
                })
        })
        .collect::<HashSet<_>>();

    let squares = trees
        .iter()
        .array_combinations()
        .fold(0, |squares, [&(x1, y1), &(x2, y2)]| {
            let (dx, dy) = (x2 - x1, y2 - y1);

            if (dx + dy) % 2 != 0 {
                return squares;
            }

            if trees.contains(&((x1 + x2 - dy) / 2, (y1 + y2 + dx) / 2))
                && trees.contains(&((x1 + x2 + dy) / 2, (y1 + y2 - dx) / 2))
            {
                return squares + 1;
            }
            squares
        })
        / 2;
    format!("{} squares", squares)
}

fn main() {
    println!("day 03");
    println!("part 1 (test): {}", part_1(TEST_1));
    println!("part 2 (test): {}", part_2(TEST_2));
    println!("part 1: {}", part_1(INPUT));
    println!("part 2: {}", part_2(INPUT));
}
