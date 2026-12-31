//! Compare a single hole in arbitrary finite word contexts. The left and
//! right executions always see the same input, prefix and suffix.
use super::{
    domain::Space,
    program::{Basis, Protocol},
    Map,
};

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
struct Point {
    value: usize,
    control: usize,
}

pub struct Machine {
    states: Vec<Option<Point>>, // None is absorbing rejection, outside the output alphabet.
    next: Vec<Vec<usize>>,
    prefixes: Vec<(usize, Vec<usize>)>,
    levels: Vec<Vec<usize>>,
}
pub struct Witness {
    pub input: usize,
    pub before: Vec<usize>,
    pub after: Vec<usize>,
    pub left: Option<usize>,
    pub right: Option<usize>,
}
fn classes<K: Ord>(keys: impl Iterator<Item = K>) -> Vec<usize> {
    let mut ids = Map::new();
    keys.map(|k| {
        let i = ids.len();
        *ids.entry(k).or_insert(i)
    })
    .collect()
}
pub type Adjacency = Vec<Vec<bool>>;

// The comparison result is a relation on declarations in this scope.
// Later laws consume it without changing the protocol used to derive it.
pub fn adjacency(
    space: &Space,
    protocols: &[Protocol],
    wanted: &Protocol,
    known: &mut Map<String, Adjacency>,
) -> Adjacency {
    let n = space.names.len();
    let mut stack = vec![wanted];
    let mut source = wanted;
    while let Basis::Substitution(name) = &source.by {
        if known.contains_key(name) {
            break;
        }
        source = protocols
            .iter()
            .find(|p| p.name == *name)
            .expect("checked protocol dependency");
        stack.push(source);
    }
    loop {
        let p = stack.pop().unwrap();
        let same = |a, b| match &p.by {
            Basis::Direct(by) => space.same(*by, a, b),
            Basis::Substitution(base) => known[base][a][b],
        };
        let edges: Adjacency = (0..n)
            .map(|a| (0..n).map(|b| p.allow[usize::from(same(a, b))]).collect())
            .collect();
        if stack.is_empty() {
            return edges;
        }
        let machine = Machine::build(space, &edges);
        known.insert(p.name.clone(), machine.relation());
    }
}

// Replay of a fixed word does not perform witness search.
pub fn replay(space: &Space, edges: &Adjacency, x: usize, word: &[usize]) -> Option<usize> {
    if word.windows(2).any(|w| !edges[w[0]][w[1]]) {
        return None;
    }
    Some(word.iter().fold(x, |i, &op| space.maps[op][i]))
}
impl Machine {
    pub fn build(space: &Space, allowed: &Adjacency) -> Self {
        Self::controlled(space, space.names.len(), |prev, op| {
            (prev == space.names.len() || allowed[prev][op]).then_some(op)
        })
    }

    /// Pair the data with a deterministic finite controller. None means
    /// permanent rejection. This generalizes remembering the last call.
    pub fn controlled(
        space: &Space,
        start: usize,
        step: impl Fn(usize, usize) -> Option<usize>,
    ) -> Self {
        let n = space.names.len();
        // Multi-source breadth first search gives a shortest prefix for
        // every configuration, before any behavioural quotient is taken.
        let mut states = vec![];
        let mut prefixes = vec![];
        let mut next = vec![];
        let mut ids = Map::new();
        for &x in &space.inputs {
            let start = Some(Point {
                value: x,
                control: start,
            });
            ids.insert(start, states.len());
            states.push(start);
            prefixes.push((x, vec![]));
        }
        let mut i = 0;
        while i < states.len() {
            let mut row = vec![];
            for op in 0..n {
                let dest = states[i].and_then(|s| {
                    step(s.control, op).map(|control| Point {
                        value: space.maps[op][s.value],
                        control,
                    })
                });
                row.push(*ids.entry(dest).or_insert_with(|| {
                    let (x, mut path) = prefixes[i].clone();
                    path.push(op);
                    prefixes.push((x, path));
                    states.push(dest);
                    states.len() - 1
                }));
            }
            next.push(row);
            i += 1;
        }
        // Level k tests all shared suffixes through length k. A fixed
        // point is conclusive because the resulting partition is stable.
        let outputs = classes(states.iter().map(|q| q.map(|s| &space.reading[s.value])));
        let mut levels = vec![outputs];
        loop {
            let old = levels.last().unwrap();
            let finer = classes(
                next.iter()
                    .enumerate()
                    .map(|(i, row)| (old[i], row.iter().map(|&j| old[j]).collect::<Vec<_>>())),
            );
            if &finer == old {
                break;
            }
            levels.push(finer);
        }
        Self {
            states,
            next,
            prefixes,
            levels,
        }
    }
    pub fn counts(&self) -> (usize, usize, usize) {
        let final_classes = self.levels.last().unwrap();
        (
            self.states.len(),
            1 + final_classes.iter().max().unwrap(),
            self.levels.len() - 1,
        )
    }
    pub fn witness(&self, a: usize, b: usize) -> Option<Witness> {
        let mut best: Option<Witness> = None;
        let last = self.levels.last().unwrap();
        for (q, row) in self.next.iter().enumerate() {
            let (mut left, mut right) = (row[a], row[b]);
            if last[left] == last[right] {
                continue;
            }
            let k = self
                .levels
                .iter()
                .position(|p| p[left] != p[right])
                .unwrap();
            let (input, before) = &self.prefixes[q];
            if best
                .as_ref()
                .is_some_and(|old| old.before.len() + old.after.len() <= before.len() + k)
            {
                continue;
            }
            let mut after = vec![];
            for level in (0..k).rev() {
                let c = &self.levels[level];
                let op = (0..row.len())
                    .find(|&t| c[self.next[left][t]] != c[self.next[right][t]])
                    .unwrap();
                after.push(op);
                left = self.next[left][op];
                right = self.next[right][op];
            }
            best = Some(Witness {
                input: *input,
                before: before.clone(),
                after,
                left: self.states[left].map(|s| s.value),
                right: self.states[right].map(|s| s.value),
            });
        }
        best
    }
    pub fn relation(&self) -> Adjacency {
        let n = self.next[0].len();
        let blocks = self.levels.last().unwrap();
        (0..n)
            .map(|i| {
                (0..n)
                    .map(|j| self.next.iter().all(|row| blocks[row[i]] == blocks[row[j]]))
                    .collect()
            })
            .collect()
    }
}
