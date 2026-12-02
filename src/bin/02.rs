use std::collections::HashMap;

#[allow(unused_imports)]
use advent_of_code_26::trace;
use itertools::Itertools;

const TEST_1: &str = include_str!("../../input/02/test_1.txt");
const TEST_2: &str = include_str!("../../input/02/test_2.txt");
const INPUT: &str = include_str!("../../input/02/input.txt");

#[derive(Debug, PartialEq, Eq, Hash)]
enum Color {
    Red,
    Orange,
    Yellow,
    Green,
    Blue,
    Violet
}

fn part_1(input: &str) -> String {
    use Color::*;

    let indicies = HashMap::from([(Red, 0), (Orange, 1), (Yellow, 2), (Green, 3), (Blue, 4), (Violet, 5)]);
    let distance = input.chars().map(|c| match c {
        'r' => Red,
        'o' => Orange,
        'y' => Yellow,
        'g' => Green,
        'b' => Blue,
        'v' => Violet,
        _ => panic!("Unknown color: {}", c)
    }).fold((0, Red), |(distance, current_color), next_color| {
        let current_index = indicies[&current_color];
        let next_index = indicies[&next_color];

        if current_index == next_index {
            (distance + indicies.len(), next_color)
        } else if next_index > current_index {
            (distance + (next_index - current_index) , next_color)
        } else {
            (distance + indicies.len() - current_index + next_index, next_color)
        }
    }).0;
    format!("{}", distance)
}

fn part_2(input: &str) -> String {
    use Color::*;

    let indicies = HashMap::from([(Red, 0), (Orange, 1), (Yellow, 2), (Green, 3), (Blue, 4), (Violet, 5)]);
    let sorted_indicies = HashMap::from([(Red, 0), (Violet, 1), (Blue, 2), (Green, 3), (Yellow, 4), (Orange, 5)]);
    let distance = input.chars().map(|c| match c {
        'r' => Red,
        'o' => Orange,
        'y' => Yellow,
        'g' => Green,
        'b' => Blue,
        'v' => Violet,
        _ => panic!("Unknown color: {}", c)
    }).sorted_unstable_by_key(|color| sorted_indicies[color])
    .fold((0, Red), |(distance, current_color), next_color| {
        let current_index = indicies[&current_color];
        let next_index = indicies[&next_color];

        if current_index == next_index {
            (distance + indicies.len(), next_color)
        } else if next_index > current_index {
            (distance + (next_index - current_index) , next_color)
        } else {
            (distance + indicies.len() - current_index + next_index, next_color)
        }
    }).0;
    format!("{}", distance)
}

fn main() {
    println!("day 02");
    println!("part 1 (test): {}", part_1(TEST_1));
    println!("part 2 (test): {}", part_2(TEST_2));
    println!("part 1: {}", part_1(INPUT));
    println!("part 2: {}", part_2(INPUT));
}
