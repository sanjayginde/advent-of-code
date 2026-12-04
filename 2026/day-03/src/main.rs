use rust_aoc_utils::{
    Coordinate,
    grid::{parse_to_chars, safe_coordinates},
    read_lines_from_file,
};

type Square = [Coordinate; 4];

fn build_square(top_left: Coordinate, shift: usize) -> Square {
    let top_right = Coordinate::new(top_left.row, top_left.col + shift);
    let bottom_left = Coordinate::new(top_left.row + shift, top_left.col);
    let bottom_right = Coordinate::new(top_left.row + shift, top_left.col + shift);

    [top_left, top_right, bottom_left, bottom_right]
}

fn build_rotated_square(top_left: Coordinate, top_right: Coordinate) -> Option<Square> {
    let mut coordinates = vec![top_left];
    coordinates.push(top_right);

    let row_offset = top_right.row - top_left.row;
    let col_offset = top_right.col - top_left.col;

    if top_left.col as isize - row_offset as isize >= 0 {
        coordinates.push(Coordinate::new(
            top_left.row + col_offset,
            top_left.col - row_offset,
        ));
    }

    if top_right.col as isize - row_offset as isize >= 0 {
        coordinates.push(Coordinate::new(
            top_right.row + col_offset,
            top_right.col - row_offset,
        ));
    }

    if coordinates.len() == 4 {
        return Some([
            coordinates[0],
            coordinates[1],
            coordinates[2],
            coordinates[3],
        ]);
    }

    None
}

fn check_square(square: Square, grid: &[Vec<char>]) -> bool {
    let size = grid.len(); // Assume grid is square

    let safe_square = safe_coordinates(&square, size, size);
    safe_square.len() == 4 && safe_square.into_iter().all(|c| grid[c.row][c.col] == '#')
}

fn count_squares(grid: &[Vec<char>]) -> usize {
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
                        if check_square(square, grid) {
                            count += 1;
                        }
                    }
                }
            }
        }
    }

    count
}

fn count_with_rotated_squares(grid: &[Vec<char>]) -> usize {
    let mut count = 0;
    let size = grid.len(); // Assuming input is a square

    for (row_num, row) in grid.iter().enumerate() {
        for (col_num, ch) in row.iter().enumerate() {
            if ch == &'#' {
                let top_left = Coordinate::new(row_num, col_num);
                let mut r = row_num;

                while r < size {
                    let mut c = col_num + 1;
                    while c < size {
                        if grid[r][c] == '#'
                            && build_rotated_square(top_left, Coordinate::new(r, c))
                                .is_some_and(|square| check_square(square, grid))
                        {
                            count += 1;
                        }

                        c += 1;
                    }
                    r += 1;
                }
            }
        }
    }

    count
}
fn part1(grid: &[Vec<char>]) -> usize {
    count_squares(grid)
}

fn part2(grid: Vec<Vec<char>>) -> usize {
    count_with_rotated_squares(&grid)
}

fn main() {
    let grid = parse_to_chars(&read_lines_from_file("input.txt"));

    println!("Solution for part 1 is {}", part1(&grid));
    println!("Solution for part 2 is {}", part2(grid));
}

#[cfg(test)]
mod test {
    use rust_aoc_utils::grid::parse_to_chars;

    use super::{part1, part2};

    const EXAMPLE_1: [&str; 5] = ["#...#", ".....", ".....", ".....", "#...#"];
    const EXAMPLE_2: [&str; 5] = [".#..#", ".....", ".....", ".#..#", "....."];
    const EXAMPLE_3: [&str; 5] = [".....", ".....", ".##..", ".##..", "....."];
    const EXAMPLE_4: [&str; 5] = ["#.###", ".##.#", "##.##", ".#.#.", ".##.#"];

    const EXAMPLE_9: [&str; 5] = ["#.#.#", ".....", "#.#.#", ".....", "#.#.#"];

    #[test]
    fn solve_example_part1() {
        assert_eq!(part1(&parse_to_chars(&EXAMPLE_1.map(String::from))), 1);
        assert_eq!(part1(&parse_to_chars(&EXAMPLE_2.map(String::from))), 1);
        assert_eq!(part1(&parse_to_chars(&EXAMPLE_3.map(String::from))), 1);
        assert_eq!(part1(&parse_to_chars(&EXAMPLE_4.map(String::from))), 1);
        assert_eq!(part1(&parse_to_chars(&EXAMPLE_9.map(String::from))), 5);
    }

    const EXAMPLE_PART2_1: [&str; 5] = [".#...", "....#", ".....", "#....", "...#."];
    const EXAMPLE_PART2_2: [&str; 5] = ["..#..", ".....", "#...#", ".....", "..#.."];

    #[test]
    fn solve_example_part2() {
        assert_eq!(part2(parse_to_chars(&EXAMPLE_1.map(String::from))), 1);
        assert_eq!(part2(parse_to_chars(&EXAMPLE_PART2_1.map(String::from))), 1);
        assert_eq!(part2(parse_to_chars(&EXAMPLE_PART2_2.map(String::from))), 1);
    }
}
