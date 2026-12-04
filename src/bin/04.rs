use Color::*;
#[allow(unused_imports)]
use advent_of_code_26::trace;
use itertools::Itertools;
use strum::EnumIter;

const TEST_1: &str = include_str!("../../input/04/test_1.txt");
const TEST_2: &str = include_str!("../../input/04/test_2.txt");
const INPUT: &str = include_str!("../../input/04/input.txt");

#[derive(Clone, Copy, Debug, PartialEq, Eq, EnumIter)]
enum Color {
    Red,
    Orange,
    Yellow,
    Green,
    Blue,
    Violet,
}

fn find_minimal_instructions(barcode: &Vec<Option<Color>>) -> Vec<Option<Color>> {
    for i in 1..barcode.len() {
        let mut chunks = barcode.chunks(i);
        let first_chunk = chunks.next().unwrap().to_vec();

        if let Some(instructions) = chunks
            .try_fold(first_chunk, |pattern, chunk| {
                pattern.iter().zip_longest(chunk).map(|pair| {
                let (a, b) = pair.or_else(|| &None, || &None);
                if a.is_none() {
                    Some(*b)
                } else if b.is_none() || a.unwrap() == b.unwrap() {
                    Some(*a)
                } else {
                    None
                }
            }).collect::<Option<Vec<_>>>()
        }) {
            return instructions
        }
    }

    barcode.clone()
}

fn part_1(input: &str) -> String {
    let barcodes: Vec<Vec<Option<Color>>> = input
        .lines()
        .map(|line| {
            line.chars()
                .map(|char| match char {
                    'r' => Some(Red),
                    'o' => Some(Orange),
                    'y' => Some(Yellow),
                    'g' => Some(Green),
                    'b' => Some(Blue),
                    'v' => Some(Violet),
                    '?' => None,
                    _ => panic!("unknown char: {}", char),
                })
                .collect()
        })
        .collect();

    let instructions: Vec<Vec<Option<Color>>> = barcodes
        .into_iter()
        .map(|barcode| find_minimal_instructions(&barcode))
        .collect();

    trace!("instructions: {:?}", instructions);

    let count = instructions.iter().map(|instr| instr.len()).sum::<usize>();

    format!("{} instructions", count)
}

fn part_2(input: &str) -> String {
    let barcode: Vec<Option<Color>> = input
        .lines()
        .flat_map(|line| {
            line.chars()
                .map(|char| match char {
                    'r' => Some(Red),
                    'o' => Some(Orange),
                    'y' => Some(Yellow),
                    'g' => Some(Green),
                    'b' => Some(Blue),
                    'v' => Some(Violet),
                    '?' => None,
                    _ => panic!("unknown char: {}", char),
                })
                .collect::<Vec<_>>()
        })
        .collect();

    trace!("barcode: {:?}", barcode);

    let instructions = find_minimal_instructions(&barcode);

    trace!("instructions: {:?}", instructions);

    format!("{} instructions", instructions.len())
}

fn main() {
    println!("day 04");
    println!("part 1 (test): {}", part_1(TEST_1));
    println!("part 2 (test): {}", part_2(TEST_2));
    println!("part 1: {}", part_1(INPUT));
    println!("part 2: {}", part_2(INPUT));
}
