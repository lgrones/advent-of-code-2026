use aoc::{StopWatch, read_file};
use std::{collections::VecDeque, error::Error, fmt, ops::BitOr};

type Input = Vec<Vec<char>>;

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
    raw.lines().map(|line| line.chars().collect()).collect()
}

fn part1(input: &Input) -> u64 {
    let mut board = Board::new(input);
    let mut queue = input
        .iter()
        .enumerate()
        .flat_map(|(y, row)| {
            row.iter()
                .enumerate()
                .filter_map(move |(x, &cell)| (cell == '.').then_some((x, y)))
        })
        .collect::<VecDeque<_>>();

    while let Some((x, y)) = queue.pop_front() {
        queue.extend(board.deduce(x, y));
    }

    board
        .traces
        .iter()
        .enumerate()
        .flat_map(|(y, row)| {
            row.iter()
                .enumerate()
                .map(move |(x, trace)| trace.base_time() * (1 + y + 1000 * x) as u64)
        })
        .sum()
}

fn part2(_input: &Input) -> u64 {
    todo!()
}

struct Board {
    traces: Vec<Vec<Direction>>,
}

impl Board {
    #[must_use]
    fn new(chars: &[Vec<char>]) -> Self {
        Self {
            traces: chars
                .iter()
                .map(|row| row.iter().map(|&c| Direction::from_char(c)).collect())
                .collect(),
        }
    }

    // N, E, S, W
    const NEIGHBORS: [(isize, isize); 4] = [(0, -1), (1, 0), (0, 1), (-1, 0)];
    const DIRECTIONS: [Direction; 4] = [Direction::N, Direction::E, Direction::S, Direction::W];

    fn neighbor_coords(&self, x: usize, y: usize) -> [Option<(usize, usize)>; 4] {
        Self::NEIGHBORS.map(move |(dx, dy)| {
            Some((
                x.checked_add_signed(dx)
                    .filter(|&nx| nx < self.traces[0].len())?,
                y.checked_add_signed(dy)
                    .filter(|&ny| ny < self.traces.len())?,
            ))
        })
    }

    fn neighbors(&self, x: usize, y: usize) -> [Direction; 4] {
        self.neighbor_coords(x, y)
            .map(|c| c.map_or(Direction::BLOCKED, |(nx, ny)| self.traces[ny][nx]))
    }

    fn deduce(&mut self, x: usize, y: usize) -> Vec<(usize, usize)> {
        if self.traces[y][x] != Direction::NONE {
            return vec![];
        }

        let [n, e, s, w] = self.neighbors(x, y);

        let results = [
            n.points_to(Direction::S),
            e.points_to(Direction::W),
            s.points_to(Direction::N),
            w.points_to(Direction::E),
        ];

        let yes = results.iter().filter(|&&x| x == Connected::Yes).count();
        let no = results.iter().filter(|&&x| x == Connected::No).count();

        if yes != 2 && no != 2 {
            return vec![];
        }

        let keep: fn(Connected) -> bool = if yes == 2 {
            |c| c == Connected::Yes
        } else {
            |c| c != Connected::No
        };

        self.traces[y][x] = results
            .into_iter()
            .zip(Self::DIRECTIONS)
            .filter(|&(c, _)| keep(c))
            .map(|(_, d)| d)
            .fold(Direction::NONE, |acc, d| acc | d);

        self.neighbor_coords(x, y).into_iter().flatten().collect()
    }
}

// Handrolling BitFlags here - great idea
#[derive(Clone, Copy, PartialEq, Eq)]
struct Direction(u8);

impl Direction {
    const NONE: Direction = Direction(0);
    const N: Direction = Direction(1);
    const E: Direction = Direction(2);
    const S: Direction = Direction(4);
    const W: Direction = Direction(8);
    const BLOCKED: Direction = Direction(16);
    const VERTICAL: Direction = Direction(Self::N.0 | Self::S.0);
    const HORIZONTAL: Direction = Direction(Self::E.0 | Self::W.0);
    const SE: Direction = Direction(Self::E.0 | Self::S.0);
    const SW: Direction = Direction(Self::W.0 | Self::S.0);
    const NE: Direction = Direction(Self::E.0 | Self::N.0);
    const NW: Direction = Direction(Self::W.0 | Self::N.0);

    fn from_char(c: char) -> Self {
        match c {
            '|' => Self::VERTICAL,
            '-' => Self::HORIZONTAL,
            'F' => Self::SE,
            '7' => Self::SW,
            'L' => Self::NE,
            'J' => Self::NW,
            '#' => Self::BLOCKED,
            _ => Self::NONE,
        }
    }

    fn base_time(self) -> u64 {
        match self {
            Self::VERTICAL => 2,
            Self::HORIZONTAL => 3,
            Self::SE => 5,
            Self::SW => 7,
            Self::NE => 11,
            Self::NW => 13,
            _ => 0,
        }
    }

    fn points_to(self, dir: Self) -> Connected {
        if self == Direction::NONE {
            return Connected::Unknown;
        }

        if self.0 & dir.0 == dir.0 {
            return Connected::Yes;
        }

        Connected::No
    }
}

impl BitOr for Direction {
    type Output = Self;

    fn bitor(self, rhs: Self) -> Self::Output {
        Direction(self.0 | rhs.0)
    }
}

impl fmt::Display for Direction {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match *self {
            Self::VERTICAL => "|",
            Self::HORIZONTAL => "-",
            Self::SE => "F",
            Self::SW => "7",
            Self::NE => "L",
            Self::NW => "J",
            Self::BLOCKED => "#",
            _ => ".",
        })
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum Connected {
    Yes,
    No,
    Unknown,
}

#[cfg(test)]
mod tests {
    use super::*;

    // The backslash skips the first newline, so paste the example on the next line.
    const EXAMPLES: [(&str, u64); 3] = [
        (
            "\
...#..
......
F...F.
L..7..
......
...#..
",
            290521,
        ),
        (
            "\
F-7
|#|
L-J
",
            50104,
        ),
        (
            "\
..........
.|.F..|...
..|....-..
...L.F-..J
L...#...-.
.....-...|
..7#L..|..
|.........
..||..-.-.
..........
",
            1853455,
        ),
    ];

    #[test]
    fn part1_example() {
        for (raw, expected) in EXAMPLES {
            assert_eq!(part1(&parse(raw)), expected, "input: {raw}");
        }
    }

    #[test]
    fn part2_example() {}
}
