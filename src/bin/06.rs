use std::collections::{HashMap, HashSet, VecDeque};

#[allow(unused_imports)]
use advent_of_code_26::trace;
use strum::{EnumIter, IntoEnumIterator};

const TEST: &str = include_str!("../../input/06/test.txt");
const INPUT: &str = include_str!("../../input/06/input.txt");

#[derive(Clone, Copy, EnumIter)]
enum Rotation {
    North,
    East,
    South,
    West,
}

fn find_shortest_path<'a>(
    adjacents: &'a HashMap<&'a str, Vec<&'a str>>,
    start: &'a str,
    end: &'a str,
) -> Vec<&'a str> {
    let mut queue = VecDeque::new();
    let mut seen = HashSet::new();
    queue.push_back((start, vec![start]));
    seen.insert(start);

    while let Some((current, path)) = queue.pop_front() {
        if current == end {
            return path;
        }
        for &neighbor in &adjacents[current] {
            if !seen.contains(neighbor) {
                let mut new_path = path.clone();
                new_path.push(neighbor);
                queue.push_back((neighbor, new_path));
                seen.insert(neighbor);
            }
        }
    }

    unreachable!("no path found");
}

fn transform_lamp_position(
    position: (isize, isize),
    rotation: Rotation,
    flipped: bool,
    lamps_per_side: isize,
) -> (isize, isize) {
    let (mut x, mut y) = position;

    if flipped {
        std::mem::swap(&mut x, &mut y);
    }

    match rotation {
        Rotation::North => {}
        Rotation::East => {
            let tmp = x;
            x = y;
            y = lamps_per_side - 1 - tmp;
        }
        Rotation::South => {
            x = lamps_per_side - 1 - x;
            y = lamps_per_side - 1 - y;
        }
        Rotation::West => {
            let tmp = x;
            x = lamps_per_side - 1 - y;
            y = tmp;
        }
    }

    (x, y)
}

fn part_1(input: &str) -> String {
    let adjacents: HashMap<&str, Vec<&str>> = input
        .lines()
        .map(|line| line.split_once('-').unwrap())
        .flat_map(|(first, rest)| rest.split(',').map(move |other| (first, other)))
        .fold(HashMap::new(), |mut acc, (first, other)| {
            acc.entry(first).or_insert_with(Vec::new).push(other);
            acc.entry(other).or_insert_with(Vec::new).push(first);
            acc
        });

    let total_lamps: usize = adjacents.keys().count();
    let iterations_needed = total_lamps.isqrt() / 2;

    let mut previous = *adjacents.iter().find(|&(_, v)| v.len() == 2).unwrap().0;
    let mut neighbours = adjacents[previous].clone();
    let mut current = "";

    for _ in 0..iterations_needed {
        current = adjacents
            .keys()
            .find(|&&lamp| {
                adjacents[neighbours[0]].contains(&lamp)
                    && adjacents[neighbours[1]].contains(&lamp)
                    && lamp != previous
            })
            .unwrap();
        neighbours = adjacents[current]
            .iter()
            .filter(|&lamp| !adjacents[lamp].contains(&previous))
            .cloned()
            .collect();
        previous = current;
    }

    format!("{} is the lamp in the middle", current)
}

fn part_2(
    input: &str,
    pos_1: (isize, isize),
    pos_2: (isize, isize),
    pos_3: (isize, isize),
    lamp_to_find: &str,
) -> String {
    let adjacents: HashMap<&str, Vec<&str>> = input
        .lines()
        .map(|line| line.split_once('-').unwrap())
        .flat_map(|(first, rest)| rest.split(',').map(move |other| (first, other)))
        .fold(HashMap::new(), |mut acc, (first, other)| {
            acc.entry(first).or_insert_with(Vec::new).push(other);
            acc.entry(other).or_insert_with(Vec::new).push(first);
            acc
        });

    let total_lamps: usize = adjacents.keys().count();
    let lamps_per_side = total_lamps.isqrt() as isize;
    let corners: Vec<&str> = adjacents
        .iter()
        .filter(|(_, neighbours)| neighbours.len() == 2)
        .map(|(lamp, _)| *lamp)
        .collect();

    let path_to_corner_1 = find_shortest_path(&adjacents, corners[0], corners[1]);
    let path_to_corner_2 = find_shortest_path(&adjacents, corners[0], corners[2]);
    let (top_side, bottom_side) = if path_to_corner_1.len() > lamps_per_side as usize {
        (
            path_to_corner_2,
            find_shortest_path(&adjacents, corners[3], corners[1]),
        )
    } else if path_to_corner_2.len() > lamps_per_side as usize {
        (
            path_to_corner_1,
            find_shortest_path(&adjacents, corners[3], corners[2]),
        )
    } else {
        (
            path_to_corner_1,
            find_shortest_path(&adjacents, corners[2], corners[3]),
        )
    };

    let mut positions = HashMap::new();
    for i in 0..lamps_per_side as usize {
        for (j, node) in find_shortest_path(&adjacents, top_side[i], bottom_side[i])
            .iter()
            .enumerate()
        {
            positions.insert(*node, (i as isize, j as isize));
        }
    }

    let mut found_position = None;

    for rotation in Rotation::iter() {
        for flipped in [false, true] {
            let pos_1_transformed = transform_lamp_position(positions["1"], rotation, flipped, lamps_per_side);
            let pos_2_transformed = transform_lamp_position(positions["2"], rotation, flipped, lamps_per_side);
            let pos_3_transformed = transform_lamp_position(positions["3"], rotation, flipped, lamps_per_side);

            let (offset_x, offset_y) = (pos_1.0 - pos_1_transformed.0, pos_1.1 - pos_1_transformed.1);
            if pos_2_transformed == (pos_2.0 - offset_x, pos_2.1 - offset_y)
                && pos_3_transformed == (pos_3.0 - offset_x, pos_3.1 - offset_y)
            {
                let position_transformed = transform_lamp_position(
                    positions[lamp_to_find],
                    rotation,
                    flipped,
                    lamps_per_side,
                );
                found_position = Some((position_transformed.0 + offset_x, position_transformed.1 + offset_y));
                break;
            }
        }
    }

    let (x, y) = found_position.unwrap();
    format!("{},{} is the position of lamp {}", x, y, lamp_to_find)
}

fn main() {
    println!("day 06");
    println!("part 1 (test): {}", part_1(TEST));
    println!(
        "part 2 (test): {}",
        part_2(TEST, (11, 20), (10, 22), (12, 20), "7")
    );
    println!("part 1: {}", part_1(INPUT));
    println!(
        "part 2: {}",
        part_2(INPUT, (47, 30), (29, 59), (56, 35), "2026")
    );
}
