use aoc::{StopWatch, read_file};
use std::error::Error;

type Input = Parameters;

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
    let mut values = raw.lines().map(|x| x.split_once(": ").unwrap().1);

    Parameters {
        seed: values.next().unwrap().to_string(),
        start: values.next().unwrap().parse().unwrap(),
        length: values.next().unwrap().parse().unwrap(),
    }
}

fn part1(input: &Input) -> String {
    let start = input.start - 1;
    let end = start + input.length;
    let mut string = input.seed.clone();
    let mut step = 0;

    while string.len() < end {
        string += &string[step..2 * step + 1].chars().rev().collect::<String>();

        step += 1;
    }

    string[start..end].to_string()
}

fn part2(_input: &Input) -> String {
    todo!()
    // The solution is probably:
    // The letter at start + 100000000000000 comes from some position before it,
    // so we need to find that position with *math* and find the previous position of that new position
    // Do that until the position falls into the seed
    // Then just expand the stengt to length from there and done
    // The steps increment lineraly and the expansion is seed_length + Sum(step - 1)
    // So finding the step that produces the target position is easy enough
    // Absolutely no idea how to trace back from there though
}

struct Parameters {
    seed: String,
    start: usize,
    length: usize,
}

#[cfg(test)]
mod tests {
    use super::*;

    // The backslash skips the first newline, so paste the example on the next line.
    const EXAMPLE: &str = "\
Seed: abcde
Password start: 60
Password length: 8
";

    #[test]
    fn part1_example() {
        let input = parse(EXAMPLE);

        assert_eq!(part1(&input), "dceacbed");
    }

    #[test]
    fn part2_example() {
        let input = parse(EXAMPLE);

        assert_eq!(part2(&input), "edebcaac");
    }
}
