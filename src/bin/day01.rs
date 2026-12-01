use aoc::{StopWatch, read_file};
use std::{collections::HashMap, error::Error};

type Input = Vec<u32>;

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
    let input = raw
        .split_whitespace()
        .map(str::parse)
        .collect::<Result<_, _>>()?;

    Ok(input)
}

fn part1(input: &Input) -> u32 {
    let result = sort_ids_by_frequency(input);

    result.last_chunk::<3>().unwrap().iter().product()
}

fn part2(input: &Input) -> u32 {
    let result = sort_ids_by_frequency(input);

    result.first_chunk::<3>().unwrap().iter().product()
}

fn sort_ids_by_frequency(ids: &[u32]) -> Vec<u32> {
    let mut occurrences = HashMap::<u32, usize>::new();

    for &id in ids {
        *occurrences.entry(id).or_default() += 1;
    }

    let mut result: Vec<_> = occurrences.into_iter().collect();
    result.sort_unstable_by_key(|&(_, count)| count);

    result.into_iter().map(|(id, _)| id).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = "\
57
57
55
57
76
78
57
45
43
78
43
76
43
78
57
45
57
76
43
43
76
";

    #[test]
    fn part1_example() {
        let input = parse(EXAMPLE).unwrap();

        assert_eq!(part1(&input), 186276);
    }

    #[test]
    fn part2_example() {
        let input = parse(EXAMPLE).unwrap();

        assert_eq!(part2(&input), 193050);
    }
}
