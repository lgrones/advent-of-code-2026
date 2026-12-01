use aoc::{StopWatch, read_file};
use std::error::Error;

type Input = Vec<String>;

fn main() -> Result<(), Box<dyn Error>> {
    let mut stopwatch = StopWatch::new();

    let raw = read_file(|x| x)?;
    let input = parse(&raw)?;

    stopwatch.start();

    println!("PART 1: {}", part1(&input));

    stopwatch.stop();

    stopwatch.start();

    println!("PART 2: {}", part2(&input));

    stopwatch.stop();

    Ok(())
}

fn parse(raw: &str) -> Result<Input, Box<dyn Error>> {
    let input = raw.lines().map(String::from).collect();

    Ok(input)
}

fn part1(_input: &Input) -> u64 {
    todo!()
}

fn part2(_input: &Input) -> u64 {
    todo!()
}

#[cfg(test)]
mod tests {
    use super::*;

    // The backslash skips the first newline, so paste the example on the next line.
    const EXAMPLE: &str = "\
";

    #[test]
    fn part1_example() {
        let input = parse(EXAMPLE).unwrap();

        assert_eq!(part1(&input), 0);
    }

    #[test]
    fn part2_example() {
        let input = parse(EXAMPLE).unwrap();

        assert_eq!(part2(&input), 0);
    }
}
