use commons::graph::{Graph, Search};
use commons::grid::Orientation::{Down, Left, Right, Up};
use commons::grid::{Grid, Point};
use std::collections::HashMap;
use std::fmt;

fn main() {
    let input = include_str!("input/10.txt");

    println!("a: {}", a(input));
    println!("b: {}", b(input));
}

fn a(input: &str) -> impl fmt::Display {
    input
        .split("\n\n")
        .map(|region| Region::parse(region).fewest_instructions().unwrap())
        .product::<u128>()
}

fn b(input: &str) -> impl fmt::Display {
    input
        .split("\n\n")
        .map(|region| Region::parse(region).minimum_broadcasts().unwrap())
        .product::<u128>()
}

struct Region {
    paths: Graph<Point>,
    robots: Vec<Point>,
    shelters: Vec<Point>,
}

impl Region {
    fn parse(input: &str) -> Region {
        fn find(tiles: &Grid<u8>, kind: u8) -> Vec<Point> {
            tiles
                .iter()
                .filter(|&(_, &tile)| tile == kind)
                .map(|(point, _)| point)
                .collect()
        }

        let tiles = input
            .lines()
            .map(|line| line.trim().bytes().collect())
            .collect::<Grid<u8>>();

        Region {
            paths: tiles.connect(|&tile| tile != b'#'),
            robots: find(&tiles, b'@'),
            shelters: find(&tiles, b'S'),
        }
    }

    fn fewest_instructions(&self) -> Option<u128> {
        let none_taken = HashMap::from([(vec![false; self.shelters.len()], 0)]);

        self.robots
            .iter()
            .map(|&robot| self.instructions(robot))
            .fold(none_taken, |fewest, instructions| {
                self.place(&fewest, &instructions)
            })
            .into_values()
            .min()
            .map(|instructions| instructions as u128)
    }

    fn minimum_broadcasts(&self) -> Option<u128> {
        let shelters = self
            .robots
            .iter()
            .map(|&robot| self.find_shelter(robot))
            .collect::<Option<Vec<_>>>()?;
        let distances = shelters
            .iter()
            .map(|&shelter| self.paths.measure_distances(shelter))
            .collect::<Vec<_>>();

        self.a_star(self.robots.clone(), shelters, |robots| {
            robots
                .iter()
                .zip(&distances)
                .map(|(robot, distances)| distances[robot])
                .max()
                .unwrap_or(0)
        })
        .map(|path| (path.len() - 1) as u128)
    }

    fn find_shelter(&self, robot: Point) -> Option<Point> {
        let reachable = self.paths.measure_distances(robot);
        let [robots, shelters] = [&self.robots, &self.shelters].map(|points| {
            points
                .iter()
                .copied()
                .filter(|point| reachable.contains_key(point))
                .collect::<Vec<_>>()
        });

        match (&robots[..], &shelters[..]) {
            ([_], [shelter]) => Some(*shelter),
            _ => None,
        }
    }

    fn instructions(&self, robot: Point) -> Vec<Option<usize>> {
        self.shelters
            .iter()
            .map(|&shelter| {
                self.paths
                    .a_star(robot, shelter, |point| point.manhattan_distance(shelter))
                    .map(|path| path.len() - 1)
            })
            .collect()
    }

    fn place(
        &self,
        fewest: &HashMap<Vec<bool>, usize>,
        instructions: &[Option<usize>],
    ) -> HashMap<Vec<bool>, usize> {
        fewest
            .iter()
            .flat_map(|(taken, &so_far)| {
                instructions
                    .iter()
                    .enumerate()
                    .filter(|&(shelter, _)| !taken[shelter])
                    .filter_map(move |(shelter, &instructions)| {
                        let mut taken = taken.clone();
                        taken[shelter] = true;
                        Some((taken, so_far + instructions?))
                    })
            })
            .fold(HashMap::new(), |mut fewest, (taken, instructions)| {
                let fewest_taken = fewest.entry(taken).or_insert(instructions);
                *fewest_taken = (*fewest_taken).min(instructions);
                fewest
            })
    }
}

impl Search<Vec<Point>> for Region {
    fn adjacent(&self, robots: &Vec<Point>) -> impl Iterator<Item = Vec<Point>> {
        [Up, Down, Left, Right].into_iter().map(|direction| {
            robots
                .iter()
                .map(|&robot| {
                    let next = robot + direction;
                    if self.paths.adjacent(&robot).any(|open| open == next) {
                        next
                    } else {
                        robot
                    }
                })
                .collect()
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use yare::parameterized;

    const EXAMPLE: &str = r#"###################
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
"#;

    #[parameterized(
        example = { EXAMPLE, "48384" },
    )]
    fn a_example(input: &str, expected: &str) {
        assert_eq!(&a(input).to_string(), expected);
    }

    #[parameterized(
        example = { EXAMPLE, "11424" },
    )]
    fn b_example(input: &str, expected: &str) {
        assert_eq!(&b(input).to_string(), expected);
    }
}
