use aoc::{StopWatch, read_file};
use std::{
    collections::{HashMap, hash_map::Entry},
    error::Error,
};

type Input = Vec<char>;

const WAYPOINTS: &str = "roygbv";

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
    raw.chars().collect()
}

fn part1(input: &Input) -> usize {
    let mut distance = 0;
    let mut path = WAYPOINTS.chars().cycle().skip(1);

    for &waypoint in input {
        loop {
            distance += 1;

            if waypoint == path.next().unwrap() {
                break;
            }
        }
    }

    distance
}

fn part2(input: &Input) -> usize {
    let mut distances = HashMap::new();
    let mut remaining: HashMap<char, usize> = HashMap::new();

    let points: Vec<_> = WAYPOINTS.chars().collect();

    for (i, a) in points.iter().enumerate() {
        for (j, b) in points[i..].iter().enumerate() {
            distances.insert((*a, *b), if a == b { WAYPOINTS.len() } else { j });
            distances.insert(
                (*b, *a),
                if a == b {
                    WAYPOINTS.len()
                } else {
                    WAYPOINTS.len() - j
                },
            );
        }
    }

    for point in input {
        *remaining.entry(*point).or_default() += 1;
    }

    let mut current_pos = 'r';
    let mut distance = 0;

    while !remaining.is_empty() {
        let mut best_so_far = (' ', usize::MIN);

        for &candidate in remaining.keys() {
            let entry = distances.get(&(current_pos, candidate)).unwrap();

            if entry > &best_so_far.1 {
                best_so_far = (candidate, *entry);
            }
        }

        let (pos, dist) = best_so_far;

        if let Entry::Occupied(mut e) = remaining.entry(pos) {
            *e.get_mut() -= 1;

            if *e.get() == 0 {
                e.remove();
            }
        }

        current_pos = pos;
        distance += dist;
    }

    distance
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = "obbvb";
    const EXAMPLE2: &str = "roygbv";
    const EXAMPLE3: &str = "vbgyor";
    const EXAMPLE4: &str = "vvvvvv";
    const EXAMPLE5: &str = "rybryb";
    const EXAMPLE6: &str = "vrvbvg";
    const EXAMPLE7: &str = "groovyyoyo";
    const EXAMPLE8: &str = "roygbvroygbvroygbv";

    #[test]
    fn part1_example() {
        let cases = [
            (EXAMPLE, 16),
            (EXAMPLE2, 11),
            (EXAMPLE3, 30),
            (EXAMPLE4, 35),
        ];

        for (raw, expected) in cases {
            assert_eq!(part1(&parse(raw)), expected, "input: {raw}");
        }
    }

    #[test]
    fn part2_example() {
        let cases = [
            (EXAMPLE5, 32),
            (EXAMPLE6, 33),
            (EXAMPLE7, 55),
            (EXAMPLE8, 103),
        ];

        for (raw, expected) in cases {
            assert_eq!(part2(&parse(raw)), expected, "input: {raw}");
        }
    }
}
