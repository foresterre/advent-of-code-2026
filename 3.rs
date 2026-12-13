use commons::grid::{Grid, Point};
use std::fmt;

fn main() {
    let input = include_str!("input/3.txt");

    println!("a: {}", a(input));
    println!("b: {}", b(input));
}

fn a(input: &str) -> impl fmt::Display {
    let grid = input.parse::<Grid<bool>>().unwrap();

    grid.squares().filter(|&(from, to)| from.y == to.y).count()
}

fn b(input: &str) -> impl fmt::Display {
    let grid = input.parse::<Grid<bool>>().unwrap();

    grid.squares().count()
}

trait Squares {
    fn squares(&self) -> impl Iterator<Item = (Point, Point)>;
}

impl Squares for Grid<bool> {
    fn squares(&self) -> impl Iterator<Item = (Point, Point)> {
        self.trees()
            .flat_map(|from| self.trees().map(move |to| (from, to)))
            .filter(|&(from, to)| to.x > from.x && to.y >= from.y)
            .filter(|&(from, to)| {
                let side = (to - from).rotate_90();
                self.is_tree(from + side) && self.is_tree(to + side)
            })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use yare::parameterized;

    #[parameterized(
        one_corners = { "#...#\n.....\n.....\n.....\n#...#", "1" },
        one_offset = { ".#..#\n.....\n.....\n.#..#\n.....", "1" },
        one_mini = { ".....\n.....\n.##..\n.##..\n.....", "1" },
        one_yuk = { "#.###\n.##.#\n##.##\n.#.#.\n.##.#", "1" },
        two_nest = { "#..#\n.##.\n.##.\n#..#", "2" },
        two_corner = { "#...#\n.....\n..#.#\n.....\n#.#.#", "2" },
        two_overlapping = { "#...#..\n.......\n..#...#\n.......\n#...#..\n.......\n..#...#", "2" },
        two_sep = { ".##..\n.##.#\n.....\n#.##.\n..##.", "2" },
        four_small_one_und_large = { "#.#.#\n.....\n#.#.#\n.....\n#.#.#", "5" },
        thirty_full = { "#####\n#####\n#####\n#####\n#####", "30" },
    )]
    fn a_example(input: &str, expected: &str) {
        assert_eq!(&a(input).to_string(), expected);
    }

    #[parameterized(
        one_corners = { "#...#\n.....\n.....\n.....\n#...#", "1" },
        one_tilt = { ".#...\n....#\n.....\n#....\n...#.", "1" },
        one_dia = { "..#..\n.....\n#...#\n.....\n..#..", "1" },
        one_tilt_big_boi = { "....#..\n.......\n#......\n.......\n......#\n.......\n..#....", "1" },
        six_align = { "#..#..#\n.......\n.......\n#..#..#\n.......\n.......\n#..#..#", "6" },
        six_tilt = { "..#....\n....#..\n.#....#\n...#...\n#....#.\n..#....\n....#..", "6" },
        five_yuk = { "#.###\n.##.#\n##.##\n.#.#.\n.##.#", "5" },
        full = { "#######\n#######\n#######\n#######\n#######\n#######\n#######", "196" },
    )]
    fn b_example(input: &str, expected: &str) {
        assert_eq!(&b(input).to_string(), expected);
    }
}
