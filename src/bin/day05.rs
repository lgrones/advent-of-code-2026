use Button::*;
use aoc::{StopWatch, read_file};
use itertools::{Itertools, repeat_n};
use std::{collections::HashSet, error::Error};

type Input = Vec<Button>;

fn main() -> Result<(), Box<dyn Error>> {
    let mut stopwatch = StopWatch::new();

    let raw = read_file(|x| x)?;
    let input = parse(&raw);

    stopwatch.start();

    println!("PART 1: {}", part1(&input));

    stopwatch.stop();

    stopwatch.start();

    println!("PART 2: {}", part2(&input));

    stopwatch.stop();

    Ok(())
}

fn parse(raw: &str) -> Input {
    raw.split_ascii_whitespace()
        .map(|x| match x.trim_matches(['[', ']']) {
            "oct" => Octal,
            "bksp" => Delete,
            value if value.starts_with("*") => Multiply(value[1..].parse().unwrap()),
            value if value.starts_with("/") => Divide(value[1..].parse().unwrap()),
            value if value.contains("->") => {
                let (from, to) = value.split_once("->").unwrap();
                Replace {
                    from: from.parse().unwrap(),
                    to: to.parse().unwrap(),
                }
            }
            value => Append(value.parse().unwrap()),
        })
        .collect()
}

fn part1(input: &Input) -> u32 {
    repeat_n(input.iter(), 3)
        .multi_cartesian_product()
        .map(|combination| {
            combination
                .iter()
                .fold(0, |display, button| button.press(display))
        })
        .unique()
        .sum()
}

fn part2(input: &Input) -> u32 {
    fn recurse(value: u32, input: &Input, result: &mut HashSet<u32>) {
        for button in input {
            let next_value = button.press(value);

            if result.insert(next_value) {
                recurse(next_value, input, result);
            }
        }
    }

    let mut result = HashSet::new();
    recurse(0, input, &mut result);

    result.iter().sum()
}

enum Button {
    Append(u32),
    Multiply(u32),
    Divide(u32),
    Replace { from: u32, to: u32 },
    Octal,
    Delete,
}

const MAX_DISPLAY: u32 = 9999;

impl Button {
    fn press(&self, display: u32) -> u32 {
        let result = match self {
            Append(value) => display * 10 + value,
            Multiply(value) => display * value,
            Divide(value) => display / value,
            Replace { from, to } => display
                .to_string()
                .replace(&from.to_string(), &to.to_string())
                .parse()
                .unwrap(),
            Octal => format!("{display:o}").parse().unwrap(),
            Delete => display / 10,
        };

        if result > MAX_DISPLAY {
            return display;
        }

        result
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = "[9] [*9] [/2] [1->9] [oct] [bksp]";

    #[test]
    fn part1_example() {
        let input = parse(EXAMPLE);

        assert_eq!(part1(&input), 4268);
    }

    #[test]
    fn part2_example() {
        let input = parse(EXAMPLE);

        assert_eq!(part2(&input), 35332647);
    }
}
