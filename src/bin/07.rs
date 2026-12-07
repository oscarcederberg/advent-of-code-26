use std::{collections::HashMap, sync::LazyLock};

#[allow(unused_imports)]
use advent_of_code_26::trace;
use regex::Regex;
use z3::{
    Solver,
    ast::{Int, Real},
};

const TEST: &str = include_str!("../../input/07/test.txt");
const INPUT: &str = include_str!("../../input/07/input.txt");

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
enum LocationInstruction<'a> {
    At(isize, isize),
    From(isize, isize, &'a str),
    Between(&'a str, &'a str),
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
        None => panic!("location not found: {}", name),
    }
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
                    LocationInstruction::From(x, y, captures.get(6).unwrap().as_str()),
                )
            } else if let Some(captures) = BETWEEN_REGEX.captures(line) {
                (
                    captures.get(1).unwrap().as_str(),
                    LocationInstruction::Between(
                        captures.get(2).unwrap().as_str(),
                        captures.get(3).unwrap().as_str(),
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
    let solver = Solver::new();
    input.lines().for_each(|line| {
        if let Some(captures) = AT_REGEX.captures(line) {
            let a = captures.get(1).unwrap().as_str();
            let x = captures.get(2).unwrap().as_str().parse().unwrap();
            let y = captures.get(3).unwrap().as_str().parse().unwrap();

            let a_x = Real::new_const(format!("{}_x", a));
            let a_y = Real::new_const(format!("{}_y", a));

            solver.assert(a_x.eq(&Int::from_i64(x).to_real()));
            solver.assert(a_y.eq(&Int::from_i64(y).to_real()));
        } else if let Some(captures) = FROM_REGEX.captures(line) {
            let a = captures.get(1).unwrap().as_str();
            let sign_x = if captures.get(2).unwrap().as_str() == "-" {
                -1
            } else {
                1
            };
            let x = sign_x * captures.get(3).unwrap().as_str().parse::<i64>().unwrap();
            let sign_y = if captures.get(4).unwrap().as_str() == "-" {
                -1
            } else {
                1
            };
            let y = sign_y * captures.get(5).unwrap().as_str().parse::<i64>().unwrap();
            let b = captures.get(6).unwrap().as_str();

            let a_x = Real::new_const(format!("{}_x", a));
            let a_y = Real::new_const(format!("{}_y", a));
            let b_x = Real::new_const(format!("{}_x", b));
            let b_y = Real::new_const(format!("{}_y", b));

            solver.assert(a_x.eq(&Int::from_i64(x).to_real() + &b_x));
            solver.assert(a_y.eq(&Int::from_i64(y).to_real() + &b_y));
        } else if let Some(captures) = BETWEEN_REGEX.captures(line) {
            let a = captures.get(1).unwrap().as_str();
            let b = captures.get(2).unwrap().as_str();
            let c = captures.get(3).unwrap().as_str();

            let a_x = Real::new_const(format!("{}_x", a));
            let a_y = Real::new_const(format!("{}_y", a));
            let b_x = Real::new_const(format!("{}_x", b));
            let b_y = Real::new_const(format!("{}_y", b));
            let c_x = Real::new_const(format!("{}_x", c));
            let c_y = Real::new_const(format!("{}_y", c));
            let two = Int::from_i64(2).to_real();

            solver.assert((&two * &a_x).eq(&b_x + c_x));
            solver.assert((&two * &a_y).eq(&b_y + c_y));
        } else {
            panic!("could not parse line: {}", line);
        }
    });

    solver.check();
    let model = solver.get_model().unwrap();
    let x_x = Real::new_const("X_x");
    let x_y = Real::new_const("X_y");
    let x_x_val = model.eval(&x_x, true).unwrap();
    let x_y_val = model.eval(&x_y, true).unwrap();
    let (nx, dx) = x_x_val.as_rational().unwrap();
    let (ny, dy) = x_y_val.as_rational().unwrap();
    let (x, y) = (nx / dx, ny / dy);

    format!("{},{} is the location of X", x, y)
}

fn main() {
    println!("day 07");
    println!("part 1 (test): {}", part_1(TEST));
    println!("part 2 (test): SKIPPED");
    println!("part 1: {}", part_1(INPUT));
    println!("part 2: {}", part_2(INPUT));
}
