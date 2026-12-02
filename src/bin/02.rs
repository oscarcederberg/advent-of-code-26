#[allow(unused_imports)]
use advent_of_code_26::trace;
use itertools::Itertools;
use strum::EnumCount;

const TEST_1: &str = include_str!("../../input/02/test_1.txt");
const TEST_2: &str = include_str!("../../input/02/test_2.txt");
const INPUT: &str = include_str!("../../input/02/input.txt");

#[derive(Clone, Debug, PartialEq, Eq, Hash, EnumCount)]
enum Color {
    Red,
    Orange,
    Yellow,
    Green,
    Blue,
    Violet,
}

fn part_1(input: &str) -> String {
    use Color::*;

    let distance = input
        .chars()
        .map(|c| match c {
            'r' => Red,
            'o' => Orange,
            'y' => Yellow,
            'g' => Green,
            'b' => Blue,
            'v' => Violet,
            _ => panic!("Unknown color: {}", c),
        })
        .fold((0, Red), |(distance, current_color), next_color| {
            let current_index = current_color as usize;
            let next_index = next_color.clone() as usize;
            let distance = if next_index > current_index {
                distance - current_index + next_index
            } else {
                distance + Color::COUNT - current_index + next_index
            };

            (distance, next_color)
        })
        .0;
    format!("{}", distance)
}

fn part_2(input: &str) -> String {
    use Color::*;

    let distance = input
        .chars()
        .map(|c| match c {
            'r' => Red,
            'o' => Orange,
            'y' => Yellow,
            'g' => Green,
            'b' => Blue,
            'v' => Violet,
            _ => panic!("Unknown color: {}", c),
        })
        .sorted_unstable_by_key(|color| {
            if *color == Red {
                isize::MIN
            } else {
                -((color.clone() as usize) as isize)
            }
        })
        .fold((0, Red), |(distance, current_color), next_color| {
            let current_index = current_color as usize;
            let next_index = next_color.clone() as usize;
            let distance = if next_index > current_index {
                distance - current_index + next_index
            } else {
                distance + Color::COUNT - current_index + next_index
            };

            (distance, next_color)
        })
        .0;
    format!("{}", distance)
}

fn main() {
    println!("day 02");
    println!("part 1 (test): {}", part_1(TEST_1));
    println!("part 2 (test): {}", part_2(TEST_2));
    println!("part 1: {}", part_1(INPUT));
    println!("part 2: {}", part_2(INPUT));
}
