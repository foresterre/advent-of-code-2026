use commons::grid::Point;
use std::collections::HashMap;
use std::fmt;
use std::ops::Add;
use z3::ast::{Bool, Real};
use z3::{Model, SatResult, Solver};

pub fn run(input: &str) -> impl fmt::Display {
    let Point { x, y } = Whatever::parse(input).x_marks_the_spot().unwrap();

    format!("{x},{y}")
}

struct Whatever<'a> {
    solver: Solver,
    spots: HashMap<&'a str, Spot>,
}

impl<'a> Whatever<'a> {
    fn parse(input: &'a str) -> Whatever<'a> {
        let mut res = Whatever {
            solver: Solver::new(),
            spots: HashMap::new(),
        };

        for line in input.lines() {
            let (id, location) = line.trim().split_once(" is ").unwrap();
            res.constrain(id, location);
        }

        res
    }

    fn constrain(&mut self, id: &'a str, location: &'a str) {
        let spot = self.put(id);

        let constraint = if let Some(at) = location.strip_prefix("at ") {
            spot.eq(&Spot::from(Point::parse(at)))
        } else if let Some(between) = location.strip_prefix("between ") {
            let (from, to) = between.split_once(" and ").unwrap();
            (spot.clone() + spot).eq(&(self.put(from) + self.put(to)))
        } else {
            let (offset, from) = location.split_once(" from ").unwrap();
            spot.eq(&(self.put(from) + Spot::from(Point::parse(offset))))
        };

        self.solver.assert(constraint);
    }

    fn put(&mut self, id: &'a str) -> Spot {
        self.spots
            .entry(id)
            .or_insert_with(|| Spot {
                x: Real::new_const(format!("{id}_x")),
                y: Real::new_const(format!("{id}_y")),
            })
            .clone()
    }

    fn x_marks_the_spot(&mut self) -> Option<Point> {
        let x = self.put("X");

        if self.solver.check() != SatResult::Sat {
            return None;
        }
        let model = self.solver.get_model()?;
        let point = x.eval(&model)?;

        self.solver.assert(x.eq(&Spot::from(point)).not());
        (self.solver.check() == SatResult::Unsat).then_some(point)
    }
}

// you know, because Point is taken, but we need to use Z3's types here..., and I cant be bothereed to
// make Point generic over T.
#[derive(Clone)]
struct Spot {
    x: Real,
    y: Real,
}

impl Spot {
    fn eq(&self, other: &Spot) -> Bool {
        Bool::and(&[self.x.eq(&other.x), self.y.eq(&other.y)])
    }

    fn eval(&self, model: &Model) -> Option<Point> {
        Some(Point {
            x: Spot::to_int(&model.eval(&self.x, true)?)?,
            y: Spot::to_int(&model.eval(&self.y, true)?)?,
        })
    }

    fn to_int(real: &Real) -> Option<isize> {
        real.as_rational().and_then(|(num, _)| num.try_into().ok())
    }
}

impl From<Point> for Spot {
    fn from(Point { x, y }: Point) -> Spot {
        Spot {
            x: Real::from_rational(x as i64, 1),
            y: Real::from_rational(y as i64, 1),
        }
    }
}

impl Add for Spot {
    type Output = Spot;

    fn add(self, other: Spot) -> Spot {
        Spot {
            x: self.x + other.x,
            y: self.y + other.y,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use yare::parameterized;

    const X1: &str = r#"A is at 3,4
B is between A and C
B is between X and C
"#;

    const X2: &str = r#"A is at 3,4
B is between A and C
B is between D and C
D is -1,-2 from X
"#;

    #[parameterized(
        x1 = { X1, Some(Point { x: 3, y: 4 }) },
        x2 = { X2, Some(Point { x: 4, y: 6 }) },
    )]
    fn b_example(input: &str, expected: Option<Point>) {
        assert_eq!(Whatever::parse(input).x_marks_the_spot(), expected);
    }
}
