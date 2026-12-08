use std::collections::HashMap;

use regex::Regex;
use rust_aoc_utils::read_lines_from_file;

fn main() {
    let instructions = parse(&read_lines_from_file("input.txt"));

    println!("The solution to part 1 is {:?}", part_1(&instructions));
    //
}

type Coordinates = (isize, isize);

type Instructions = HashMap<String, Instr>;

#[derive(Debug)]
pub enum Instr {
    At(isize, isize),
    From(isize, isize, String),
    Between(String, String),
}

pub fn part_1(instrs: &Instructions) -> Coordinates {
    find_coordinates("SHOVEL", instrs)
}

pub fn find_coordinates(location: &str, instructions: &Instructions) -> Coordinates {
    let instr = instructions
        .get(location)
        .expect("Couldn't find a SHOVEL instruction");

    match instr {
        Instr::At(x, y) => (*x, *y),
        Instr::From(dx, dy, target) => {
            let c = find_coordinates(target, instructions);
            (c.0 + dx, c.1 + dy)
        }
        Instr::Between(a, b) => {
            let loc_1 = find_coordinates(a, instructions);
            let loc_2 = find_coordinates(b, instructions);

            let x = (loc_1.0 + loc_2.0) / 2;
            let y = (loc_1.1 + loc_2.1) / 2;
            (x, y)
        }
    }
}

pub fn parse(lines: &[String]) -> Instructions {
    let between_regex = Regex::new(r"([A-Z]+) is between ([A-Z]+) and ([A-Z]+)").unwrap();
    let at_regex = Regex::new(r"([A-Z]+) is at ([\d]+),([\d]+)").unwrap();
    let from_regex = Regex::new(r"([A-Z]+) is ([+-]?[\d]+),([+-]?[\d]+) from ([A-Z]+)").unwrap();

    let mut result = HashMap::new();
    for line in lines {
        if let Some(captures) = between_regex.captures(line) {
            let (_, [loc, a, b]) = captures.extract();
            result.insert(loc.into(), Instr::Between(a.into(), b.into()));
        } else if let Some(captures) = at_regex.captures(line) {
            let (_, [loc, x, y]) = captures.extract();
            result.insert(
                loc.into(),
                Instr::At(
                    x.to_string().parse().expect("Expect usize for x, got {x}"),
                    y.to_string().parse().expect("Expect usize for y, got {y}"),
                ),
            );
        } else if let Some(captures) = from_regex.captures(line) {
            let (_, [loc, dx, dy, target]) = captures.extract();
            result.insert(
                loc.into(),
                Instr::From(
                    dx.to_string()
                        .parse()
                        .expect("Expect isize for dx, got {ex}"),
                    dy.to_string()
                        .parse()
                        .expect("Expect isize for dy, got {dy}"),
                    target.into(),
                ),
            );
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

        assert_eq!(part_1(&instructions), (10185, 13797))
    }
}
