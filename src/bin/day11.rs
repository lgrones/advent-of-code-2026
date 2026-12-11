use Condition::*;
use Operation::*;
use aoc::{StopWatch, read_file};
use std::error::Error;

type Input = Vec<Instruction>;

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
            let (op, cond) = match line.split_once(" if ") {
                Some((op, cond)) => (op, Some(cond)),
                None => (line, None),
            };

            let condition = cond.and_then(|c| match c {
                c if let Some(value) = c.strip_prefix("acc > ") => Some(Gt(value.parse().unwrap())),
                c if let Some(value) = c.strip_prefix("acc < ") => Some(Lt(value.parse().unwrap())),
                _ => None,
            });

            let operation = match op.strip_prefix("acc = ").unwrap() {
                s if let Some(value) = s.strip_prefix("acc + ") => Add(value.parse().unwrap()),
                s => Subtract(s.strip_suffix(" - acc").unwrap().parse().unwrap()),
            };

            Instruction {
                condition,
                operation,
            }
        })
        .collect()
}

fn part1(input: &Input) -> i64 {
    let mut acc = 2026;

    for Instruction {
        condition,
        operation,
    } in input
    {
        if let Some(condition) = condition
            && !condition.evaluate(acc)
        {
            continue;
        }

        acc = operation.execute(acc);
    }

    acc
}

fn part2(_input: &Input) -> u64 {
    todo!()
}

struct Instruction {
    condition: Option<Condition>,
    operation: Operation,
}

enum Operation {
    Add(i64),
    Subtract(i64),
}

impl Operation {
    fn execute(&self, acc: i64) -> i64 {
        match self {
            Add(value) => acc + value,
            Subtract(value) => value - acc,
        }
    }
}

enum Condition {
    Gt(i64),
    Lt(i64),
}

impl Condition {
    fn evaluate(&self, acc: i64) -> bool {
        match self {
            Gt(value) => acc > *value,
            Lt(value) => acc < *value,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // The backslash skips the first newline, so paste the example on the next line.
    const EXAMPLE: &str = "\
acc = acc + 48 if acc < 460
acc = 1538 - acc
acc = 2109 - acc if acc > 1055
acc = acc + 513
acc = acc + -8 if acc > 1554
acc = 3937 - acc
acc = 4773 - acc if acc > 2385
acc = acc + 1 if acc > 2380
acc = 4765 - acc if acc < 2382
acc = acc + -1 if acc < 2384
acc = 4769 - acc if acc < 2385
acc = acc + -359
";

    #[test]
    fn part1_example() {
        let input = parse(EXAMPLE);

        assert_eq!(part1(&input), 3545);
    }

    #[test]
    fn part2_example() {
        let input = parse(EXAMPLE);

        assert_eq!(part2(&input), 0);
    }
}
