use std::fmt;

fn main() {
    let input = include_str!("input/8.txt");

    println!("a: {}", a(input));
    println!("b: {}", b(input));
}

fn a(input: &str) -> impl fmt::Display {
    let Parameters {
        seed,
        start,
        length,
    } = parse(input);

    (start..start + length)
        .map(|position| letter(seed, position) as char)
        .collect::<String>()
}

fn b(input: &str) -> impl fmt::Display {
    let Parameters {
        seed,
        start,
        length,
    } = parse(input);

    let start = start + 100000000000000;

    (start..start + length)
        .map(|position| letter(seed, position) as char)
        .collect::<String>()
}

struct Parameters<'b> {
    pub seed: &'b [u8],
    pub start: usize,
    pub length: usize,
}

fn parse(input: &str) -> Parameters<'_> {
    let mut values = input
        .lines()
        .map(|line| line.split_once(": ").unwrap().1.trim());

    Parameters {
        seed: values.next().unwrap().as_bytes(),
        start: values.next().unwrap().parse().unwrap(),
        length: values.next().unwrap().parse().unwrap(),
    }
}

fn letter(seed: &[u8], position: usize) -> u8 {
    if position <= seed.len() {
        return seed[position - 1];
    }

    let (step, length) = (1..)
        .scan(seed.len(), |length, step| {
            *length += step;
            Some((step, *length))
        })
        .find(|&(_, length)| position <= length)
        .unwrap();

    letter(seed, step + length - position)
}

#[cfg(test)]
mod tests {
    use super::*;
    use yare::parameterized;

    const EXAMPLE: &str = r#"Seed: abcde
Password start: 60
Password length: 8
"#;

    #[parameterized(
        example = { EXAMPLE, "dceacbed" },
    )]
    fn a_example(input: &str, expected: &str) {
        assert_eq!(&a(input).to_string(), expected);
    }
}
