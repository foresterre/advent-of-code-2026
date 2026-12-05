use std::collections::HashSet;
use std::fmt;

fn main() {
    let input = include_str!("input/5.txt");

    println!("a: {}", a(input));
    println!("b: {}", b(input));
}

fn a(input: &str) -> impl fmt::Display {
    reachable(input, 3, u64::MAX).iter().sum::<u64>()
}

fn b(input: &str) -> impl fmt::Display {
    reachable(input, 10_000, 9999).iter().sum::<u64>()
}

fn reachable(input: &str, presses: usize, max: u64) -> HashSet<u64> {
    let buttons = input
        .split_whitespace()
        .map(|button| button.trim_matches(['[', ']']))
        .collect::<Vec<_>>();

    let mut seen = HashSet::from([0]);
    let mut new = vec![0];

    for _ in 0..presses {
        new = new
            .iter()
            .flat_map(|&value| buttons.iter().map(move |button| press(button, value)))
            .filter(|&value| value <= max && seen.insert(value))
            .collect();
    }

    seen
}

fn press(button: &str, value: u64) -> u64 {
    match button.split_once("->") {
        Some((from, to)) => value.to_string().replace(from, to).parse().unwrap(),
        None => match button {
            "oct" => format!("{value:o}").parse().unwrap(),
            "bksp" => value / 10,
            _ if button.starts_with('*') => value * button[1..].parse::<u64>().unwrap(),
            _ if button.starts_with('/') => value / button[1..].parse::<u64>().unwrap(),
            _ => format!("{value}{button}").parse().unwrap(),
        },
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use yare::parameterized;

    #[parameterized(
        example = { "[9] [*9] [/2] [1->9] [oct] [bksp]", "4268" },
        leading_zero = { "[12] [1->0]", "122852" },
    )]
    fn a_example(input: &str, expected: &str) {
        assert_eq!(&a(input).to_string(), expected);
    }

    #[parameterized(
        example = { "[9] [*9] [/2] [1->9] [oct] [bksp]", "35332647" },
        no_overflow = { "[99999] [/10]", "0" },
    )]
    fn b_example(input: &str, expected: &str) {
        assert_eq!(&b(input).to_string(), expected);
    }
}
