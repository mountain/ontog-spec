//! Finite snapshot matching. Window positions address records. An edge says
//! two occurrences may have the same origin. No preference or RNG is used.
use super::Result;
use std::collections::HashMap;

#[derive(Clone)]
pub struct Model {
    allowed: Vec<u32>, // one column mask per source row
    required: Vec<bool>,
}

#[derive(PartialEq, Eq, Debug, Clone, Copy)]
pub enum Status {
    Conflict,
    Impossible,
    Possible,
    Forced,
}
impl Status {
    pub fn label(self) -> &'static str {
        match self {
            Self::Conflict => "conflict",
            Self::Impossible => "impossible",
            Self::Possible => "contingent",
            Self::Forced => "forced",
        }
    }
}

#[derive(Debug)]
pub struct Analysis {
    pub total: u128,
    pub forced: usize,
    pub possible: usize,
    pub edges: Vec<(usize, usize, u128, Status)>,
}

// Identical column neighbourhoods can share a branch, but each labelled
// column retains its multiplicity. Never treat identical readings as one row.
struct Counter {
    rows: Vec<(u32, bool)>,
    columns: Vec<u32>,
    live: Vec<u32>,
    memo: HashMap<(usize, u32), u128>,
}
impl Counter {
    fn count(&mut self, i: usize, free: u32) -> Result<u128> {
        if i == self.rows.len() {
            return Ok(1);
        }
        let free = free & self.live[i];
        if let Some(&n) = self.memo.get(&(i, free)) {
            return Ok(n);
        }
        if self.memo.len() >= 200_000 {
            return Err("counting budget exhausted".into());
        }
        let (mask, required) = self.rows[i];
        let mut total = if required {
            0
        } else {
            self.count(i + 1, free)?
        };
        let mut eligible = mask & free;
        while eligible != 0 {
            let j = eligible.trailing_zeros() as usize;
            let same = self.columns[j] & eligible;
            eligible &= !same;
            let ways = self.count(i + 1, free & !(1 << j))?;
            total += u128::from(same.count_ones()) * ways;
        }
        self.memo.insert((i, free), total);
        Ok(total)
    }
}
impl Model {
    // O1 uses two snapshots of the same size. Closed coverage asks for
    // perfect matchings. With open coverage, matching nothing is allowed.
    pub fn new(allowed: Vec<u32>, closed: bool) -> Result<Self> {
        let n = allowed.len();
        if n > 24 || allowed.iter().any(|m| m >> n != 0) {
            return Err("expected a square graph of order at most 24".into());
        }
        Ok(Self {
            allowed,
            required: vec![closed; n],
        })
    }
    pub fn pin(&mut self, i: usize, j: usize) {
        // Conjoin the evidence. A contradicted link must stay impossible.
        self.allowed[i] &= 1 << j;
        self.required[i] = true;
        for (k, m) in self.allowed.iter_mut().enumerate() {
            if k != i {
                *m &= !(1 << j)
            }
        }
    }
    pub fn count(&self) -> Result<u128> {
        let n = self.allowed.len();
        let mut rows = self
            .allowed
            .iter()
            .copied()
            .zip(self.required.iter().copied())
            .collect::<Vec<_>>();
        rows.sort_unstable_by_key(|&(m, b)| (!b, m.count_ones(), m));
        let mut columns = vec![0u32; n];
        for (j, group) in columns.iter_mut().enumerate() {
            for k in 0..n {
                if rows.iter().all(|&(m, _)| ((m >> j) ^ (m >> k)) & 1 == 0) {
                    *group |= 1 << k
                }
            }
        }
        let mut live = vec![0; n + 1];
        for i in (0..n).rev() {
            live[i] = live[i + 1] | rows[i].0
        }
        // Even the number of all partial bijections of order 24 fits in u128.
        Counter {
            rows,
            columns,
            live,
            memo: HashMap::new(),
        }
        .count(0, (1 << n) - 1)
    }
    pub fn analyze(&self) -> Result<Analysis> {
        let total = self.count()?;
        let mut result = Analysis {
            total,
            forced: 0,
            possible: 0,
            edges: vec![],
        };
        for (i, m) in self.allowed.iter().enumerate() {
            for j in 0..self.allowed.len() {
                let yes = if total == 0 || m & (1 << j) == 0 {
                    0
                } else {
                    let mut branch = self.clone();
                    branch.pin(i, j);
                    branch.count()?
                };
                let status = if total == 0 {
                    Status::Conflict
                } else if yes == 0 {
                    Status::Impossible
                } else if yes == total {
                    Status::Forced
                } else {
                    Status::Possible
                };
                result.forced += usize::from(status == Status::Forced);
                result.possible += usize::from(yes > 0);
                result.edges.push((i, j, yes, status));
            }
        }
        Ok(result)
    }
}
