use std::cmp::Reverse;
use std::collections::BTreeMap;
use std::fmt;

fn main() {
    let input = include_str!("input/1.txt");

    println!("a: {}", a(input));
    println!("b: {}", b(input));
}

fn a(input: &str) -> impl fmt::Display {
    parse(input)
        .collect::<Counter>()
        .most_common(3)
        .product::<u64>()
}

fn b(input: &str) -> impl fmt::Display {
    parse(input)
        .collect::<Counter>()
        .least_common(3)
        .product::<u64>()
}

fn parse(input: &str) -> impl Iterator<Item = u64> {
    input
        .lines()
        .map(|line| line.trim().parse::<u64>().unwrap())
}

struct Counter(BTreeMap<u64, u64>);

impl FromIterator<u64> for Counter {
    fn from_iter<I: IntoIterator<Item = u64>>(ids: I) -> Self {
        Counter(ids.into_iter().fold(BTreeMap::new(), |mut counts, id| {
            *counts.entry(id).or_default() += 1;
            counts
        }))
    }
}

impl Counter {
    fn most_common(&self, n: usize) -> impl Iterator<Item = u64> {
        let mut entries = self.0.iter().collect::<Vec<_>>();
        entries.sort_by_key(|&(_, &count)| Reverse(count));
        entries.into_iter().take(n).map(|(&id, _)| id)
    }

    fn least_common(&self, n: usize) -> impl Iterator<Item = u64> {
        let mut entries = self.0.iter().collect::<Vec<_>>();
        entries.sort_by_key(|&(_, &count)| count);
        entries.into_iter().take(n).map(|(&id, _)| id)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = r#"57
57
55
57
76
78
57
45
43
78
43
76
43
78
57
45
57
76
43
43
76
"#;

    #[test]
    fn a_example() {
        let out = a(EXAMPLE).to_string();
        assert_eq!(&out, "186276");
    }

    #[test]
    fn b_example() {
        let out = b(EXAMPLE).to_string();
        assert_eq!(&out, "193050");
    }
}
