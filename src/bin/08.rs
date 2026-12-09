#[allow(unused_imports)]
use advent_of_code_26::trace;

const TEST: &str = include_str!("../../input/08/test.txt");
const INPUT: &str = include_str!("../../input/08/input.txt");

fn part_1(input: &str) -> String {
    let lines = input.lines().map(|line| line.split_once(": ").unwrap().1).collect::<Vec<_>>();
    let (mut seed, start, length) = (lines[0].to_string(), lines[1].parse::<usize>().unwrap(), lines[2].parse::<usize>().unwrap());

    for i in 0.. {
        if seed.len() >= start + length {
            break;
        }
        trace!("step {}:", i);
        trace!("{}", seed);
        seed.push_str(&seed[i..2*i+1].chars().rev().collect::<String>());
        trace!("{}", seed);
    }

    format!("{} is the password", &seed[start-1..start+length-1])
}

fn find_letter(seed: &Vec<char>, mut index: usize) -> char {
    if index < seed.len() {
        return seed[index];
    }

    index -= seed.len();

    let root = ((8 * index + 1).isqrt() - 1) / 2;

    let start = root * (root + 1) / 2;

    let new_index = 2 * root - (index - start);

    find_letter(seed, new_index)
}

fn part_2(input: &str) -> String {
    let lines = input.lines().map(|line| line.split_once(": ").unwrap().1).collect::<Vec<_>>();
    let (seed, start, length) = (lines[0].chars().collect::<Vec<_>>(), lines[1].parse::<usize>().unwrap() + 100000000000000, lines[2].parse::<usize>().unwrap());

    let password = (start..(start + length))
        .map(|i| find_letter(&seed, i - 1))
        .collect::<String>();

    format!("{} is the password", password)
}

fn main() {
    println!("day 08");
    println!("part 1 (test): {}", part_1(TEST));
    println!("part 2 (test): {}", part_2(TEST));
    println!("part 1: {}", part_1(INPUT));
    println!("part 2: {}", part_2(INPUT));
}
