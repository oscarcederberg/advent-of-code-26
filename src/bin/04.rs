use std::collections::VecDeque;

#[allow(unused_imports)]
use advent_of_code_26::trace;
use memoize::memoize;
use strum::{EnumIter, IntoEnumIterator};
use Color::*;

const TEST_1: &str = include_str!("../../input/04/test_1.txt");
const TEST_2: &str = include_str!("../../input/04/test_2.txt");
const INPUT: &str = include_str!("../../input/04/input.txt");

#[derive(Clone, Debug, PartialEq, Eq, Hash, EnumIter)]
enum Color {
    Red,
    Orange,
    Yellow,
    Green,
    Blue,
    Violet,
}

#[memoize]
fn find_minimal_instructions(barcode: Vec<Option<Color>>) -> Vec<Color> {
    if barcode.iter().all(|color| *color == None) {
        return Vec::from([Red]);
    }

    let mut queue: VecDeque<Vec<Color>> = Color::iter()
        .map(|color| vec![color])
        .collect();

    while let Some(instructions) = queue.pop_front() {
        let pattern = instructions.iter().cycle().take(barcode.len()).cloned().collect::<Vec<_>>();
        if barcode.iter().zip(pattern.iter()).all(|(b, p)| b.is_none() || *b == Some(p.clone())) {
            return instructions;
        } else {
            Color::iter().for_each(|color| {
                let mut new_instructions = instructions.clone();
                new_instructions.push(color);
                queue.push_back(new_instructions);
            });
        }
    }
    unreachable!("no valid instructions found for barcode: {:?}", barcode);
}


#[memoize]
fn find_minimal_instructions_2(barcode: Vec<Option<Color>>) -> Vec<Color> {
    if barcode.iter().all(|color| *color == None) {
        return Vec::from([Red]);
    }

    for i in 0..barcode.len() {
        let chunks = barcode.chunks(i + 1).collect::<Vec<_>>();

        (0..i+1).all(|index| chunks[0][index] == chunks[1][index] || chunks[1][index].is_none());
    }

    Vec::new()
}

fn part_1(input: &str) -> String {
    let barcodes: Vec<Vec<Option<Color>>> = input
        .lines()
        .map(|line| line
            .chars()
            .map(|char| match char {
                'r' => Some(Red),
                'o' => Some(Orange),
                'y' => Some(Yellow),
                'g' => Some(Green),
                'b' => Some(Blue),
                'v' => Some(Violet),
                '?' => None,
                _ => panic!("unknown char: {}", char),
            }).collect())
        .collect();

    let instructions: Vec<Vec<Color>> = barcodes
        .into_iter()
        .map(|barcode| find_minimal_instructions(barcode))
        .collect();

    trace!("instructions: {:?}", instructions);

    let count = instructions.iter().map(|instr| instr.len()).sum::<usize>();

    format!("{}", count)
}

fn part_2(input: &str) -> String {
    let barcode: Vec<Option<Color>> = input
        .lines()
        .flat_map(|line| line
            .chars()
            .map(|char| match char {
                'r' => Some(Red),
                'o' => Some(Orange),
                'y' => Some(Yellow),
                'g' => Some(Green),
                'b' => Some(Blue),
                'v' => Some(Violet),
                '?' => None,
                _ => panic!("unknown char: {}", char),
            }).collect::<Vec<_>>())
        .collect();

    trace!("barcode: {:?}", barcode);

    let instructions = find_minimal_instructions(barcode);

    trace!("instructions: {:?}", instructions);

    format!("{}", instructions.len())
}

fn main() {
    println!("day 04");
    println!("part 1 (test): {}", part_1(TEST_1));
    println!("part 2 (test): {}", part_2(TEST_2));
    println!("part 1: {}", part_1(INPUT));
    println!("part 2: {}", part_2(INPUT));
}
