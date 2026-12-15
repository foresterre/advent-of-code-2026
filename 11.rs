use std::collections::BTreeMap;
use std::fmt;

fn main() {
    let input = include_str!("input/11.txt");

    println!("a: {}", a(input));
    println!("b: {}", b(input));
}

fn a(input: &str) -> impl fmt::Display {
    parse(input).run(2026)
}

fn b(input: &str) -> impl fmt::Display {
    parse(input).count_locations(2026)
}

fn parse(input: &str) -> LogisticsSoftware {
    input
        .lines()
        .enumerate()
        .map(|(number, line)| {
            Instruction::parse(line.trim())
                .unwrap_or_else(|| panic!("invalid instruction `{line}` at line {}", number + 1))
        })
        .collect()
}

struct LogisticsSoftware(Vec<Instruction>);

impl FromIterator<Instruction> for LogisticsSoftware {
    fn from_iter<I: IntoIterator<Item = Instruction>>(instructions: I) -> Self {
        LogisticsSoftware(instructions.into_iter().collect())
    }
}

impl LogisticsSoftware {
    fn run(&self, item_number: i64) -> i64 {
        self.0
            .iter()
            .fold(item_number, |acc, instruction| instruction.execute(acc))
    }

    fn count_locations(&self, item_number: i64) -> i64 {
        let furthest = item_number.abs()
            + self
                .0
                .iter()
                .map(|instruction| instruction.operation.x().abs())
                .sum::<i64>();
        let all = vec![Interval {
            from: -furthest,
            to: furthest,
            locations: 1,
        }];

        self.0
            .iter()
            .fold(all, |intervals, instruction| {
                Interval::merge(
                    intervals
                        .into_iter()
                        .flat_map(|interval| instruction.execute_interval(interval)),
                )
            })
            .into_iter()
            .find(|interval| (interval.from..=interval.to).contains(&item_number))
            .map_or(0, |interval| interval.locations)
    }
}

struct Instruction {
    operation: Operation,
    condition: Option<Condition>,
}

impl Instruction {
    fn parse(line: &str) -> Option<Instruction> {
        let (operation, condition) = match line.split_once(" if ") {
            Some((operation, condition)) => (operation, Some(Condition::parse(condition)?)),
            None => (line, None),
        };

        Some(Instruction {
            operation: Operation::parse(operation)?,
            condition,
        })
    }

    fn execute(&self, acc: i64) -> i64 {
        if self.condition.is_none_or(|condition| condition.is_met(acc)) {
            self.operation.apply(acc)
        } else {
            acc
        }
    }

    fn execute_interval(&self, interval: Interval) -> impl Iterator<Item = Interval> {
        let (run, skipped) = match self.condition {
            None => (Some(interval), None),
            Some(Condition::LessThan(y)) => {
                (interval.clamp(i64::MIN, y - 1), interval.clamp(y, i64::MAX))
            }
            Some(Condition::GreaterThan(y)) => {
                (interval.clamp(y + 1, i64::MAX), interval.clamp(i64::MIN, y))
            }
        };

        run.map(|run| self.operation.apply_interval(run))
            .into_iter()
            .chain(skipped)
    }
}

#[derive(Clone, Copy)]
enum Operation {
    Add(i64),
    SubtractFrom(i64),
}

impl Operation {
    fn parse(operation: &str) -> Option<Operation> {
        let expression = operation.strip_prefix("acc = ")?;

        match expression.strip_prefix("acc + ") {
            Some(x) => Some(Operation::Add(x.parse().ok()?)),
            None => {
                let x = expression.strip_suffix(" - acc")?;
                Some(Operation::SubtractFrom(x.parse().ok()?))
            }
        }
    }

    fn apply(self, acc: i64) -> i64 {
        match self {
            Operation::Add(x) => acc + x,
            Operation::SubtractFrom(x) => x - acc,
        }
    }

    fn apply_interval(self, interval: Interval) -> Interval {
        let (from, to) = (self.apply(interval.from), self.apply(interval.to));

        Interval {
            from: from.min(to),
            to: from.max(to),
            ..interval
        }
    }

    fn x(self) -> i64 {
        match self {
            Operation::Add(x) | Operation::SubtractFrom(x) => x,
        }
    }
}

#[derive(Clone, Copy)]
enum Condition {
    LessThan(i64),
    GreaterThan(i64),
}

impl Condition {
    fn parse(condition: &str) -> Option<Condition> {
        match condition.strip_prefix("acc ")?.split_once(' ')? {
            ("<", y) => Some(Condition::LessThan(y.parse().ok()?)),
            (">", y) => Some(Condition::GreaterThan(y.parse().ok()?)),
            _ => None,
        }
    }

    fn is_met(self, acc: i64) -> bool {
        match self {
            Condition::LessThan(y) => acc < y,
            Condition::GreaterThan(y) => acc > y,
        }
    }
}

#[derive(Clone, Copy)]
struct Interval {
    from: i64,
    to: i64,
    locations: i64,
}

impl Interval {
    fn clamp(self, from: i64, to: i64) -> Option<Interval> {
        let (from, to) = (self.from.max(from), self.to.min(to));
        (from <= to).then_some(Interval { from, to, ..self })
    }

    fn merge(intervals: impl Iterator<Item = Interval>) -> Vec<Interval> {
        let changes = intervals.fold(BTreeMap::new(), |mut changes, interval| {
            *changes.entry(interval.from).or_insert(0) += interval.locations;
            *changes.entry(interval.to + 1).or_insert(0) -= interval.locations;
            changes
        });

        changes
            .into_iter()
            .scan(0, |locations, (from, change)| {
                *locations += change;
                Some((from, *locations))
            })
            .collect::<Vec<_>>()
            .windows(2)
            .filter(|pair| pair[0].1 != 0)
            .map(|pair| Interval {
                from: pair[0].0,
                to: pair[1].0 - 1,
                locations: pair[0].1,
            })
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use yare::parameterized;

    const EXAMPLE: &str = r#"acc = acc + 48 if acc < 460
acc = 1538 - acc
acc = 2109 - acc if acc > 1055
acc = acc + 513
acc = acc + -8 if acc > 1554
acc = 3937 - acc
acc = 4773 - acc if acc > 2385
acc = acc + 1 if acc > 2380
acc = 4765 - acc if acc < 2382
acc = acc + -1 if acc < 2384
acc = 4769 - acc if acc < 2385
acc = acc + -359
"#;

    #[parameterized(
        example = { EXAMPLE, "3545" },
    )]
    fn a_example(input: &str, expected: &str) {
        assert_eq!(&a(input).to_string(), expected);
    }

    #[parameterized(
        example = { EXAMPLE, "40" },
    )]
    fn b_example(input: &str, expected: &str) {
        assert_eq!(&b(input).to_string(), expected);
    }
}
