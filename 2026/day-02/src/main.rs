use rust_aoc_utils::read_lines_from_file;

static PATTERN: &str = "roygbv";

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
    let mut a = 'r';
    let mut count: usize = 0;

    for ch in program.chars() {
        count += calculate_distance(a, ch);
        a = ch;
    }

    count
}

fn main() {
    let program = &read_lines_from_file("input.txt")[0];
    println!("Solution for part 1 is {}", part1(program));
}

#[cfg(test)]
mod test {
    use super::part1;

    const PROGRAM: &str = "obbvb"; //bbvb";

    #[test]
    fn solve_example_part1() {
        assert_eq!(part1(PROGRAM), 16);
    }
}
