#![allow(unused)]

use regex::Regex;
use rust_aoc_utils::read_lines_from_file;

#[derive(Debug, Default)]
pub struct Screen {
    display: usize,
}

impl Screen {
    pub fn display(&self) -> usize {
        self.display
    }

    pub fn press_all(&mut self, buttons: &[Button]) {
        for button in buttons {
            self.press(button);
        }
    }

    pub fn press(&mut self, button: &Button) {
        match button {
            Button::Number(n) => self.display = self.display * 10 + n,
            Button::Multiply(n) => self.display *= n,
            Button::Divide(n) => self.display /= n, // Rust will truncate, effectively rounding down
            Button::Replace { number, with } => {
                self.display = self
                    .display
                    .to_string()
                    .replace(&number.to_string(), &with.to_string())
                    .parse()
                    .expect("Failed replace {number} with {with} for {self.display}")
            }
            Button::Octal => {
                self.display = format!("{:o}", self.display)
                    .parse()
                    .expect("Error converting {self.display} to octal")
            }
            Button::Backspace => self.display /= 10,
        }
    }
}

#[derive(Debug, Clone)]
pub enum Button {
    Number(usize),
    Multiply(usize),
    Divide(usize),
    Replace { number: usize, with: usize },
    Octal,
    Backspace,
}

impl From<&str> for Button {
    fn from(value: &str) -> Self {
        let replace_regex = Regex::new(r"(\d+)->(\d+)").unwrap();

        let first_ch = value.chars().nth(0);
        match first_ch {
            Some('*') => {
                Button::Multiply(value.strip_prefix("*").unwrap().parse().expect("number"))
            }
            Some('/') => Button::Divide(value.strip_prefix("/").unwrap().parse().expect("number")),
            Some('o') => Button::Octal,
            Some('b') => Button::Backspace,
            Some('0'..='9') => match replace_regex.captures(value) {
                None => Button::Number(value.parse().unwrap()),
                Some(capture) => Button::Replace {
                    number: capture[1].parse::<usize>().expect("number to replace"),
                    with: capture[2].parse::<usize>().expect("number to replace with"),
                },
            },
            Some(_) => panic!("Can't parse Button from {value}"),
            None => panic!("Can't parse empty input into button"),
        }
    }
}

pub fn part1(input: &str) -> usize {
    let mut count = 0;
    let buttons: Vec<Button> = parse(input);

    let numbers: Vec<&Button> = buttons
        .iter()
        .filter(|&button| matches!(button, Button::Number(_)))
        .collect();

    println!("buttons: {:?}", buttons);
    println!("numbers: {:?}", numbers);

    count
}

fn main() {
    let input = read_lines_from_file("input.txt")
        .first()
        .expect("No line in input")
        .clone();

    println!("Solution for part 1 is {}", part1(&input));
}

pub fn parse(input: &str) -> Vec<Button> {
    let mut buttons = vec![];
    let regex = Regex::new(r"\[([^\]]+)\]").unwrap();

    for capture in regex.captures_iter(input) {
        buttons.push(Button::from(&capture[1]));
    }

    buttons
}

#[cfg(test)]
mod test {
    use crate::parse;

    use super::part1;
    use rstest::rstest;

    const INPUT: &str = "[9] [*9] [/2] [1->9] [oct] [bksp]";

    // #[test]
    // fn solve_example_part1() {
    //     assert_eq!(part1(INPUT), 4268);
    // }

    #[rstest]
    #[case("0", 0)]
    #[case("[9][oct][bksp]", 1)]
    #[case("[9][/2][/2]", 2)]
    #[case("[9][/2]", 4)]
    #[case("[9][oct][/2]", 5)]
    #[case("[9][*9][bksp]", 8)]
    #[case("[9]", 9)]
    #[case("[9][oct]", 11)]
    #[case("[9][oct][oct]", 13)]
    #[case("[9][/2][*9]", 36)]
    #[case("[9][*9][/2]", 40)]
    #[case("[9][9][/2]", 49)]
    #[case("[9][*9]", 81)]
    #[case("[9][*9][1->9]", 89)]
    #[case("[9][9]", 99)]
    #[case("[9][oct][9]", 119)]
    #[case("[9][*9][oct]", 121)]
    #[case("[9][9][oct]", 143)]
    #[case("[9][*9][*9]", 729)]
    #[case("[9][*9][9]", 819)]
    #[case("[9][9][*9]", 891)]
    #[case("[9][9][9]", 999)]
    fn test_press_all(#[case] input: &str, #[case] expected: usize) {
        use crate::Screen;

        let mut screen = Screen::default();
        let buttons = parse(input);
        screen.press_all(&buttons);
        assert_eq!(screen.display(), expected);
    }
}
