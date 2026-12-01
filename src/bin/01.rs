use itertools::Itertools;

#[allow(unused_imports)]
use advent_of_code_26::trace;

const TEST: &str = include_str!("../../input/01/test.txt");
const INPUT: &str = include_str!("../../input/01/input.txt");

fn part_1(input: &str) -> String {
    let count = input
        .lines()
        .map(|string| string.parse::<u64>().unwrap())
        .counts()
        .into_iter()
        .sorted_by_key(|&(_, value)| -(value as i64))
        .take(3)
        .fold(1, |acc, (id, _)| acc * id);
    format!("{}", count)
}

fn part_2(input: &str) -> String {
    let count = input
        .lines()
        .map(|string| string.parse::<u64>().unwrap())
        .counts()
        .into_iter()
        .sorted_by_key(|&(_, value)| value as i64)
        .take(3)
        .fold(1, |acc, (id, _)| acc * id);
    format!("{}", count)
}

fn main() {
    println!("day 01");
    println!("part 1 (test): {}", part_1(TEST));
    println!("part 2 (test): {}", part_2(TEST));
    println!("part 1: {}", part_1(INPUT));
    println!("part 2: {}", part_2(INPUT));
}
