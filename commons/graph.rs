use std::collections::hash_map::Entry;
use std::collections::{HashMap, HashSet, VecDeque};
use std::hash::Hash;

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

    pub fn distances(&self, from: T) -> HashMap<T, usize> {
        let mut distances = HashMap::from([(from, 0)]);
        let mut queue = VecDeque::from([from]);

        while let Some(node) = queue.pop_front() {
            let distance = distances[&node] + 1;

            for &next in self.neighbours(node) {
                if let Entry::Vacant(entry) = distances.entry(next) {
                    entry.insert(distance);
                    queue.push_back(next);
                }
            }
        }

        distances
    }
}
