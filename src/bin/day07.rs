use Location::*;
use aoc::{StopWatch, read_file};
use std::{collections::HashMap, error::Error};

type Input = HashMap<String, Location>;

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
    raw.lines()
        .map(|line| {
            let (name, rest) = line.split_once(' ').unwrap();
            let name = name.to_string();

            match rest {
                value if let Some(coords) = value.strip_prefix("is at ") => {
                    let (x, y) = coords.split_once(',').unwrap();

                    (
                        name,
                        Position {
                            x: x.parse().unwrap(),
                            y: y.parse().unwrap(),
                        },
                    )
                }
                value if let Some(locations) = value.strip_prefix("is between ") => {
                    let (a, b) = locations.split_once(" and ").unwrap();

                    (
                        name,
                        Between {
                            a: a.to_string(),
                            b: b.to_string(),
                        },
                    )
                }
                value => {
                    let (delta, from) = value
                        .strip_prefix("is ")
                        .unwrap()
                        .split_once(" from ")
                        .unwrap();

                    let (x, y) = delta.split_once(",").unwrap();

                    (
                        name,
                        Delta {
                            from: from.to_string(),
                            x: x.parse().unwrap(),
                            y: y.parse().unwrap(),
                        },
                    )
                }
            }
        })
        .collect()
}

fn part1(input: &Input) -> String {
    let (x, y) = locate(input, &input["SHOVEL"]);
    format!("{x},{y}")
}

fn part2(input: &Input) -> String {
    let (x, y) = locate(input, &input["X"]);
    format!("{x},{y}")
}

fn locate(input: &Input, target: &Location) -> (i32, i32) {
    match target {
        Position { x, y } => (*x, *y),
        Delta { from, x, y } => {
            let (origin_x, origin_y) = locate(input, &input[from]);

            (origin_x + x, origin_y + y)
        }
        Between { a, b } => {
            let (a_x, a_y) = locate(input, &input[a]);
            let (b_x, b_y) = locate(input, &input[b]);

            ((a_x + b_x) / 2, (a_y + b_y) / 2)
        }
    }
}

enum Location {
    Position { x: i32, y: i32 },
    Delta { from: String, x: i32, y: i32 },
    Between { a: String, b: String },
}

#[cfg(test)]
mod tests {
    use super::*;

    // The backslash skips the first newline, so paste the example on the next line.
    const EXAMPLE: &str = "\
A is at 10606,13707
B is +17,-161 from A
C is -91,+60 from D
E is at 10379,13888
G is +0,-0 from H
SHOVEL is between F and C
F is at 9960,13817
D is between E and B
";

    #[test]
    fn part1_example() {
        let input = parse(EXAMPLE);

        assert_eq!(part1(&input), "10185,13797");
    }
}
