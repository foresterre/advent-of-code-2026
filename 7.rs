use commons::grid::Point;
use std::collections::HashMap;
use std::fmt;

fn main() {
    let input = include_str!("input/7.txt");

    println!("a: {}", a(input));
    println!("b: {}", b(input));
}

fn a(input: &str) -> impl fmt::Display {
    let instructions = parse(input);
    let Point { x, y } = instructions.locate("SHOVEL", &mut HashMap::new());

    format!("{x},{y}")
}

fn b(input: &str) -> impl fmt::Display {
    todo!() as u64
}

fn parse(input: &str) -> Instructions<'_> {
    Instructions(
        input
            .lines()
            .map(|line| {
                let (name, location) = line.trim().split_once(" is ").unwrap();
                (name, parse_location(location))
            })
            .collect(),
    )
}

fn parse_location(location: &str) -> Location<'_> {
    if let Some(at) = location.strip_prefix("at ") {
        Location::At(Point::parse(at))
    } else if let Some(between) = location.strip_prefix("between ") {
        let (from, to) = between.split_once(" and ").unwrap();
        Location::Between(from, to)
    } else {
        let (offset, from) = location.split_once(" from ").unwrap();
        Location::From(Point::parse(offset), from)
    }
}

struct Instructions<'a>(HashMap<&'a str, Location<'a>>);

impl<'a> Instructions<'a> {
    fn locate(&self, name: &'a str, known: &mut HashMap<&'a str, Point>) -> Point {
        if let Some(&point) = known.get(name) {
            return point;
        }

        let point = match self.0[name] {
            Location::At(point) => point,
            Location::From(offset, from) => self.locate(from, known) + offset,
            Location::Between(from, to) => {
                let (from, to) = (self.locate(from, known), self.locate(to, known));
                Point {
                    x: (from.x + to.x) / 2,
                    y: (from.y + to.y) / 2,
                }
            }
        };

        known.insert(name, point);
        point
    }
}

enum Location<'a> {
    At(Point),
    From(Point, &'a str),
    Between(&'a str, &'a str),
}

#[cfg(test)]
mod tests {
    use super::*;
    use yare::parameterized;

    const EXAMPLE: &str = r#"A is at 10606,13707
B is +17,-161 from A
C is -91,+60 from D
E is at 10379,13888
G is +0,-0 from H
SHOVEL is between F and C
F is at 9960,13817
D is between E and B
"#;

    #[parameterized(
        example = { EXAMPLE, "10185,13797" },
    )]
    fn a_example(input: &str, expected: &str) {
        assert_eq!(&a(input).to_string(), expected);
    }

    const X1: &str = r#"A is at 3,4
B is between A and C
B is between X and C
"#;

    const X2: &str = r#"A is at 3,4
B is between A and C
B is between D and C
D is -1,-2 from X
"#;

    #[parameterized(
        x1 = { X1, "3,4" },
        x2 = { X2, "4,6" },
    )]
    fn b_example(input: &str, expected: &str) {
        assert_eq!(&b(input).to_string(), expected);
    }

    #[test]
    fn bbb_debug() {
        let output = b(X2);

        assert_eq!(&output.to_string(), "4,6");
    }
}
