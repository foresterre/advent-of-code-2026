use crate::graph::Graph;
use crate::iterate::Iterate;
use std::collections::HashMap;
use std::hash::Hash;
use std::ops::{Add, Div, Mul, Neg, Sub};
use std::str::FromStr;

pub struct Grid<T>(Vec<Vec<T>>);

impl<T> FromIterator<Vec<T>> for Grid<T> {
    fn from_iter<I: IntoIterator<Item = Vec<T>>>(rows: I) -> Self {
        Grid(rows.into_iter().collect())
    }
}

impl<T> Grid<T> {
    pub fn width(&self) -> usize {
        self.0.first().map_or(0, Vec::len)
    }

    pub fn height(&self) -> usize {
        self.0.len()
    }

    pub fn get(&self, Point { x, y }: Point) -> Option<&T> {
        let (Ok(x), Ok(y)) = (usize::try_from(x), usize::try_from(y)) else {
            return None;
        };

        self.0.get(y).and_then(|row| row.get(x))
    }

    pub fn iter(&self) -> impl Iterator<Item = (Point, &T)> {
        self.0.iter().enumerate().flat_map(|(y, row)| {
            row.iter().enumerate().map(move |(x, cell)| {
                let point = Point {
                    x: x as isize,
                    y: y as isize,
                };
                (point, cell)
            })
        })
    }

    pub fn connect(&self, is_open: impl Fn(&T) -> bool) -> Graph<Point> {
        let is_open = &is_open;

        self.iter()
            .filter(|(_, cell)| is_open(cell))
            .flat_map(|(point, _)| {
                [point + Orientation::Right, point + Orientation::Down]
                    .into_iter()
                    .filter(move |&next| self.get(next).is_some_and(is_open))
                    .map(move |next| (point, next))
            })
            .collect()
    }
}

impl FromStr for Grid<bool> {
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

impl Grid<bool> {
    pub fn is_tree(&self, point: Point) -> bool {
        self.get(point).copied().unwrap_or(false)
    }

    pub fn trees(&self) -> impl Iterator<Item = Point> {
        self.iter()
            .filter(|&(_, &tree)| tree)
            .map(|(point, _)| point)
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Hash)]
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

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Orientation {
    Up,
    Down,
    Left,
    Right,
}

impl From<Orientation> for Point {
    fn from(orientation: Orientation) -> Point {
        match orientation {
            Orientation::Up => Point { x: 0, y: -1 },
            Orientation::Down => Point { x: 0, y: 1 },
            Orientation::Left => Point { x: -1, y: 0 },
            Orientation::Right => Point { x: 1, y: 0 },
        }
    }
}

impl Add<Orientation> for Point {
    type Output = Point;

    fn add(self, orientation: Orientation) -> Point {
        self + Point::from(orientation)
    }
}

impl Neg for Orientation {
    type Output = Orientation;

    fn neg(self) -> Orientation {
        match self {
            Orientation::Up => Orientation::Down,
            Orientation::Down => Orientation::Up,
            Orientation::Left => Orientation::Right,
            Orientation::Right => Orientation::Left,
        }
    }
}

impl Point {
    pub fn rotate_90(&self) -> Point {
        Point {
            x: -self.y,
            y: self.x,
        }
    }

    pub fn transpose(&self) -> Point {
        Point {
            x: self.y,
            y: self.x,
        }
    }

    pub fn manhattan_distance(&self, other: Point) -> usize {
        self.x.abs_diff(other.x) + self.y.abs_diff(other.y)
    }
}

pub fn orientations<K: Copy + Eq + Hash>(
    points: HashMap<K, Point>,
) -> impl Iterator<Item = HashMap<K, Point>> {
    let transposed = transform(&points, Point::transpose);

    [points, transposed].into_iter().flat_map(|points| {
        points
            .iterate(|points| transform(points, Point::rotate_90))
            .take(4)
    })
}

fn transform<K: Copy + Eq + Hash>(
    points: &HashMap<K, Point>,
    f: fn(&Point) -> Point,
) -> HashMap<K, Point> {
    points.iter().map(|(&key, point)| (key, f(point))).collect()
}
