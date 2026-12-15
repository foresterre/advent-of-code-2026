use std::cmp::Reverse;
use std::collections::{BinaryHeap, HashMap, HashSet, VecDeque};
use std::hash::Hash;
use std::iter;

pub struct Graph<T>(HashMap<T, HashSet<T>>);

impl<T: Copy + Eq + Hash> FromIterator<(T, T)> for Graph<T> {
    fn from_iter<I: IntoIterator<Item = (T, T)>>(edges: I) -> Self {
        Graph(
            edges
                .into_iter()
                .fold(HashMap::new(), |mut graph, (from, to)| {
                    graph.entry(from).or_default().insert(to);
                    graph.entry(to).or_default().insert(from);
                    graph
                }),
        )
    }
}

impl<T: Copy + Eq + Hash> Graph<T> {
    pub fn nodes(&self) -> impl Iterator<Item = T> {
        self.0.keys().copied()
    }

    pub fn neighbours(&self, node: T) -> &HashSet<T> {
        &self.0[&node]
    }

    pub fn measure_distances(&self, from: T) -> HashMap<T, usize> {
        self.walk(from)
            .map(|visit| (visit.node, visit.distance))
            .collect()
    }

    pub fn bfs(&self, from: T, to: T) -> Option<Vec<T>> {
        let mut previous = HashMap::new();

        self.walk(from)
            .inspect(|visit| {
                if let Some(before) = visit.previous {
                    previous.insert(visit.node, before);
                }
            })
            .find(|visit| visit.node == to)?;

        Some(trace(&previous, to))
    }

    fn walk(&self, from: T) -> impl Iterator<Item = Visit<T>> {
        let mut seen = HashSet::from([from]);
        let mut queue = VecDeque::from([Visit {
            node: from,
            previous: None,
            distance: 0,
        }]);

        iter::from_fn(move || {
            let visit = queue.pop_front()?;

            self.0
                .get(&visit.node)
                .into_iter()
                .flatten()
                .for_each(|&next| {
                    if seen.insert(next) {
                        queue.push_back(Visit {
                            node: next,
                            previous: Some(visit.node),
                            distance: visit.distance + 1,
                        });
                    }
                });

            Some(visit)
        })
    }
}

struct Visit<T> {
    node: T,
    previous: Option<T>,
    distance: usize,
}

pub trait Search<T: Clone + Ord + Hash> {
    fn adjacent(&self, node: &T) -> impl Iterator<Item = T>;

    fn a_star(&self, from: T, to: T, heuristic: impl Fn(&T) -> usize) -> Option<Vec<T>> {
        let mut previous = HashMap::new();
        let mut distances = HashMap::from([(from.clone(), 0)]);
        let mut queue = BinaryHeap::from([Reverse((heuristic(&from), from))]);

        iter::from_fn(|| {
            let Reverse((_, node)) = queue.pop()?;
            let distance = distances[&node] + 1;

            self.adjacent(&node).for_each(|next| {
                if distances.get(&next).is_none_or(|&known| distance < known) {
                    distances.insert(next.clone(), distance);
                    previous.insert(next.clone(), node.clone());
                    queue.push(Reverse((distance + heuristic(&next), next)));
                }
            });

            Some(node)
        })
        .find(|node| *node == to)?;

        Some(trace(&previous, to))
    }
}

impl<T: Copy + Ord + Hash> Search<T> for Graph<T> {
    fn adjacent(&self, node: &T) -> impl Iterator<Item = T> {
        self.0.get(node).into_iter().flatten().copied()
    }
}

fn trace<T: Clone + Eq + Hash>(previous: &HashMap<T, T>, to: T) -> Vec<T> {
    let mut path =
        iter::successors(Some(to), |node| previous.get(node).cloned()).collect::<Vec<_>>();
    path.reverse();
    path
}
