use rust_aoc_utils::{
    Coordinate,
    grid::{parse_to_chars, safe_coordinates},
    read_lines_from_file,
};

fn build_square(top_left: Coordinate, shift: usize) -> Vec<Coordinate> {
    let top_right = Coordinate::new(top_left.row, top_left.col + shift);
    let bottom_left = Coordinate::new(top_left.row + shift, top_left.col);
    let bottom_right = Coordinate::new(top_left.row + shift, top_left.col + shift);

    vec![top_left, top_right, bottom_left, bottom_right]
}

fn part1(grid: Vec<Vec<char>>) -> usize {
    let mut count = 0;
    for (row_num, row) in grid.iter().enumerate() {
        for (col_num, ch) in row.iter().enumerate() {
            if ch == &'#' {
                let top_left = Coordinate::new(row_num, col_num);
                let slice = &row[col_num + 1..];
                for (i, check) in slice.iter().enumerate() {
                    if check == &'#' {
                        let shift = i + 1;
                        let square = build_square(top_left, shift);
                        let safe_square = safe_coordinates(&square, grid.len(), row.len());
                        if safe_square.len() == 4
                            && safe_square.into_iter().all(|c| grid[c.row][c.col] == '#')
                        {
                            count += 1;
                        }
                    }
                }
            }
        }
    }

    count
}

fn main() {
    let grid = parse_to_chars(&read_lines_from_file("input.txt"));
    println!("Solution for part 1 is {}", part1(grid));
}

#[cfg(test)]
mod test {
    use rust_aoc_utils::grid::parse_to_chars;

    use super::part1;

    const EXAMPLE_1: [&str; 5] = ["#...#", ".....", ".....", ".....", "#...#"];
    const EXAMPLE_2: [&str; 5] = [".#..#", ".....", ".....", ".#..#", "....."];
    const EXAMPLE_3: [&str; 5] = [".....", ".....", ".##..", ".##..", "....."];
    const EXAMPLE_4: [&str; 5] = ["#.###", ".##.#", "##.##", ".#.#.", ".##.#"];

    const EXAMPLE_9: [&str; 5] = ["#.#.#", ".....", "#.#.#", ".....", "#.#.#"];

    #[test]
    fn solve_example_part1() {
        assert_eq!(part1(parse_to_chars(&EXAMPLE_1.map(String::from))), 1);
        assert_eq!(part1(parse_to_chars(&EXAMPLE_2.map(String::from))), 1);
        assert_eq!(part1(parse_to_chars(&EXAMPLE_3.map(String::from))), 1);
        assert_eq!(part1(parse_to_chars(&EXAMPLE_4.map(String::from))), 1);
        assert_eq!(part1(parse_to_chars(&EXAMPLE_9.map(String::from))), 5);
    }
}
