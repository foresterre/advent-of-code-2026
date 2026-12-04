mod color;

use color::Color;
use std::cmp::Reverse;
use std::fmt;

fn main() {
    let input = include_str!("input/2.txt");

    println!("a: {}", a(input));
    println!("b: {}", b(input));
}

fn a(input: &str) -> impl fmt::Display {
    parse(input).scan(Color::Red, r#move).sum::<u64>()
}

fn b(input: &str) -> impl fmt::Display {
    let mut program = parse(input).collect::<Vec<_>>();
    program.sort_by_key(|&color| Reverse(Color::Red.distance_to(color)));

    program.into_iter().scan(Color::Red, r#move).sum::<u64>()
}

fn parse(input: &str) -> impl Iterator<Item = Color> {
    input.trim().chars().map(|c| Color::try_from(c).unwrap())
}

fn r#move(at: &mut Color, to: Color) -> Option<u64> {
    let distance = at.distance_to(to);
    *at = to;
    Some(distance)
}

impl Color {
    fn distance_to(self, to: Color) -> u64 {
        (to as u64 + 5 - self as u64) % 6 + 1
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use yare::parameterized;

    #[parameterized(
        example = { "obbvb", "16" },
        forward = { "roygbv", "11" },
        backward = { "vbgyor", "30" },
        repeat = { "vvvvvv", "35" },
        shuffled = { "vrvbvg", "21" },
        gap = { "groovyyoyo", "37" },
        no_wrap = { "roygbvroygbvroygbv", "23" },
    )]
    fn a_example(input: &str, expected: &str) {
        assert_eq!(&a(input).to_string(), expected);
    }

    #[parameterized(
        example = { "rybryb", "32" },
        forward = { "roygbv", "31" },
        backward = { "vbgyor", "31" },
        repeat = { "vvvvvv", "35" },
        shuffled = { "vrvbvg", "33" },
        gap = { "groovyyoyo", "55" },
        no_wrap = { "roygbvroygbvroygbv", "103" },
    )]
    fn b_example(input: &str, expected: &str) {
        assert_eq!(&b(input).to_string(), expected);
    }
}
