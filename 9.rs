use commons::grid::Orientation::{Down, Left, Right, Up};
use commons::grid::{Orientation, Point};
use std::collections::HashSet;
use std::fmt;

fn main() {
    let input = include_str!("input/9.txt");

    println!("a: {}", a(input));
    println!("b: {}", b(input));
}

fn a(input: &str) -> impl fmt::Display {
    let mut mainboard = Mainboard::parse(input);
    while mainboard.deduce() {}

    mainboard.print_time()
}

fn b(input: &str) -> impl fmt::Display {
    let mainboard = Mainboard::parse(input).repair().unwrap();

    mainboard.print_time()
}

fn traces(tile: u8) -> &'static [Orientation] {
    match tile {
        b'|' => &[Up, Down],
        b'-' => &[Left, Right],
        b'F' => &[Down, Right],
        b'7' => &[Down, Left],
        b'L' => &[Up, Right],
        b'J' => &[Up, Left],
        _ => &[],
    }
}

fn base_print_time(tile: u8) -> usize {
    match tile {
        b'|' => 2,
        b'-' => 3,
        b'F' => 5,
        b'7' => 7,
        b'L' => 11,
        b'J' => 13,
        _ => 0,
    }
}

#[derive(Clone)]
struct Mainboard {
    tiles: Vec<Vec<u8>>,
    shapes: &'static [u8],
}

impl Mainboard {
    fn parse(input: &str) -> Mainboard {
        Mainboard {
            tiles: input
                .lines()
                .map(|line| line.trim().bytes().collect())
                .collect(),
            shapes: b"|-F7LJ",
        }
    }

    fn tile(&self, Point { x, y }: Point) -> u8 {
        let (Ok(x), Ok(y)) = (usize::try_from(x), usize::try_from(y)) else {
            return b'#';
        };

        self.tiles
            .get(y)
            .and_then(|row| row.get(x))
            .copied()
            .unwrap_or(b'#')
    }

    fn positions(&self) -> impl Iterator<Item = Point> {
        self.tiles.iter().enumerate().flat_map(|(y, row)| {
            (0..row.len()).map(move |x| Point {
                x: x as isize,
                y: y as isize,
            })
        })
    }

    fn deduce(&mut self) -> bool {
        let mut deduced = false;

        for position in self.positions().collect::<Vec<_>>() {
            if self.tile(position) != b'.' {
                continue;
            }

            if let [shape] = self.shape(position)[..] {
                self.tiles[position.y as usize][position.x as usize] = shape;
                deduced = true;
            }
        }

        deduced
    }

    fn shape(&self, position: Point) -> Vec<u8> {
        self.shapes
            .iter()
            .copied()
            .filter(|&shape| {
                [Up, Down, Left, Right].into_iter().all(|direction| {
                    let neighbour = self.tile(position + direction);
                    neighbour == b'.'
                        || traces(shape).contains(&direction)
                            == traces(neighbour).contains(&-direction)
                })
            })
            .collect()
    }

    fn repair(mut self) -> Option<Mainboard> {
        while self.deduce() {}

        if self.has_short_loop() {
            return None;
        }

        let Some(position) = self
            .positions()
            .filter(|&position| self.tile(position) == b'.')
            .min_by_key(|&position| self.shape(position).len())
        else {
            return Some(self);
        };

        self.shape(position).into_iter().find_map(|shape| {
            let mut mainboard = self.clone();
            mainboard.tiles[position.y as usize][position.x as usize] = shape;
            mainboard.repair()
        })
    }

    fn has_short_loop(&self) -> bool {
        let tiles = self
            .positions()
            .filter(|&position| self.tile(position) != b'#')
            .count();
        let mut visited = HashSet::new();

        self.positions().any(|start| {
            if traces(self.tile(start)).is_empty() || !visited.insert(start) {
                return false;
            }

            let (mut position, mut direction) = (start, traces(self.tile(start))[0]);
            let mut length = 1;
            loop {
                position = position + direction;
                if position == start {
                    return length < tiles;
                }
                if self.tile(position) == b'.' || !visited.insert(position) {
                    return false;
                }

                direction = *traces(self.tile(position))
                    .iter()
                    .find(|&&turn| turn != -direction)
                    .unwrap();
                length += 1;
            }
        })
    }

    fn print_time(&self) -> usize {
        self.positions()
            .map(|position| {
                let factor = 1 + position.y as usize + 1000 * position.x as usize;
                base_print_time(self.tile(position)) * factor
            })
            .sum()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use yare::parameterized;

    const EXAMPLE: &str = r#"...#..
......
F...F.
L..7..
......
...#..
"#;

    const MINI: &str = r#"F-7
|#|
L-J
"#;

    const LARGER: &str = r#"..........
.|.F..|...
..|....-..
...L.F-..J
L...#...-.
.....-...|
..7#L..|..
|.........
..||..-.-.
..........
"#;

    #[parameterized(
        example = { EXAMPLE, "290521" },
        tiny = { MINI, "50104" },
    )]
    fn a_example(input: &str, expected: &str) {
        assert_eq!(&a(input).to_string(), expected);
    }

    #[parameterized(
        example = { EXAMPLE, "662985" },
        larger = { LARGER, "2663193" },
    )]
    fn b_example(input: &str, expected: &str) {
        assert_eq!(&b(input).to_string(), expected);
    }
}
