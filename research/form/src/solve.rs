use crate::{
    proof::{self, P},
    schema::{sign, state, Schema},
    tables,
    term::*,
};
use std::collections::{BTreeMap, HashMap, HashSet};
pub const CLAIMS: &str = include_str!("../profile/claims.ontog");

#[derive(Debug, Default, Clone, Copy)]
pub struct Stats {
    pub goals: usize,
    pub splits: usize,
    pub hits: usize,
}
#[derive(Debug)]
pub struct Certificate {
    pub db: String,
    pub stats: Stats,
    pub public: usize,
}
type Assignment = BTreeMap<u8, bool>;

struct Search<'a> {
    s: &'a Schema,
    db: String,
    proved: HashMap<(T, T), P>,
    stats: Stats,
}
impl Search<'_> {
    fn solve(&mut self, x: &T, y: &T) -> Result<Result<P, Assignment>, String> {
        let key = (x.clone(), y.clone());
        if let Some(p) = self.proved.get(&key) {
            self.stats.hits += 1;
            return Ok(Ok(p.clone()));
        }
        self.stats.goals += 1;
        if self.stats.goals > 16384 || self.db.len() > 32_000_000 {
            return Err("certificate budget exhausted".into());
        }
        let p = if x == y {
            proof::id(x)
        } else {
            let l = self.s.simplify(x);
            let r = self.s.simplify(y);
            let (a, b) = (l.b.clone(), r.b.clone());
            let mask = a.vars() | b.vars();
            if a == b {
                l.then(r.rev())
            } else if mask == 0 {
                if state(&a).is_none() || state(&b).is_none() {
                    return Err("reduction left a nonprimitive closed term".into());
                }
                return Ok(Err(BTreeMap::new()));
            } else {
                let z = variables(mask).next().unwrap();
                self.stats.splits += 1;
                let mut cases = [None, None];
                for &value in &self.s.order {
                    let c = sign(value);
                    match self.solve(&replace(&a, z, &c), &replace(&b, z, &c))? {
                        Err(mut witness) => {
                            witness.insert(z, value == 1);
                            return Ok(Err(witness));
                        }
                        Ok(child) => {
                            let g = if value == 1 { n(&v(z)) } else { v(z) };
                            cases[value] = Some(
                                proof::guard(&a, z, value == 1)
                                    .then(child.right(&g))
                                    .then(proof::guard(&b, z, value == 1).rev()),
                            );
                        }
                    }
                }
                let split = proof::rule(
                    "cases",
                    &[&a, &b, &v(z)],
                    &[cases[0].as_ref().unwrap(), cases[1].as_ref().unwrap()],
                    a.clone(),
                    b.clone(),
                );
                l.then(split).then(r.rev())
            }
        };
        if p.steps.len() > 4_000_000 || self.db.len() + p.steps.len() > 32_000_000 {
            return Err("certificate size budget".into());
        }
        let name = format!("part-{}", self.proved.len() + 1);
        let p = p.save(&mut self.db, &name);
        self.proved.insert(key, p.clone());
        Ok(Ok(p))
    }
}

impl Schema {
    pub fn prove(&self, goals: &[(String, T, T)]) -> Result<Certificate, String> {
        if goals.is_empty() {
            return Err("no goals".into());
        }
        let mut search = Search {
            s: self,
            db: self.base.clone(),
            proved: HashMap::new(),
            stats: Stats::default(),
        };
        let mut used = self.base.split_ascii_whitespace().collect::<HashSet<_>>();
        for (name, x, y) in goals {
            if name.is_empty()
                || name.starts_with("part-")
                || !name
                    .bytes()
                    .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == b'-')
                || !used.insert(name)
            {
                return Err(format!("duplicate or unsafe label {name}"));
            }
            match search.solve(x, y)? {
                Ok(p) => {
                    p.save(&mut search.db, name);
                }
                Err(mut env) => {
                    for i in variables(x.vars() | y.vars()) {
                        env.entry(i).or_insert(false);
                    }
                    let lhs = self.evaluate(x, &mut |i| env.get(&i).copied())?;
                    let rhs = self.evaluate(y, &mut |i| env.get(&i).copied())?;
                    if lhs == rhs {
                        return Err("invalid counterexample".into());
                    }
                    let bindings = env
                        .iter()
                        .map(|(&i, &b)| format!("{}={}", i as char, self.label(b)))
                        .collect::<Vec<_>>()
                        .join(" ");
                    return Err(format!(
                        "{name} counterexample [{bindings}] {} != {}",
                        self.label(lhs),
                        self.label(rhs)
                    ));
                }
            }
        }
        Ok(Certificate {
            db: search.db,
            stats: search.stats,
            public: goals.len(),
        })
    }
}
pub fn claims(input: &str) -> Result<Vec<(String, T, T)>, String> {
    tables::load(input)?
        .rows("claims.relation", ["claim", "left", "right"])?
        .into_iter()
        .map(|[name, l, r]| Ok((name.to_owned(), parse(l)?, parse(r)?)))
        .collect()
}
