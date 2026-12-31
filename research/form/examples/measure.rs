//! In-process timing, Unix process high-water RSS. One requested phase per process.
use ontog_form::{
    schema::Schema,
    solve::{claims, CLAIMS},
    term::parse,
};
use std::{env, fs, hint::black_box, io::Read, time::Instant};

// Linux status is sampled outside clocks. Use a fixed buffer to avoid
// allocating a String that would itself affect the heap high-water mark.
fn memory() -> (u64, u64) {
    let mut bytes = [0; 16384];
    let n = fs::File::open("/proc/self/status")
        .unwrap()
        .read(&mut bytes)
        .unwrap();
    let raw = std::str::from_utf8(&bytes[..n]).unwrap();
    let kib = |name: &str| {
        let line = raw.lines().find_map(|s| s.strip_prefix(name)).unwrap();
        let mut fields = line.split_whitespace();
        let value = fields.next().unwrap().parse().unwrap();
        assert_eq!(fields.next(), Some("kB"));
        value
    };
    (kib("VmRSS:"), kib("VmHWM:"))
}

fn report(ns: u64, calls: usize, before: (u64, u64), held: (u64, u64)) {
    eprintln!(
        "{ns} {calls} {} {} {} {}",
        before.0, before.1, held.0, held.1
    );
}

fn warm<T>(mut operation: impl FnMut() -> T) -> T {
    let mut times = [0u64; 1001];
    // Take memory readings around the first result. Subsequent repetitions
    // would otherwise reflect allocator reuse or fragmentation.
    let before = memory();
    let first = black_box(operation());
    let held = memory();
    drop(first);
    let mut elapsed = 0;
    for i in 0..times.len() {
        let start = Instant::now();
        let output = black_box(operation());
        times[i] = start.elapsed().as_nanos() as u64;
        elapsed += times[i];
        if elapsed >= 2_000_000 || i + 1 == times.len() {
            times[..=i].sort_unstable();
            let mid = (times[i / 2] + times[(i + 1) / 2]) / 2;
            report(mid, i + 1, before, held);
            return output;
        }
        // Destructors stay outside the next interval. Only one result lives at a time.
    }
    unreachable!()
}

fn dyck(n: usize) -> Vec<String> {
    let mut all = vec![vec![String::new()]];
    for size in 1..=n {
        let mut row = vec![];
        for i in 0..size {
            for a in &all[i] {
                for b in &all[size - 1 - i] {
                    row.push(format!("({a}){b}"))
                }
            }
        }
        all.push(row);
    }
    all.into_iter().flatten().collect()
}
fn main() {
    let phase = env::args().nth(1).unwrap();
    if phase == "setup" {
        let before = memory();
        let start = Instant::now();
        let s = black_box(Schema::builtin().unwrap());
        report(start.elapsed().as_nanos() as u64, 1, before, memory());
        drop(s);
        return;
    }
    let s = if phase == "cases" {
        Schema::load(&ontog_form::schema::PROFILE.replacen(
            "reductions.relation",
            "without-shortcuts.relation",
            1,
        ))
        .unwrap()
    } else {
        Schema::builtin().unwrap()
    };
    match phase.as_str() {
        "closed" | "parse-closed" => {
            let corpus = dyck(10);
            let k = corpus.len();
            assert_eq!(k, 23714);
            let count = if phase == "closed" {
                let terms = corpus.iter().map(|x| parse(x).unwrap()).collect::<Vec<_>>();
                drop(corpus);
                warm(|| {
                    black_box(&terms)
                        .iter()
                        .filter(|t| s.evaluate(t, &mut |_| None).unwrap())
                        .count()
                })
            } else {
                warm(|| {
                    black_box(&corpus)
                        .iter()
                        .filter(|x| s.evaluate(&parse(x).unwrap(), &mut |_| None).unwrap())
                        .count()
                })
            };
            println!("inputs={k} marked={count}");
        }
        "select" => {
            let t = parse("((a)(c))").unwrap();
            let selected = warm(|| {
                s.select(black_box(&t))
                    .collect::<Result<Vec<_>, _>>()
                    .unwrap()
            });
            assert_eq!(selected, ["ningbo"]);
        }
        "ticket" | "membership" => {
            let a = vec!["hangzhou", "hangzhou", "ningbo"].repeat(30000);
            let b = vec!["hangzhou", "ningbo"].repeat(30000);
            let c = warm(|| s.observe(&phase, black_box(&a), black_box(&b)).unwrap());
            assert_eq!(c.same_value, phase == "membership");
        }
        "early" => {
            let x = parse("()abcdefghijklmnopqrstuvwxyz").unwrap();
            let value = warm(|| {
                s.evaluate(black_box(&x), &mut |_| panic!("forced"))
                    .unwrap()
            });
            assert!(value);
        }
        "false" => {
            let goals = vec![(
                "failed".to_string(),
                parse("a").unwrap(),
                parse("ab").unwrap(),
            )];
            let msg = warm(|| s.prove(black_box(&goals)).unwrap_err());
            assert!(msg.contains("counterexample"));
        }
        phase => {
            let goals = match phase {
                "all" | "cases" => claims(CLAIMS).unwrap(),
                "arith" => claims(CLAIMS).unwrap().into_iter().take(3).collect(),
                "c9" => claims(CLAIMS)
                    .unwrap()
                    .into_iter()
                    .filter(|(l, _, _)| l.starts_with("c9-"))
                    .collect(),
                "inactive" => vec![(
                    "requested".into(),
                    parse("()abcdefghijklmnopqrstuvwxyz").unwrap(),
                    parse("()").unwrap(),
                )],
                _ => {
                    let k = phase.strip_prefix("pairs").unwrap().parse::<u8>().unwrap();
                    let items = (0..k)
                        .map(|i| format!("({}{})", (b'a' + i) as char, (b'a' + i + k) as char))
                        .collect::<Vec<_>>();
                    let l = items.join("");
                    let r = items.into_iter().rev().collect::<String>();
                    vec![("requested".into(), parse(&l).unwrap(), parse(&r).unwrap())]
                }
            };
            assert!(!goals.is_empty());
            let cert = warm(|| s.prove(black_box(&goals)).unwrap());
            println!(
                "goals={} splits={} hits={} bytes={}",
                cert.stats.goals,
                cert.stats.splits,
                cert.stats.hits,
                cert.db.len()
            );
            if phase == "all" {
                assert_eq!(cert.db, fs::read_to_string("proofs/form.mm").unwrap())
            }
        }
    }
}
