mod color;

use color::Color;
use std::fmt;
use std::str::FromStr;

fn main() {
    let input = include_str!("input/4.txt");

    println!("a: {}", a(input));
    println!("b: {}", b(input));
}

fn a(input: &str) -> impl fmt::Display {
    input.lines().map(|line| parse(line).cost()).sum::<usize>()
}

fn b(input: &str) -> impl fmt::Display {
    parse(input).cost()
}

fn parse(input: &str) -> Barcode {
    let barcode = input.lines().map(str::trim).collect::<String>();

    barcode.parse::<Barcode>().unwrap()
}

struct Barcode(Vec<Option<Color>>);

impl FromStr for Barcode {
    type Err = char;

    fn from_str(input: &str) -> Result<Self, Self::Err> {
        input
            .chars()
            .map(|c| match c {
                '?' => Ok(None),
                c => Color::try_from(c).map(Some),
            })
            .collect::<Result<_, _>>()
            .map(Barcode)
    }
}

impl Barcode {
    fn cost(&self) -> usize {
        (1..)
            .find(|&instructions| self.is_printable(instructions))
            .unwrap()
    }

    fn is_printable(&self, instructions: usize) -> bool {
        (0..instructions).all(|offset| {
            let mut colors = self.0.iter().skip(offset).step_by(instructions).flatten();
            colors
                .next()
                .is_none_or(|first| colors.all(|color| color == first))
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use yare::parameterized;

    #[parameterized(
        example = { "rgbrgbrgbr\n?rv\no??v???y\n??bg?v??\n??b?????\n???\n", "16" },
        repeat = { "rgbrgbrgbr", "3" },
    )]
    fn a_example(input: &str, expected: &str) {
        assert_eq!(&a(input).to_string(), expected);
    }

    #[parameterized(
        example = { "rro??\n?g\n?g???\n??r?????\n??g?\n??\nyy?v?o\n???v\nb?g??\n?y??v?or\n????r?o\n??\n?????\n?r??v?r\n", "16" },
        deux = { "rg\nrg\nrg", "2" },
    )]
    fn b_example(input: &str, expected: &str) {
        assert_eq!(&b(input).to_string(), expected);
    }
}
