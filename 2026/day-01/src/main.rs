use std::{collections::HashMap, fs::read_to_string};

fn part1(numbers: Vec<usize>) -> usize {
    let mut counts: HashMap<usize, usize> = HashMap::new();

    for number in numbers {
        *counts.entry(number).or_insert(0) += 1;
    }

    let mut entries: Vec<_> = counts.into_iter().collect();
    entries.sort_by_key(|entry| std::cmp::Reverse(entry.1));

    let top_3 = &entries[0..3];
    top_3[0].0 * top_3[1].0 * top_3[2].0
}

fn part2(numbers: Vec<usize>) -> usize {
    let mut counts: HashMap<usize, usize> = HashMap::new();

    for number in numbers {
        *counts.entry(number).or_insert(0) += 1;
    }

    let mut entries: Vec<_> = counts.into_iter().collect();
    entries.sort_by_key(|entry| entry.1);

    let bottom_3 = &entries[0..3];
    bottom_3[0].0 * bottom_3[1].0 * bottom_3[2].0
}

fn main() {
    println!("Solution for part 1 is {}", part1(read_lines("input.txt")));
    println!("Solution for part 2 is {}", part2(read_lines("input.txt")));
}

// Utilities

fn read_lines(filename: &str) -> Vec<usize> {
    let numbers: Result<Vec<usize>, _> = read_to_string(filename)
        .unwrap()
        .lines()
        // .map(String::from)
        .map(|s| s.parse::<usize>())
        .collect();

    match numbers {
        Ok(nums) => nums,
        Err(e) => panic!("Failed to parse: {}", e),
    }
}

#[cfg(test)]
mod test {
    use super::{part1, part2};

    const EXAMPLE: [usize; 21] = [
        57, 57, 55, 57, 76, 78, 57, 45, 43, 78, 43, 76, 43, 78, 57, 45, 57, 76, 43, 43, 76,
    ];

    #[test]
    fn solve_example_part1() {
        assert_eq!(part1(EXAMPLE.to_vec()), 186276);
    }

    #[test]
    fn solve_example_part2() {
        assert_eq!(part2(EXAMPLE.to_vec()), 193050);
    }
}
