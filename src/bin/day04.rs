use aoc::{StopWatch, read_file};
use itertools::{Itertools, repeat_n};
use std::{collections::HashSet, error::Error};

type Input = Vec<String>;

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
    raw.lines().map(String::from).collect()
}

fn part1(input: &Input) -> usize {
    let mut result = 0;

    for barcode in input {
        let letters: HashSet<char> = barcode.chars().filter(|&c| c != '?').collect();

        if letters.len() <= 1 {
            result += 1;
            continue;
        }

        // Naive approach
        // Try every permutation with replacements of letters of length n
        'outer: for length in 2..=barcode.len() {
            'inner: for combination in repeat_n(letters.iter(), length).multi_cartesian_product() {
                let code = combination
                    .into_iter()
                    .cycle()
                    .take(barcode.len())
                    .collect::<Vec<_>>();

                for (i, char) in barcode.chars().enumerate() {
                    if char == '?' {
                        continue;
                    }

                    if &char != code[i] {
                        continue 'inner;
                    }
                }

                result += length;
                break 'outer;
            }
        }
    }

    result
}

fn part2(input: &Input) -> usize {
    let barcode = input.join("");

    // Lower bound is at least every color once
    let mut n = barcode.chars().unique().filter(|&c| c != '?').count();

    loop {
        // Check slots of the instructions for the same values
        // e.g. slot, slot+n, slot+2n and so on need to have the same values
        for slot in 0..n {
            if barcode
                .chars()
                .skip(slot)
                .step_by(n)
                .filter(|&c| c != '?')
                .unique()
                .count()
                > 1
            {
                break;
            }

            // All slots have a value, so we're done
            if slot == n - 1 {
                return n;
            }
        }

        n += 1;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLES: [(&str, usize); 6] = [
        ("rgbrgbrgbr", 3),
        ("?rv", 2),
        ("o??v???y", 5),
        ("??bg?v??", 4),
        ("??b?????", 1),
        ("???", 1),
    ];

    const EXAMPLE: &str = "\
rro??
?g
?g???
??r?????
??g?
??
yy?v?o
???v
b?g??
?y??v?or
????r?o
??
?????
?r??v?r
";

    #[test]
    fn part1_example() {
        for (raw, expected) in EXAMPLES {
            assert_eq!(part1(&parse(raw)), expected, "input: {raw}");
        }
    }

    #[test]
    fn part2_example() {
        assert_eq!(part2(&parse(EXAMPLE)), 16);
    }
}
