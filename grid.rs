use std::ops::{Add, Sub};
use std::str::FromStr;

pub struct Grid(Vec<Vec<bool>>);

#[derive(Clone, Copy)]
pub struct Point {
    pub x: isize,
    pub y: isize,
}

impl FromStr for Grid {
    type Err = char;

    fn from_str(input: &str) -> Result<Self, Self::Err> {
        fn parse_cell(c: char) -> Result<bool, char> {
            match c {
                '#' => Ok(true),
                '.' => Ok(false),
                other => Err(other),
            }
        }

        input
            .lines()
            .map(|line| line.trim().chars().map(parse_cell).collect())
            .collect::<Result<_, _>>()
            .map(Grid)
    }
}

impl Grid {
    pub fn is_tree(&self, Point { x, y }: Point) -> bool {
        let (Ok(x), Ok(y)) = (usize::try_from(x), usize::try_from(y)) else {
            return false;
        };

        self.0
            .get(y)
            .and_then(|row| row.get(x))
            .copied()
            .unwrap_or(false)
    }

    pub fn trees(&self) -> impl Iterator<Item = Point> {
        self.0.iter().enumerate().flat_map(|(y, row)| {
            row.iter()
                .enumerate()
                .filter(|&(_, &tree)| tree)
                .map(move |(x, _)| Point {
                    x: x as isize,
                    y: y as isize,
                })
        })
    }
}

impl Point {
    pub fn rotate_90(self) -> Point {
        Point {
            x: -self.y,
            y: self.x,
        }
    }
}

impl Add for Point {
    type Output = Point;

    fn add(self, other: Point) -> Point {
        Point {
            x: self.x + other.x,
            y: self.y + other.y,
        }
    }
}

impl Sub for Point {
    type Output = Point;

    fn sub(self, other: Point) -> Point {
        Point {
            x: self.x - other.x,
            y: self.y - other.y,
        }
    }
}
