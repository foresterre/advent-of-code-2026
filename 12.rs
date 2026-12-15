use commons::grid::Orientation::{Down, Left, Right, Up};
use commons::grid::{Grid, Orientation, Point};
use std::array;
use std::cmp::Reverse;
use std::collections::{BinaryHeap, HashMap};
use std::fmt;

fn main() {
    let input = include_str!("input/12.txt");

    println!("a: {}", a(input));
    println!("b: {}", b(input));
}

fn a(input: &str) -> impl fmt::Display {
    compute_fewest_steps(&parse(input), 8).unwrap()
}

fn b(input: &str) -> impl fmt::Display {
    todo!() as u64
}

const SIDES: [Orientation; 4] = [Up, Down, Left, Right];

type Rooms = HashMap<u8, (Grid<u8>, Grid<u8>)>;

type Distances = [[Option<usize>; 4]; 8];

fn parse(input: &str) -> Rooms {
    fn parse_diagram(diagram: &str) -> Grid<u8> {
        diagram
            .lines()
            .map(|line| line.trim().bytes().collect())
            .collect()
    }

    input
        .split("Room \"")
        .skip(1)
        .map(|room| {
            let (name, diagrams) = room.split_once("\":").unwrap();
            let (recursive, mundane) = diagrams.trim().split_once("\n\n").unwrap();
            (
                name.as_bytes()[0],
                (parse_diagram(recursive), parse_diagram(mundane)),
            )
        })
        .collect()
}

fn compute_fewest_steps(rooms: &Rooms, expansions: usize) -> Option<usize> {
    let mundane = rooms
        .iter()
        .map(|(&name, (_, mundane))| (name, measure_mundane(mundane)))
        .collect();
    let deployed = (0..expansions).fold(mundane, |deployed, _| {
        rooms
            .iter()
            .map(|(&name, (recursive, _))| (name, measure_recursive(recursive, &deployed)))
            .collect()
    });

    let (workshop, _) = &rooms[&b'T'];
    let distances = &walk(workshop, &deployed, 4 + Left as usize);

    get_outer_wall(Right, workshop.width())
        .flat_map(|position| {
            let room = &deployed[workshop.get(position).unwrap()];
            SIDES.into_iter().filter_map(move |side| {
                Some(distances.get(&(position, side))? + room[4 + Right as usize][side as usize]?)
            })
        })
        .min()
}

fn measure_mundane(mundane: &Grid<u8>) -> Distances {
    let size = mundane.width();
    let paths = mundane.connect(|&tile| tile == b'.');
    let doors = SIDES.map(|from| {
        let distances = paths.measure_distances(middle(from, size));
        SIDES.map(|to| distances.get(&middle(to, size)).copied())
    });

    array::from_fn(|from| doors[from % 4])
}

fn measure_recursive(recursive: &Grid<u8>, deployed: &HashMap<u8, Distances>) -> Distances {
    array::from_fn(|from| {
        let distances = walk(recursive, deployed, from);
        SIDES.map(|to| distances.get(&(middle(to, recursive.width()), to)).copied())
    })
}

fn walk(
    recursive: &Grid<u8>,
    deployed: &HashMap<u8, Distances>,
    from: usize,
) -> HashMap<(Point, Orientation), usize> {
    let room = |position: Point| &deployed[recursive.get(position).unwrap()];
    let (side, size) = (SIDES[from % 4], recursive.width());
    let starts = if from < 4 {
        vec![middle(side, size)]
    } else {
        get_outer_wall(side, size).collect()
    };

    let mut queue = starts
        .into_iter()
        .flat_map(|position| {
            SIDES.into_iter().filter_map(move |to| {
                Some(Reverse((room(position)[from][to as usize]?, position, to)))
            })
        })
        .collect::<BinaryHeap<_>>();

    let mut dists = HashMap::new();

    while let Some(Reverse((distance, position, side))) = queue.pop() {
        if dists.contains_key(&(position, side)) {
            continue;
        }
        dists.insert((position, side), distance);

        if recursive.get(position + side).is_some() {
            queue.push(Reverse((distance + 1, position + side, -side)));
        }
        for to in SIDES {
            if let Some(steps) = room(position)[side as usize][to as usize] {
                queue.push(Reverse((distance + steps, position, to)));
            }
        }
    }

    dists
}

fn get_outer_wall(side: Orientation, size: usize) -> impl Iterator<Item = Point> {
    let end = size as isize - 1;

    (0..size as isize).map(move |i| match side {
        Up => Point { x: i, y: 0 },
        Down => Point { x: i, y: end },
        Left => Point { x: 0, y: i },
        Right => Point { x: end, y: i },
    })
}

fn middle(side: Orientation, size: usize) -> Point {
    get_outer_wall(side, size).nth(size / 2).unwrap()
}

#[cfg(test)]
mod tests {
    use super::*;
    use yare::parameterized;

    const EXAMPLE: &str = r#"Room "T":

92tt9
2929t
TTt2T
ttt29
99t9t

##.##
##..#
..#..
#...#
##.##


Room "t":

t9tt9
9t2tt
t9t9t
tt22t
9tt29

##.##
##..#
..#..
#..##
##.##


Room "9":

92229
ttt9t
t2ttt
t9t29
9tt9t

##.##
###.#
..#..
#.###
##.##


Room "2":

92299
222t2
222t2
9t222
29229

##.##
#..##
..#..
##..#
##.##
"#;

    #[parameterized(
        example = { EXAMPLE, "19472200" },
    )]
    fn a_example(input: &str, expected: &str) {
        assert_eq!(&a(input).to_string(), expected);
    }
}
