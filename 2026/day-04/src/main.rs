use std::collections::HashSet;

use itertools::{Itertools, repeat_n};
use rust_aoc_utils::read_lines_from_file;

fn main() {
    let barcodes = &read_lines_from_file("input.txt");
    println!("Solution for part 1 is {}", part1(barcodes));
}

fn part1(barcodes: &[String]) -> usize {
    barcodes
        .iter()
        .map(|barcode| find_min_instructions(barcode).len())
        .sum()
}

fn get_permutations(set: &HashSet<char>, size: usize) -> Vec<String> {
    repeat_n(set.iter(), size)
        .multi_cartesian_product()
        .map(|chars| chars.into_iter().collect())
        .collect()
}

fn find_min_instructions(barcode: &str) -> String {
    let uniques: HashSet<char> = barcode.chars().filter(|&ch| ch != '?').sorted().collect();

    if uniques.is_empty() {
        return "r".to_string();
    }

    for i in 1..barcode.len() {
        let perms = get_permutations(&uniques, i);
        for perm in perms {
            if is_match(barcode, &perm) {
                return perm;
            }
        }
    }

    barcode.to_string()
}

fn is_match(barcode: &str, instruction: &str) -> bool {
    let mut inst_pos: usize = 0;

    for ch in barcode.chars() {
        if ch != '?' && ch != instruction.chars().nth(inst_pos).unwrap() {
            return false;
        }

        inst_pos += 1;
        if inst_pos == instruction.len() {
            inst_pos = 0;
        }
    }

    true
}

#[cfg(test)]
mod test {
    use rstest::rstest;

    use super::find_min_instructions;

    #[rstest]
    #[case("rgbrgbrgbr", "rgb".to_string())]
    #[case("?rv", "vr".to_string())]
    #[case("o??v???y", "ooyvo".to_string())]
    #[case("??bg?v??", "bvbg".to_string())]
    #[case("??b?????", "b".to_string())]
    #[case("???", "r".to_string())]
    #[case("vro", "vro".to_string())]
    fn test_find_instructions(#[case] input: &str, #[case] expected: String) {
        assert_eq!(find_min_instructions(input), expected);
    }
}
