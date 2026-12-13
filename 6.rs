use commons::graph::Graph;
use commons::grid::{Point, orientations};
use commons::iterate::Iterate;
use std::collections::{HashMap, HashSet};
use std::fmt;

fn main() {
    let input = include_str!("input/6.txt");

    println!("a: {}", a(input));
    println!("b: {}", b(input));
}

fn a(input: &str) -> impl fmt::Display {
    let lights = parse(input);

    find_middle(&lights)
}

fn b(input: &str) -> impl fmt::Display {
    let lights = parse(input);
    let untangled = untangle(&lights);

    let lighting_system = LightingSystem::orient(
        untangled,
        [
            Point { x: 47, y: 30 },
            Point { x: 29, y: 59 },
            Point { x: 56, y: 35 },
        ],
    );
    let Point { x, y } = lighting_system.place(2026);

    format!("{x},{y}")
}

fn parse(input: &str) -> Graph<u64> {
    input
        .lines()
        .flat_map(|line| {
            let (from, to) = line.trim().split_once('-').unwrap();
            let from = from.parse().unwrap();
            to.split(',').map(move |to| (from, to.parse().unwrap()))
        })
        .collect()
}

fn find_middle(wires: &Graph<u64>) -> u64 {
    let lights = wires.nodes().collect::<Lights>();

    lights
        .iterate(|lights| lights.remove_border(wires))
        .find(|lights| lights.ids.len() <= 1)
        .and_then(|lights| lights.ids.into_iter().next())
        .unwrap()
}

struct Lights {
    ids: HashSet<u64>,
}

impl FromIterator<u64> for Lights {
    fn from_iter<I: IntoIterator<Item = u64>>(lights: I) -> Self {
        Lights {
            ids: lights.into_iter().collect(),
        }
    }
}

impl Lights {
    fn remove_border(&self, wires: &Graph<u64>) -> Lights {
        self.ids
            .iter()
            .copied()
            .filter(|&light| wires.neighbours(light).intersection(&self.ids).count() == 4)
            .collect()
    }
}

struct LightingSystem {
    grid: HashMap<u64, Point>,
    light_1: Point,
}

impl LightingSystem {
    fn orient(grid: HashMap<u64, Point>, lights123: [Point; 3]) -> LightingSystem {
        orientations(grid)
            .map(|grid| LightingSystem {
                grid,
                light_1: lights123[0],
            })
            .find(|lighting_system| {
                (1..=3)
                    .zip(lights123)
                    .all(|(light, coordinates)| lighting_system.place(light) == coordinates)
            })
            .unwrap()
    }

    fn place(&self, light: u64) -> Point {
        self.light_1 + self.grid[&light] - self.grid[&1]
    }
}

fn untangle(wires: &Graph<u64>) -> HashMap<u64, Point> {
    let side = wires.nodes().count().isqrt() - 1;
    let mut corners = wires
        .nodes()
        .filter(|&light| wires.neighbours(light).len() == 2);

    let from_left = wires.measure_distances(corners.next().unwrap());
    // dbg!(from_left);
    let right = corners.find(|corner| from_left[corner] == side).unwrap();
    // dbg!(right);
    let from_right = wires.measure_distances(right);
    // dbg!(from_right);

    wires
        .nodes()
        .map(|light| {
            let (left, right) = (from_left[&light], from_right[&light]);
            let x = (left + side - right) / 2;
            let y = (left + right - side) / 2;

            // dbg!(x, y);

            (
                light,
                Point {
                    x: x as isize,
                    y: y as isize,
                },
            )
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use yare::parameterized;

    const EXAMPLE: &str = r#"7-8
6-9,8
1-4,6
5-7,6,2
9-2,4
3-1
8-3
"#;

    // grrr.
    const NESTED: &str = r#"1-2,6
2-3,7
3-4,8
4-5,9
5-10
6-7,11
7-8,12
8-9,13
9-10,14
10-15
11-12,16
12-13,17
13-14,18
14-15,19
15-20
16-17,21
17-18,22
18-19,23
19-20,24
20-25
21-22
22-23
23-24
24-25
"#;

    #[parameterized(
        example = { EXAMPLE, "6" },
        nested = { NESTED, "13" },
    )]
    fn a_example(input: &str, expected: &str) {
        assert_eq!(&a(input).to_string(), expected);
    }

    #[parameterized(
        example = { EXAMPLE, 7, Point { x: 12, y: 22 } },
    )]
    fn b_example(input: &str, light: u64, expected: Point) {
        let lighst = parse(input);
        let untangled = untangle(&lighst);

        let lighting_system = LightingSystem::orient(
            untangled,
            [
                Point { x: 11, y: 20 },
                Point { x: 10, y: 22 },
                Point { x: 12, y: 20 },
            ],
        );

        assert_eq!(lighting_system.place(light), expected);
    }
}
