use std::collections::BTreeMap;
use std::fmt;

fn main() {
    let input = include_str!("input/1.txt");

    println!("a: {}", a(input));
    println!("b: {}", b(input));
}

fn a(input: &str) -> impl fmt::Display {
    group_by_count(parse(input))
        .into_values()
        .rev()
        .flatten()
        .take(3)
        .product::<u64>()
}

fn b(input: &str) -> impl fmt::Display {
    group_by_count(parse(input))
        .into_values()
        .flatten()
        .take(3)
        .product::<u64>()
}

fn parse(input: &str) -> impl Iterator<Item = u64> {
    input
        .lines()
        .map(|line| line.trim().parse::<u64>().unwrap())
}

fn count_ids(ids: impl Iterator<Item = u64>) -> BTreeMap<u64, u64> {
    ids.fold(BTreeMap::new(), |mut counts, id| {
        *counts.entry(id).or_default() += 1;
        counts
    })
}

fn group_by_count(ids: impl Iterator<Item = u64>) -> BTreeMap<u64, Vec<u64>> {
    count_ids(ids)
        .into_iter()
        .fold(BTreeMap::new(), |mut by_count, (id, n)| {
            by_count.entry(n).or_insert_with(Vec::new).push(id);
            by_count
        })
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
