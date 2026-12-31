//! Compare a draw against the original WD1 engine on each eligible population.
//! An equal key distribution is weaker than replaying the selected positions.
use ontog::{PyRandom, Trace};
use ontog_form::choice::{compare, mass, sample};
use ontog_wd1::Bundle;
use std::{env, io};

const SEEDS: u64 = 1024;

fn main() -> io::Result<()> {
    let project = Bundle::load(env::args_os().nth(1).unwrap())?;
    let engine = project.engine()?;
    let populations = ["weighted", "contracted", "scaled", "twice", "one"];
    let ids = populations.map(|name| format!("geo/cn/{name}.vocabulary"));
    let tables = ids
        .each_ref()
        .map(|id| &project.catalog.files[id].data.rows);
    let handles = ids.each_ref().map(|id| engine.id(id).unwrap());
    let first = &tables[0][0];
    let mut freq = tables.map(|t| vec![0usize; t.len()]);
    let mut changes = [(0usize, 0usize, 0usize); 3];
    let rewrites = [(0, 1), (2, 1), (3, 4)];
    for seed in 0..SEEDS {
        let mut trials = Vec::new();
        let base = PyRandom::new(seed);
        for j in 0..tables.len() {
            let (mut old, mut new) = (base.clone(), base.clone());
            let (pair, trace) = engine.traced(handles[j], &mut old);
            let mut draw = None;
            let i = sample("occurrence", tables[j], |n| {
                assert!(draw.is_none());
                assert_eq!(n, tables[j].len());
                let index = new.below(n);
                draw = Some((n, index));
                index
            })
            .unwrap();
            assert_eq!(
                trace,
                Trace {
                    row: i,
                    children: vec![]
                }
            );
            assert_eq!(pair.as_slice(), tables[j][i]);
            assert_eq!(old.state(), new.state());
            freq[j][i] += 1;
            trials.push((pair, draw.unwrap(), old));
        }
        for (k, &(x, y)) in rewrites.iter().enumerate() {
            let (a, b) = (&trials[x], &trials[y]);
            changes[k].0 += usize::from(a.0 != b.0);
            changes[k].1 += usize::from(a.1 != b.1);
            changes[k].2 += usize::from(a.2.state() != b.2.state());
        }
    }
    for i in 0..tables.len() {
        assert!(freq[i].iter().all(|n| *n > 0));
        let (p, q) = mass("occurrence", tables[i], first).unwrap();
        println!(
            "{} | P({}) = {p}/{q} | position counts {:?}",
            populations[i], first[1], freq[i]
        );
    }
    println!("{} WD1 paired draws ({} seeds per population), bilingual output, position, 624 words and cursor all matched.", tables.len() as u64 * SEEDS, SEEDS);
    for (k, &(x, y)) in rewrites.iter().enumerate() {
        let (lhs, rhs) = (tables[x], tables[y]);
        let set = compare("set", lhs, rhs).unwrap();
        let law = compare("occurrence", lhs, rhs).unwrap();
        assert!(set.same_value && set.same_trace);
        assert_eq!(law.same_value, k != 0);
        assert!(!law.same_trace);
        let (outputs, draws, states) = changes[k];
        assert_eq!(draws, SEEDS as usize);
        if k == 1 {
            assert!(outputs > 0 && states > 0);
        }
        if k == 2 {
            assert_eq!(outputs, 0);
        }
        println!("{} -> {} | same set {} | same law {} | same trace {} | changed outputs {outputs}, (bound,index) {draws}, RNG states {states} of {SEEDS}", populations[x],populations[y],set.same_value,law.same_value,law.same_trace);
    }
    Ok(())
}
