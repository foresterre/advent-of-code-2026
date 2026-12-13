use commons::graph::Graph;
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
    todo!() as u64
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
}
