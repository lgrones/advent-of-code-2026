use aoc::{StopWatch, read_file};
use std::{collections::HashSet, error::Error};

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
            if !input.is_marked(row, col) {
                continue;
            }

            result += input.cells[row]
                .iter()
                .enumerate()
                .skip(col + 1)
                // Find all corners to the right
                .filter(|&(_, &cell)| cell)
                // Get distances to those corners
                .map(|(other_col, _)| other_col - col)
                // Check for matching corners downwards
                .filter(|distance| input.is_marked(row + distance, col))
                // Check for matching corners diagonally
                .filter(|distance| input.is_marked(row + distance, col + distance))
                .count();
        }
    }

    result
}

fn part2(input: &Input) -> usize {
    let mut result = HashSet::new();

    for &(origin_row, origin_col) in &input.marked_cells {
        for &(row, col) in &input.marked_cells {
            if origin_row == row && origin_col == col {
                continue;
            }

            let (a, b) = (row - origin_row, col - origin_col);

            // Rotate vector clockwise
            if input.is_marked(origin_row + b, origin_col - a) && input.is_marked(row + b, col - a)
            {
                let mut corners = vec![
                    (origin_row, origin_col),
                    (row, col),
                    (origin_row + b, origin_col - a),
                    (row + b, col - a),
                ];

                corners.sort();

                result.insert(corners);
            }
        }
    }

    result.len()
}

struct Map {
    cells: Vec<Vec<bool>>,
    marked_cells: HashSet<(isize, isize)>,
}

impl Map {
    fn new(cells: Vec<Vec<bool>>) -> Self {
        let marked_cells = cells
            .iter()
            .enumerate()
            .flat_map(|(row, values)| {
                values
                    .iter()
                    .enumerate()
                    .filter(|&(_, &marked)| marked)
                    .map(move |(col, _)| (row as isize, col as isize))
            })
            .collect();

        Self {
            cells,
            marked_cells,
        }
    }

    fn is_marked<T: TryInto<usize>>(&self, row: T, col: T) -> bool {
        let (Ok(row), Ok(col)) = (row.try_into(), col.try_into()) else {
            return false;
        };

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

    const EXAMPLE6: &str = "\
.#...
....#
.....
#....
...#.
";

    const EXAMPLE7: &str = "\
..#....
....#..
.#....#
...#...
#....#.
..#....
....#..
";

    const EXAMPLE8: &str = "\
#.###
.##.#
##.##
.#.#.
.##.#
";

    const EXAMPLE9: &str = "\
#######
#######
#######
#######
#######
#######
#######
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
        let cases = [(EXAMPLE6, 1), (EXAMPLE7, 6), (EXAMPLE8, 5), (EXAMPLE9, 196)];

        for (raw, expected) in cases {
            assert_eq!(part2(&parse(raw)), expected, "input: {raw}");
        }
    }
}
