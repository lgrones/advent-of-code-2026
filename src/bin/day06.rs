use aoc::{StopWatch, read_file};
use std::{
    collections::{HashMap, HashSet, VecDeque},
    error::Error,
};

type Input = HashMap<u32, HashSet<u32>>;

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
    let mut graph: Input = HashMap::new();

    for line in raw.lines() {
        let (source, destinations) = line.split_once('-').unwrap();
        let source = source.parse().unwrap();

        for dest in destinations.split(',').map(|x| x.parse().unwrap()) {
            graph.entry(source).or_default().insert(dest);
            graph.entry(dest).or_default().insert(source);
        }
    }

    graph
}

fn part1(input: &Input) -> u32 {
    input
        .iter()
        // Get the corners
        .filter(|(_, v)| v.len() == 2)
        // Compute distances to all nodes from each corner
        .map(|(k, _)| bfs(input, *k))
        // Find node that has the same distance from each corner
        .reduce(|prev, curr| prev.intersection(&curr).copied().collect())
        // Return the only element left
        .unwrap()
        .into_iter()
        .next()
        .unwrap()
        .node
}

fn part2(_input: &Input) -> u64 {
    todo!()
}

fn bfs(graph: &Input, source: u32) -> HashSet<Distance> {
    let mut distances = HashSet::new();
    let mut visited = HashSet::from([source]);
    let mut queue = VecDeque::from([Distance {
        node: source,
        dist: 0,
    }]);

    while let Some(distance) = queue.pop_front() {
        distances.insert(distance);

        for neighbor in &graph[&distance.node] {
            if visited.insert(*neighbor) {
                queue.push_back(Distance {
                    node: *neighbor,
                    dist: distance.dist + 1,
                });
            }
        }
    }

    distances
}

#[derive(Clone, Copy, PartialEq, Eq, Hash)]
struct Distance {
    node: u32,
    dist: u32,
}

#[cfg(test)]
mod tests {
    use super::*;

    // The backslash skips the first newline, so paste the example on the next line.
    const EXAMPLE: &str = "\
7-8
6-9,8
1-4,6
5-7,6,2
9-2,4
3-1
8-3
";

    #[test]
    fn part1_example() {
        let input = parse(EXAMPLE);

        assert_eq!(part1(&input), 6);
    }

    #[test]
    fn part2_example() {
        let input = parse(EXAMPLE);

        assert_eq!(part2(&input), 0);
    }
}
