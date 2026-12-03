use aoc::{StopWatch, read_file};
use std::error::Error;

type Input = Map;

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
    Map::new(
        raw.lines()
            .map(|line| line.chars().map(|x| x == '#').collect())
            .collect(),
    )
}

fn part1(input: &Input) -> usize {
    let mut result = 0;

    for row in 0..input.cells.len() {
        for col in 0..input.cells[row].len() {
            result += input.check_for_squares(row, col);
        }
    }

    result
}

fn part2(_input: &Input) -> u64 {
    todo!()
}

struct Map {
    cells: Vec<Vec<bool>>,
}

impl Map {
    fn new(cells: Vec<Vec<bool>>) -> Self {
        Self { cells }
    }

    fn check_for_squares(&self, row: usize, col: usize) -> usize {
        if !self.is_marked(row, col) {
            return 0;
        }

        self.cells[row]
            .iter()
            .enumerate()
            .skip(col + 1)
            // Find all corners to the right
            .filter(|&(_, &cell)| cell)
            // Get distances to those corners
            .map(|(other_col, _)| other_col - col)
            // Check a for matching corner downwards
            .filter(|distance| self.is_marked(row + distance, col))
            // Check a for matching corner diagonally
            .filter(|distance| self.is_marked(row + distance, col + distance))
            .count()
    }

    fn is_marked(&self, row: usize, col: usize) -> bool {
        self.cells
            .get(row)
            .and_then(|r| r.get(col))
            .copied()
            .unwrap_or(false)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // The backslash skips the first newline, so paste the example on the next line.
    const EXAMPLE: &str = "\
#...#
.....
.....
.....
#...#
";

    const EXAMPLE2: &str = "\
#.###
.##.#
##.##
.#.#.
.##.#
";

    const EXAMPLE3: &str = "\
#...#..
.......
..#...#
.......
#...#..
.......
..#...#
";
    const EXAMPLE4: &str = "\
#.#.#
.....
#.#.#
.....
#.#.#
";
    const EXAMPLE5: &str = "\
#####
#####
#####
#####
#####
";

    #[test]
    fn part1_example() {
        let cases = [
            (EXAMPLE, 1),
            (EXAMPLE2, 1),
            (EXAMPLE3, 2),
            (EXAMPLE4, 5),
            (EXAMPLE5, 30),
        ];

        for (raw, expected) in cases {
            assert_eq!(part1(&parse(raw)), expected, "input: {raw}");
        }
    }

    #[test]
    fn part2_example() {
        let input = parse(EXAMPLE);

        assert_eq!(part2(&input), 0);
    }
}
