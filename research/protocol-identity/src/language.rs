//! A partial deterministic controller. State 0 starts, all live states
//! accept, a missing edge rejects permanently. No domain values live here.
use super::{Map, Result};
use ontog_transformation::{
    context::{Adjacency, Machine},
    domain::Space,
};

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Op {
    Both,
    Either,
    Then,
}

#[derive(Debug)]
pub struct Language(Vec<Vec<Option<usize>>>);

impl Language {
    pub fn local(edges: &Adjacency) -> Self {
        let start = (1..=edges.len()).map(Some).collect();
        let rest = edges.iter().map(|row| {
            row.iter()
                .enumerate()
                .map(|(a, &ok)| ok.then_some(a + 1))
                .collect()
        });
        Self(std::iter::once(start).chain(rest).collect())
    }
    fn size(&self) -> usize {
        self.0[0].len()
    }
    fn step(&self, state: Option<usize>, a: usize) -> Option<usize> {
        self.0[state?][a]
    }
    pub fn accepts(&self, word: &[usize]) -> bool {
        word.iter().try_fold(0, |i, &a| self.0[i][a]).is_some()
    }
    pub fn pairs(&self) -> Adjacency {
        (0..self.size())
            .map(|a| (0..self.size()).map(|b| self.accepts(&[a, b])).collect())
            .collect()
    }
    pub fn substitutions(&self, s: &Space) -> Adjacency {
        Machine::controlled(s, 0, |q, a| self.0[q][a]).relation()
    }
    // All generated languages contain every factor of every accepted word.
    // In particular if a suffix can run on the right, so can any shorter
    // suffix. Hence the latest legal cut suffices for concatenation.
    pub fn combine(&self, op: Op, rhs: &Self) -> Result<Self> {
        if self.size() != rhs.size() {
            return Err("incompatible menus".into());
        }
        let root = (Some(0), Some(0));
        let mut queue = vec![root];
        let mut ids = Map::from([(root, 0)]);
        let mut graph = vec![];
        while graph.len() < queue.len() {
            let (p, q) = queue[graph.len()];
            let mut row = Vec::with_capacity(self.size());
            for a in 0..self.size() {
                let left = self.step(p, a);
                let right = match op {
                    Op::Then if left.is_some() => Some(0),
                    _ => rhs.step(q, a),
                };
                let next = (left, right);
                let ok = match op {
                    Op::Both => left.is_some() && right.is_some(),
                    Op::Either | Op::Then => left.is_some() || right.is_some(),
                };
                row.push(ok.then(|| {
                    *ids.entry(next).or_insert_with(|| {
                        let id = queue.len();
                        queue.push(next);
                        id
                    })
                }));
            }
            if queue.len() > 65_536 {
                return Err("controller budget exhausted".into());
            }
            graph.push(row);
        }
        Ok(Self(graph))
    }

    /// Visit each reachable pair once, store backlinks rather than words.
    /// Encountering a missing edge on just one side ends a shortest witness.
    pub fn witness(&self, rhs: &Self) -> Result<Option<Vec<usize>>> {
        if self.size() != rhs.size() {
            return Err("incompatible menus".into());
        }
        let mut queue = vec![(0, 0)];
        let mut seen = super::Set::from([(0, 0)]);
        let mut back = vec![(0, 0)];
        let mut i = 0;
        while i < queue.len() {
            let (p, q) = queue[i];
            for a in 0..self.size() {
                match (self.0[p][a], rhs.0[q][a]) {
                    (None, None) => (),
                    (Some(l), Some(r)) => {
                        if seen.insert((l, r)) {
                            if queue.len() >= 1_000_000 {
                                return Err("comparison budget exhausted".into());
                            }
                            queue.push((l, r));
                            back.push((i, a));
                        }
                    }
                    _ => {
                        let mut word = vec![a];
                        while i > 0 {
                            word.push(back[i].1);
                            i = back[i].0;
                        }
                        word.reverse();
                        return Ok(Some(word));
                    }
                }
            }
            i += 1;
        }
        Ok(None)
    }
}
