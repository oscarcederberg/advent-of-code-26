use std::collections::HashSet;

use Button::*;
#[allow(unused_imports)]
use advent_of_code_26::trace;

const TEST: &str = include_str!("../../input/05/test.txt");
const INPUT: &str = include_str!("../../input/05/input.txt");

#[derive(Debug, Hash, PartialEq, Eq)]
enum Button {
    Append(usize),
    Multiply(usize),
    Divide(usize),
    Replace(usize, usize),
    Octal,
    Backspace,
}

fn find_reachable_numbers(
    buttons: &[Button],
    seen: &mut HashSet<usize>,
    depth: usize,
    current: usize,
) {
    seen.insert(current);

    if depth == 0 {
        return;
    }

    buttons.iter().for_each(|button| {
        let number = match button {
            Append(n) => 10 * current + n,
            Multiply(n) => current * n,
            Divide(n) => current / n,
            Replace(a, b) => format!("{}", current)
                .replace(&a.to_string(), &b.to_string())
                .parse()
                .unwrap(),
            Octal => format!("{:o}", current).parse().unwrap(),
            Backspace => current / 10,
        };

        if seen.contains(&number) {
            return;
        }

        find_reachable_numbers(buttons, seen, depth - 1, number);
    });
}

fn find_all_numbers(buttons: &[Button], seen: &mut HashSet<usize>, current: usize) {
    seen.insert(current);

    buttons.iter().for_each(|button| {
        let number = match button {
            Append(n) => 10 * current + n,
            Multiply(n) => current * n,
            Divide(n) => current / n,
            Replace(a, b) => format!("{}", current)
                .replace(&a.to_string(), &b.to_string())
                .parse()
                .unwrap(),
            Octal => format!("{:o}", current).parse().unwrap(),
            Backspace => current / 10,
        };

        if seen.contains(&number) || number > 9999 {
            return;
        }

        find_all_numbers(buttons, seen, number);
    });
}

fn part_1(input: &str) -> String {
    let buttons = input
        .split(" ")
        .map(|word| {
            let chars = word.chars().collect::<Vec<_>>();
            if chars.len() == 3 {
                Append(chars.get(1).unwrap().to_digit(10).unwrap() as usize)
            } else if chars[1] == '*' {
                Multiply(chars[2].to_digit(10).unwrap() as usize)
            } else if chars[1] == '/' {
                Divide(chars[2].to_digit(10).unwrap() as usize)
            } else if chars[2] == '-' {
                let a = chars[1].to_digit(10).unwrap() as usize;
                let b = chars[4].to_digit(10).unwrap() as usize;
                Replace(a, b)
            } else if chars[1] == 'o' {
                Octal
            } else if chars[1] == 'b' {
                Backspace
            } else {
                panic!("unknown button: {}", word);
            }
        })
        .collect::<Vec<_>>();

    trace!("buttons: {:?}", buttons);

    let mut seen_numbers = HashSet::new();
    find_reachable_numbers(&buttons, &mut seen_numbers, 3, 0);
    let sum = seen_numbers.iter().sum::<usize>();

    format!("{} is the sum", sum)
}

fn part_2(input: &str) -> String {
    let buttons = input
        .split(" ")
        .map(|word| {
            let chars = word.chars().collect::<Vec<_>>();
            if chars.len() == 3 {
                Append(chars.get(1).unwrap().to_digit(10).unwrap() as usize)
            } else if chars[1] == '*' {
                Multiply(chars[2].to_digit(10).unwrap() as usize)
            } else if chars[1] == '/' {
                Divide(chars[2].to_digit(10).unwrap() as usize)
            } else if chars[2] == '-' {
                let a = chars[1].to_digit(10).unwrap() as usize;
                let b = chars[4].to_digit(10).unwrap() as usize;
                Replace(a, b)
            } else if chars[1] == 'o' {
                Octal
            } else if chars[1] == 'b' {
                Backspace
            } else {
                panic!("unknown button: {}", word);
            }
        })
        .collect::<Vec<_>>();

    let mut seen_numbers = HashSet::new();

    find_all_numbers(&buttons, &mut seen_numbers, 0);

    let sum = seen_numbers.iter().sum::<usize>();

    format!("{} is the sum", sum)
}

fn main() {
    println!("day 05");
    println!("part 1 (test): {}", part_1(TEST));
    println!("part 2 (test): {}", part_2(TEST));
    println!("part 1: {}", part_1(INPUT));
    println!("part 2: {}", part_2(INPUT));
}
