use crate::iterate::Iterate;
use std::collections::HashMap;
use std::hash::Hash;
use std::ops::{Add, Div, Mul, Neg, Sub};
use std::str::FromStr;

pub struct Grid(Vec<Vec<bool>>);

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

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct Point {
    pub x: isize,
    pub y: isize,
}

impl Point {
    pub fn parse(point: &str) -> Point {
        let Ok(point) = point.parse();
        point
    }
}

impl FromStr for Point {
    type Err = !;

    fn from_str(point: &str) -> Result<Self, Self::Err> {
        let (x, y) = point.split_once(',').unwrap();

        Ok(Point {
            x: x.parse().unwrap(),
            y: y.parse().unwrap(),
        })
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

impl Mul<isize> for Point {
    type Output = Point;

    fn mul(self, factor: isize) -> Point {
        Point {
            x: self.x * factor,
            y: self.y * factor,
        }
    }
}

impl Div<isize> for Point {
    type Output = Point;

    fn div(self, divisor: isize) -> Point {
        Point {
            x: self.x / divisor,
            y: self.y / divisor,
        }
    }
}

impl Neg for Point {
    type Output = Point;

    fn neg(self) -> Point {
        Point {
            x: -self.x,
            y: -self.y,
        }
    }
}

pub trait Orient: Sized {
    fn rotate_90(&self) -> Self;
    fn transpose(&self) -> Self;

    fn orientations(self) -> impl Iterator<Item = Self> {
        let transposed = self.transpose();

        [self, transposed]
            .into_iter()
            .flat_map(|orientation| orientation.iterate(Self::rotate_90).take(4))
    }
}

impl Orient for Point {
    fn rotate_90(&self) -> Point {
        Point {
            x: -self.y,
            y: self.x,
        }
    }

    fn transpose(&self) -> Point {
        Point {
            x: self.y,
            y: self.x,
        }
    }
}

impl<K: Copy + Eq + Hash> Orient for HashMap<K, Point> {
    fn rotate_90(&self) -> Self {
        self.iter()
            .map(|(&key, point)| (key, point.rotate_90()))
            .collect()
    }

    fn transpose(&self) -> Self {
        self.iter()
            .map(|(&key, point)| (key, point.transpose()))
            .collect()
    }
}
