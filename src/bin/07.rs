use std::{collections::HashMap, sync::LazyLock};

#[allow(unused_imports)]
use advent_of_code_26::trace;
use regex::Regex;

const TEST: &str = include_str!("../../input/07/test.txt");
const INPUT: &str = include_str!("../../input/07/input.txt");

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
enum LocationInstruction {
    At(isize, isize),
    From(isize, isize, String),
    Between(String, String),
    Reflection(String, String),
}

static AT_REGEX: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"([A-Z]+) is at (\d+),(\d+)$").unwrap());
static FROM_REGEX: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"([A-Z]+) is ([+-]?)(\d+),([+-]?)(\d+) from ([A-Z]+)$").unwrap());
static BETWEEN_REGEX: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"([A-Z]+) is between ([A-Z]+) and ([A-Z]+)$").unwrap());

fn find_location(locations: &HashMap<&str, LocationInstruction>, name: &str) -> (isize, isize) {
    match locations.get(name) {
        Some(LocationInstruction::At(x, y)) => (*x, *y),
        Some(LocationInstruction::From(dx, dy, from)) => {
            let (fx, fy) = find_location(locations, from);
            (fx + dx, fy + dy)
        }
        Some(LocationInstruction::Between(a, b)) => {
            let (ax, ay) = find_location(locations, a);
            let (bx, by) = find_location(locations, b);
            ((ax + bx) / 2, (ay + by) / 2)
        }
        Some(LocationInstruction::Reflection(a, b)) => {
            let (ax, ay) = find_location(locations, a);
            let (bx, by) = find_location(locations, b);
            (2 * ax - bx, 2 * ay - by)
        }
        None => panic!("location not found: {}", name),
    }
}

fn find_uncertain_location(
    locations: &HashMap<&str, Vec<LocationInstruction>>,
    lookups: &HashMap<LocationInstruction, Vec<&str>>,
    name: &str,
) -> (isize, isize) {
    let isntructions = locations.get(name);

    if isntructions.is_none() {
        panic!("location not found: {}", name);
    }

    for instruction in isntructions.unwrap() {
    }
    panic!("uncertain location not found: {}", name);
}

fn part_1(input: &str) -> String {
    let locations: HashMap<&str, LocationInstruction> = input
        .lines()
        .map(|line| {
            if let Some(captures) = AT_REGEX.captures(line) {
                (
                    captures.get(1).unwrap().as_str(),
                    LocationInstruction::At(
                        captures.get(2).unwrap().as_str().parse().unwrap(),
                        captures.get(3).unwrap().as_str().parse().unwrap(),
                    ),
                )
            } else if let Some(captures) = FROM_REGEX.captures(line) {
                let sign_x = if captures.get(2).unwrap().as_str() == "-" {
                    -1
                } else {
                    1
                };
                let x = sign_x * captures.get(3).unwrap().as_str().parse::<isize>().unwrap();
                let sign_y = if captures.get(4).unwrap().as_str() == "-" {
                    -1
                } else {
                    1
                };
                let y = sign_y * captures.get(5).unwrap().as_str().parse::<isize>().unwrap();

                (
                    captures.get(1).unwrap().as_str(),
                    LocationInstruction::From(x, y, captures.get(6).unwrap().as_str().to_string()),
                )
            } else if let Some(captures) = BETWEEN_REGEX.captures(line) {
                (
                    captures.get(1).unwrap().as_str(),
                    LocationInstruction::Between(
                        captures.get(2).unwrap().as_str().to_string(),
                        captures.get(3).unwrap().as_str().to_string(),
                    ),
                )
            } else {
                panic!("could not parse line: {}", line);
            }
        })
        .collect();

    trace!("locations: {:?}", locations);

    let (shovel_x, shovel_y) = find_location(&locations, "SHOVEL");

    format!("{},{} is the location of SHOVEL", shovel_x, shovel_y)
}

fn part_2(input: &str) -> String {
    let mut locations: HashMap<&str, Vec<LocationInstruction>> = HashMap::new();
    let mut lookups: HashMap<LocationInstruction, Vec<&str>> = HashMap::new();
    input.lines().for_each(|line| {
        if let Some(captures) = AT_REGEX.captures(line) {
            let name = captures.get(1).unwrap().as_str();
            let x = captures.get(2).unwrap().as_str().parse().unwrap();
            let y = captures.get(3).unwrap().as_str().parse().unwrap();
            let instr = LocationInstruction::At(x, y);

            locations.entry(name).or_default().push(instr.clone());
            lookups.entry(instr).or_default().push(name);
        } else if let Some(captures) = FROM_REGEX.captures(line) {
            let a = captures.get(1).unwrap().as_str();
            let sign_x = if captures.get(2).unwrap().as_str() == "-" {
                -1
            } else {
                1
            };
            let x = sign_x * captures.get(3).unwrap().as_str().parse::<isize>().unwrap();
            let sign_y = if captures.get(4).unwrap().as_str() == "-" {
                -1
            } else {
                1
            };
            let y = sign_y * captures.get(5).unwrap().as_str().parse::<isize>().unwrap();
            let b = captures.get(6).unwrap().as_str();

            let instr_a = LocationInstruction::From(x, y, b.to_string());
            let instr_b = LocationInstruction::From(-x, -y, a.to_string());

            locations.entry(a).or_default().push(instr_a.clone());
            locations.entry(b).or_default().push(instr_b.clone());
            lookups.entry(instr_a).or_default().push(a);
            lookups.entry(instr_b).or_default().push(b);
        } else if let Some(captures) = BETWEEN_REGEX.captures(line) {
            let a = captures.get(1).unwrap().as_str();
            let b = captures.get(2).unwrap().as_str();
            let c = captures.get(3).unwrap().as_str();

            let instr_a = LocationInstruction::Between(b.to_string(), c.to_string());
            let instr_b = LocationInstruction::Between(c.to_string(), a.to_string());
            let instr_c = LocationInstruction::Between(b.to_string(), a.to_string());

            locations.entry(a).or_default().push(instr_a.clone());
            locations.entry(b).or_default().push(instr_b.clone());
            locations.entry(c).or_default().push(instr_c.clone());
            lookups.entry(instr_a).or_default().push(a);
            lookups.entry(instr_b).or_default().push(b);
            lookups.entry(instr_c).or_default().push(c);
        } else {
            panic!("could not parse line: {}", line);
        }
    });

    trace!("locations: {:?}", locations);

    let (quantum_uncertainty_x, quantum_uncertainty_y) =
        find_uncertain_location(&locations, &lookups, "X");
    format!(
        "{},{} is the location of X",
        quantum_uncertainty_x, quantum_uncertainty_y
    )
}

fn main() {
    println!("day 07");
    println!("part 1 (test): {}", part_1(TEST));
    println!("part 1: {}", part_1(INPUT));
    println!("part 2: {}", part_2(INPUT));
}
