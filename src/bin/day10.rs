use aoc::{StopWatch, read_file};
use std::{collections::HashSet, error::Error};

type Input = Vec<Region>;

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
    raw.trim()
        .split("\n\n")
        .map(|sub| Region {
            map: sub.lines().map(|line| line.chars().collect()).collect(),
        })
        .collect()
}

fn part1(input: &Input) -> u64 {
    input
        .iter()
        .map(|region| {
            region
                .robot_positions()
                .map(|(x, y)| dfs(region, &mut HashSet::new(), x, y).unwrap())
                .sum::<u64>()
        })
        .product()
}

fn part2(_input: &Input) -> u64 {
    todo!()
}

fn dfs(region: &Region, visited: &mut HashSet<(usize, usize)>, x: usize, y: usize) -> Option<u64> {
    if !visited.insert((x, y)) {
        return None;
    }

    if region.shelter_reached(x, y) {
        return Some(0);
    }

    for (nx, ny) in region.neighbors(x, y) {
        if let Some(length) = dfs(region, visited, nx, ny) {
            return Some(length + 1);
        }
    }

    None
}

struct Region {
    map: Vec<Vec<char>>,
}

impl Region {
    const DIRECTIONS: [(isize, isize); 4] = [(-1, 0), (0, -1), (1, 0), (0, 1)];

    fn neighbors(&self, x: usize, y: usize) -> impl Iterator<Item = (usize, usize)> {
        Self::DIRECTIONS
            .into_iter()
            .filter_map(move |(x_offset, y_offset)| {
                let nx = x.checked_add_signed(x_offset)?;
                let ny = y.checked_add_signed(y_offset)?;
                Some((nx, ny))
            })
            .filter(|&(x, y)| self.map[y][x] != '#')
    }

    fn robot_positions(&self) -> impl Iterator<Item = (usize, usize)> {
        self.map.iter().enumerate().flat_map(|(row, cells)| {
            cells
                .iter()
                .enumerate()
                .filter(|&(_, cell)| *cell == '@')
                .map(move |(column, _)| (column, row))
        })
    }

    fn shelter_reached(&self, x: usize, y: usize) -> bool {
        self.map[y][x] == 'S'
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // The backslash skips the first newline, so paste the example on the next line.
    const EXAMPLE: &str = "\
###################
#@#...#@....#@....#
#.#.#.#.###.#.#####
#...#.#.#.#.#.#...#
#.#####.#.#.#.#.#.#
#....S#...#S#...#S#
###################

#########################
#@..#.#@....#@..#.#@....#
#.###.#.#####.#.#.#####.#
#.....#.#...#.#.#.#.#...#
#####.#.#.###.###.#.#.###
#....S#....S#....S#....S#
#########################

#########################
#@..#...#@....#.#@......#
#.#.#.#.#.#####.#.#.#####
#.#...#.#.#.....#.#.....#
#.#######.#.###.#.#####.#
#...#...#.#...#.#.#...#.#
#.#.#.###.###.#.#.###.#.#
#.#....S#.....#S#...#..S#
#########################
";

    #[test]
    fn part1_example() {
        let input = parse(EXAMPLE);

        assert_eq!(part1(&input), 48384);
    }

    #[test]
    fn part2_example() {
        let input = parse(EXAMPLE);

        assert_eq!(part2(&input), 0);
    }
}
