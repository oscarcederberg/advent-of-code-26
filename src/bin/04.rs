#[allow(unused_imports)]
use advent_of_code_26::trace;
use strum::{EnumIter};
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

fn find_minimal_instructions(barcode: Vec<Option<Color>>) -> Vec<Option<Color>> {
    if barcode.iter().all(|color| *color == None) {
        return Vec::from([None]);
    }

    for i in 0..barcode.len() {
        let chunks = barcode.chunks(i + 1).collect::<Vec<_>>();
        let mut pattern = chunks[0].into_iter().cloned().collect::<Vec<_>>();
        let mut found = true;

        for chunk in chunks.into_iter().skip(1) {
            for i in 0..chunk.len() {
                let (a, b) = (pattern[i].clone(), chunk[i].clone());
                if a.is_none() || b.is_none() || a.unwrap() == b.clone().unwrap() {
                    if b.is_some() {
                        pattern[i] = b;
                    }
                } else {
                    found = false;
                }
            }
        }

        if found {
            return pattern;
        }
    }

    unreachable!("no valid instructions found for barcode: {:?}", barcode);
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
        .map(|barcode| find_minimal_instructions(barcode))
        .collect();

    trace!("instructions: {:?}", instructions);

    let count = instructions.iter().map(|instr| instr.len()).sum::<usize>();

    format!("{}", count)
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
