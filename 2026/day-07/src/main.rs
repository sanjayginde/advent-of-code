use std::collections::{HashMap, HashSet};

use regex::Regex;
use rust_aoc_utils::read_lines_from_file;

fn main() {
    let instructions = parse(&read_lines_from_file("input.txt"));

    println!("The solution to part 1 is {:?}", part_1(&instructions));
    println!("The solution to part 2 is {:?}", part_2(&instructions));
}

type Coordinates = (isize, isize);

type Instructions = HashMap<String, Vec<Instr>>;

#[derive(Debug, Hash)]
pub enum Instr {
    At(isize, isize),
    From(isize, isize, String),
    Between(String, String),
    // In Instr
    Reflect { midpoint: String, known: String },
}

pub fn part_1(instructions: &Instructions) -> Option<Coordinates> {
    let mut visited = HashSet::new();
    find_coordinates("SHOVEL", instructions, &mut visited)
}

pub fn part_2(instructions: &Instructions) -> Option<Coordinates> {
    println!(
        "WR: {:?}",
        find_coordinates("WR", instructions, &mut HashSet::new())
    );
    println!(
        "KC: {:?}",
        find_coordinates("KC", instructions, &mut HashSet::new())
    );

    let instrs = instructions.get("KC")?;
    println!("instrs: {:?}", instrs);

    let mut visited = HashSet::new();
    find_coordinates("X", instructions, &mut visited)
}

pub fn find_coordinates<'a>(
    location: &'a str,
    instructions: &'a HashMap<String, Vec<Instr>>,
    visiting: &mut HashSet<&'a str>,
) -> Option<Coordinates> {
    let instrs = instructions.get(location)?;

    if !visiting.insert(location) {
        return None;
    }

    let result = instrs.iter().find_map(|instr| match instr {
        Instr::At(x, y) => Some((*x, *y)),
        Instr::From(dx, dy, target) => {
            let (x, y) = find_coordinates(target, instructions, visiting)?;
            Some((x + *dx, y + *dy))
        }
        Instr::Between(a, b) => {
            let (ax, ay) = find_coordinates(a, instructions, visiting)?;
            let (bx, by) = find_coordinates(b, instructions, visiting)?;
            Some(((ax + bx) / 2, (ay + by) / 2))
        }
        Instr::Reflect { midpoint, known } => {
            let (mx, my) = find_coordinates(midpoint, instructions, visiting)?;
            let (x, y) = find_coordinates(known, instructions, visiting)?;
            Some((2 * mx - x, 2 * my - y))
        }
    });

    visiting.remove(location);
    result
}

pub fn parse(lines: &[String]) -> Instructions {
    let between_regex = Regex::new(r"([A-Z]+) is between ([A-Z]+) and ([A-Z]+)").unwrap();
    let at_regex = Regex::new(r"([A-Z]+) is at ([\d]+),([\d]+)").unwrap();
    let from_regex = Regex::new(r"([A-Z]+) is ([+-]?[\d]+),([+-]?[\d]+) from ([A-Z]+)").unwrap();

    let mut result = Instructions::new();
    for line in lines {
        if let Some(captures) = between_regex.captures(line) {
            let (_, [loc, a, b]) = captures.extract();
            result
                .entry(loc.into())
                .or_default()
                .push(Instr::Between(a.into(), b.into()));

            result.entry(a.into()).or_default().push(Instr::Reflect {
                midpoint: loc.into(),
                known: b.into(),
            });

            result.entry(b.into()).or_default().push(Instr::Reflect {
                midpoint: loc.into(),
                known: a.into(),
            });
        } else if let Some(captures) = at_regex.captures(line) {
            let (_, [loc, x, y]) = captures.extract();

            result.entry(loc.into()).or_default().push(Instr::At(
                x.to_string().parse().expect("Expect usize for x, got {x}"),
                y.to_string().parse().expect("Expect usize for y, got {y}"),
            ));
        } else if let Some(captures) = from_regex.captures(line) {
            let (_, [loc, dx_str, dy_str, target]) = captures.extract();

            let dx = dx_str
                .to_string()
                .parse()
                .expect("Expect isize for dx, got {ex}");
            let dy = dy_str
                .to_string()
                .parse()
                .expect("Expect isize for dy, got {dy}");

            result
                .entry(loc.into())
                .or_default()
                .push(Instr::From(dx, dy, target.into()));

            result
                .entry(target.into())
                .or_default()
                .push(Instr::From(-dx, -dy, loc.to_owned()));
        } else {
            panic!("Unrecognized line: {line}");
        }
    }

    result
}

#[cfg(test)]
mod test {
    use crate::{parse, part_1};

    const EXAMPLE: [&str; 8] = [
        "A is at 10606,13707",
        "B is +17,-161 from A",
        "C is -91,+60 from D",
        "E is at 10379,13888",
        "G is +0,-0 from H",
        "SHOVEL is between F and C",
        "F is at 9960,13817",
        "D is between E and B",
    ];

    #[test]
    fn solve_example_part1() {
        let lines: Vec<_> = EXAMPLE.iter().map(ToString::to_string).collect();
        let instructions = parse(&lines);

        assert_eq!(part_1(&instructions), Some((10185, 13797)))
    }
}
