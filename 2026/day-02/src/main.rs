use std::cmp::Ordering;

use rust_aoc_utils::read_lines_from_file;

static PATTERN: &str = "roygbv";
static START: char = 'r';

fn calculate_distance(a: char, b: char) -> usize {
    // Short circuit and save on string processing
    if a == b {
        return 6;
    }

    let a_pos = PATTERN.find(a).unwrap();
    let slice: &str = &PATTERN[a_pos..];

    match slice.find(b) {
        Some(0) => 6, // Full loop around
        Some(b_pos) => b_pos,
        None => slice.len() + PATTERN.find(b).unwrap(),
    }
}

fn part1(program: &str) -> usize {
    let mut current_char = 'r';
    let mut sum: usize = 0;

    for next_char in program.chars() {
        sum += calculate_distance(current_char, next_char);
        current_char = next_char;
    }

    sum
}

fn part2(program: &str) -> usize {
    let mut chars: Vec<_> = program.chars().collect();

    chars.sort_by(|a, b| {
        let a_pos = PATTERN.find(*a).unwrap();
        let b_pos = PATTERN.find(*b).unwrap();

        match (a_pos, b_pos) {
            (0, 0) => Ordering::Equal,
            (0, _) => Ordering::Less,
            (_, 0) => Ordering::Greater,
            _ => b_pos.cmp(&a_pos),
        }
    });

    let mut current_char = START;
    let mut sum: usize = 0;

    for next_char in chars {
        sum += calculate_distance(current_char, next_char);
        current_char = next_char;
    }

    sum
}

fn main() {
    let program = &read_lines_from_file("input.txt")[0];
    println!("Solution for part 1 is {}", part1(program));
    println!("Solution for part 2 is {}", part2(program));
}

#[cfg(test)]
mod test {
    use super::{part1, part2};

    #[test]
    fn solve_example_part1() {
        assert_eq!(part1("obbvb"), 16);
    }

    #[test]
    fn solve_part2() {
        assert_eq!(part2("rybryb"), 32);
        assert_eq!(part2("vrvbvg"), 33);
        assert_eq!(part2("groovyyoyo"), 55);
        assert_eq!(part2("roygbvroygbvroygbv"), 103);
    }
}
