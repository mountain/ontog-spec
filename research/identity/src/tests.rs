use super::*;
use links::{Analysis, Status::*};

fn edge(r: &Analysis, i: usize, j: usize) -> links::Status {
    r.edges
        .iter()
        .find(|(x, y, _, _)| (*x, *y) == (i, j))
        .unwrap()
        .3
}

#[test]
fn matching_numbers_do_not_reveal_which_origin_was_claimed() {
    let p = fixtures::cities().unwrap();
    let run = |keys: &[&str], closed: bool, anchors: &[(&str, &str)]| {
        candidate(&p, keys, closed, anchors)
            .unwrap()
            .analyze()
            .unwrap()
    };
    let en = &["english"][..];
    let both = &["english", "province"][..];
    let english = run(en, true, &[]);
    assert_eq!(
        (english.total, english.forced, english.possible),
        (2, 7, 11)
    );
    assert_eq!(edge(&english, 4, 4), Possible);
    assert_eq!(edge(&english, 4, 1), Possible);
    let normal = run(en, true, &[("t0-5", "t1-5")]);
    let crossed = run(en, true, &[("t0-5", "t1-2")]);
    assert_eq!((normal.total, crossed.total), (1, 1));
    assert_eq!(edge(&normal, 4, 4), Forced);
    assert_eq!(edge(&crossed, 4, 4), Impossible);
    assert_eq!(edge(&crossed, 4, 1), Forced);
    let qualified = run(both, true, &[]);
    assert_eq!(normal.edges, qualified.edges);
    let contradiction = run(both, true, &[("t0-5", "t1-2")]);
    assert_eq!(contradiction.total, 0);
    assert!(contradiction.edges.iter().all(|e| e.3 == Conflict));
    let open = run(both, false, &[]);
    assert_eq!((open.total, open.forced, open.possible), (512, 0, 9));
    assert_eq!(run(en, false, &[]).total, 896);
    let link = run(both, false, &[("t0-5", "t1-5")]);
    assert_eq!((link.total, link.forced), (256, 1));
    // Changing a supplied premise, then removing it, never mutates a snapshot.
    assert_eq!(run(en, true, &[]).edges, english.edges);
}

#[test]
fn provenance_is_local_and_order_independent() {
    let mut p = fixtures::cities().unwrap();
    let test = |p: &Pair| {
        candidate(p, &["province", "english"], true, &[])
            .unwrap()
            .analyze()
            .unwrap()
    };
    for key in ["locator", "city", "id", "target", "matched-to"] {
        assert!(candidate(&p, &[key], true, &[]).is_err());
    }
    assert!(candidate(&p, &[], true, &[("t0-1", "t0-2")]).is_err());
    p.1.rotate_left(3);
    p.0.reverse();
    let a = test(&p);
    assert_eq!(a.total, 1);
    for (i, j, _, state) in &a.edges {
        if *state == Forced {
            let idx = |r: &Record| r.locator[3..].parse::<usize>().unwrap();
            assert_eq!(idx(&p.0[*i]) + idx(&p.1[*j]), 10);
        }
    }
    for r in p.1.iter_mut() {
        r.locator.push_str("-renumbered")
    }
    assert_eq!(a.edges, test(&p).edges);
    assert_eq!(
        candidate(&p, &["province", "english"], false, &[])
            .unwrap()
            .count()
            .unwrap(),
        512
    );
    p.1[1].locator = p.1[0].locator.clone();
    assert!(candidate(&p, &[], true, &[]).is_err());
}

#[test]
fn value_decoding_and_occurrence_continuity_have_separate_premises() {
    let p = fixtures::divisors().unwrap();
    let three = ["by-two", "by-three", "by-five"];
    let six = [
        "by-two", "by-four", "by-eight", "by-three", "by-nine", "by-five",
    ];
    let run = |keys: &[&str], closed| candidate(&p, keys, closed, &[]).unwrap().analyze().unwrap();
    let r = run(&three, true);
    assert_eq!((r.total, r.forced, r.possible), (74_649_600, 2, 100));
    assert_eq!(
        r.edges
            .iter()
            .filter(|e| e.3 == Forced)
            .map(|e| p.0[e.0].features["value"].as_str())
            .collect::<Vec<_>>(),
        ["1", "5"]
    );
    let full = run(&six, true);
    assert_eq!(full.edges, run(&["value"], true).edges);
    assert_eq!((full.total, full.forced), (1, 24));
    let open = run(&six, false);
    assert_eq!((open.total, open.forced, open.possible), (1 << 24, 0, 24));
    assert_eq!(
        candidate(&p, &[], true, &[]).unwrap().count().unwrap(),
        (1..=24).product::<u128>()
    );
    // Thresholds describe only the admitted domain.
    let sees = |d: u32| [2, 4, 8, 3, 9, 5].map(|k| d % k == 0);
    assert_eq!(sees(8), sees(16));
    assert_eq!(360 % 8, 0);
    assert_ne!(360 % 16, 0);
}

#[test]
fn a_role_and_its_extension_follow_different_histories() {
    let p = fixtures::forms().unwrap();
    let get = |keys: &[&str]| candidate(&p, keys, true, &[]).unwrap().analyze().unwrap();
    let role = get(&["role"]);
    let region = get(&["extension"]);
    assert_eq!((role.total, region.total), (1, 1));
    assert_eq!(edge(&role, 1, 1), Forced);
    assert_eq!(edge(&region, 1, 2), Forced);
    assert_eq!(edge(&region, 1, 1), Impossible);
    assert_eq!(get(&["role", "extension"]).total, 0);
    let s = Schema::builtin().unwrap();
    assert_eq!(
        fixtures::extension(&s, "b").unwrap(),
        fixtures::extension(&s, "(c)").unwrap()
    );
    assert_ne!(parse("b"), parse("(c)"));
    let other = Schema::load(&fixtures::second_profile().unwrap()).unwrap();
    assert_ne!(
        fixtures::extension(&s, "b").unwrap(),
        fixtures::extension(&other, "b").unwrap()
    );
    let out = evaluate(PROFILE).unwrap().expressions;
    assert!(out.contains("same-slot\tfalse\ttrue\ttrue\ttrue"));
    assert!(out.contains("local-agreement\tfalse\tfalse\ttrue\tfalse"));
    assert!(out.contains("iteration\tfalse\tfalse\ttrue\ttrue"));
}

#[test]
fn global_constraints_matter_even_without_singleton_rows() {
    // Two rows exhaust AB. The third is forced to take C.
    let m = Model::new(vec![3, 3, 6, 28, 28], true)
        .unwrap()
        .analyze()
        .unwrap();
    assert_eq!((m.total, m.forced), (4, 1));
    assert_eq!(edge(&m, 2, 2), Forced);
    assert_eq!(edge(&m, 2, 1), Impossible);
    assert_eq!(edge(&m, 0, 1), Possible);
    let bad = Model::new(vec![3, 3, 3, 28, 28], true)
        .unwrap()
        .analyze()
        .unwrap();
    assert!(bad.edges.iter().all(|e| e.3 == Conflict));
    let mut pinned = Model::new(vec![3, 3], false).unwrap();
    pinned.pin(0, 0);
    pinned.pin(0, 1);
    assert_eq!(pinned.count().unwrap(), 0);
    assert!(Model::new(vec![1; 25], true).is_err());
}

// Direct enumeration of all partial injections, independently of the
// grouped counter. Check every edge in every labelled graph of order 1..3.
#[test]
fn compare_every_edge_to_explicit_histories() {
    for n in 1..=3 {
        let words = (n + 1usize).pow(n as u32);
        for mask in 0u32..1 << (n * n) {
            let rows = (0..n)
                .map(|i| (mask >> (i * n)) & ((1 << n) - 1))
                .collect::<Vec<_>>();
            for complete in [false, true] {
                let r = Model::new(rows.clone(), complete)
                    .unwrap()
                    .analyze()
                    .unwrap();
                let mut frequency = vec![vec![0u128; n]; n];
                let mut total = 0;
                'path: for mut code in 0..words {
                    let mut used = Set::new();
                    let mut links = vec![];
                    for (i, options) in rows.iter().enumerate() {
                        let j = code % (n + 1);
                        code /= n + 1;
                        if j == n && !complete {
                            continue;
                        }
                        if j == n || !used.insert(j) || options & (1 << j) == 0 {
                            continue 'path;
                        }
                        links.push((i, j));
                    }
                    total += 1;
                    for (i, j) in links {
                        frequency[i][j] += 1;
                    }
                }
                assert_eq!(r.total, total);
                for (i, j, k, _) in r.edges {
                    assert_eq!(frequency[i][j], k)
                }
            }
        }
    }
}

#[test]
fn key_collision_and_key_drift_are_independent() {
    // Enumerate equivalence relations on four labelled positions, without
    // selecting any as the true entity partition by construction.
    let mut partitions = Set::new();
    for assignment in 0u16..256 {
        let f = |i| (assignment >> (2 * i)) & 3u16;
        let mut relation = 0u16;
        for x in 0..4 {
            for y in 0..4 {
                if f(x) == f(y) {
                    relation |= 1 << (4 * x + y);
                }
            }
        }
        partitions.insert(relation);
    }
    assert_eq!(partitions.len(), 15);
    let subset = |x: u16, y: u16| x & !y == 0;
    let mut cases = [0; 4];
    for &observed in &partitions {
        for &identity in &partitions {
            let stable = subset(identity, observed);
            let separating = subset(observed, identity);
            // Can a function of two observed classes answer the supplied
            // same-entity question? The true target is used only to grade.
            let related = |e: u16, i: usize, j: usize| e & (1 << (4 * i + j)) != 0;
            let factors = (0..4).all(|x| {
                (0..4).all(|y| {
                    (0..4).all(|a| {
                        (0..4).all(|b| {
                            !related(observed, x, a)
                                || !related(observed, y, b)
                                || related(identity, x, y) == related(identity, a, b)
                        })
                    })
                })
            });
            assert_eq!(factors, separating);
            cases[usize::from(stable) * 2 + usize::from(separating)] += 1;
            assert_eq!(stable && separating, identity == observed);
        }
        // With only independent positive links (already closed under
        // equivalence) and stable tests, E is bounded above and below.
        for &positive in &partitions {
            let allowed = partitions
                .iter()
                .copied()
                .filter(|&e| subset(positive, e) && subset(e, observed))
                .collect::<Vec<_>>();
            assert_eq!(allowed.is_empty(), !subset(positive, observed));
            assert_eq!(allowed.len() == 1, positive == observed);
            if !allowed.is_empty() {
                assert_eq!(allowed.iter().fold(u16::MAX, |m, x| m & x), positive);
                assert_eq!(allowed.iter().fold(0u16, |m, x| m | x), observed);
            }
        }
    }
    assert_eq!(cases, [120, 45, 45, 15]);
}

#[test]
fn schema_controls_the_premises_fail_closed_on_bad_references() {
    for (a, b) in [
        (
            "    cities-same\n    cities\n",
            "    cities-same\n    divisors\n",
        ),
        ("    by-four\n", "    locator\n"),
        ("    t1-5\n", "    t1-55\n"),
        ("    closed\n", "    magic\n"),
        ("    cities-none\n", "    cities-english\n"),
    ] {
        let changed = PROFILE.replacen(a, b, 1);
        assert_ne!(changed, PROFILE);
        assert!(evaluate(&changed).is_err());
    }
    let changed = PROFILE.replacen(
        "    cities-english-province\n    cities\n    closed",
        "    cities-english-province\n    cities\n    open",
        1,
    );
    assert!(evaluate(&changed)
        .unwrap()
        .cases
        .contains("cities-english-province\topen\tqualified\tnone\t9\t512\t0\t9"));
}

#[test]
fn a_partition_survives_reorientation_but_a_cross_time_link_need_not() {
    let pair = fixtures::divisors().unwrap();
    let keys = [
        "by-two", "by-four", "by-eight", "by-three", "by-nine", "by-five",
    ];
    let code = |r: &Record| -> u8 {
        keys.iter().enumerate().fold(0u8, |z, (i, k)| {
            z | (u8::from(r.features[*k] == "true") << i)
        })
    };
    let value = |r: &Record| r.features["value"].parse::<u32>().unwrap();
    for r in pair.0.iter().chain(&pair.1) {
        let v = code(r);
        assert_eq!(
            2u32.pow((v & 7).count_ones())
                * 3u32.pow((v & 24).count_ones())
                * 5u32.pow((v & 32).count_ones()),
            value(r)
        );
    }
    // Keep channel names and forget which side is the selected one in t1.
    // One global orientation per channel, never one choice per row.
    let mut viable = vec![];
    let mut common: Option<Set<(usize, usize)>> = None;
    for flip in 0u8..64 {
        let mut second = pair.1.clone();
        for r in &mut second {
            for (i, k) in keys.iter().enumerate() {
                if flip & (1 << i) != 0 {
                    let old = r.features[*k].parse::<bool>().unwrap();
                    r.features.insert(k.to_string(), (!old).to_string());
                }
            }
        }
        for (i, x) in second.iter().enumerate() {
            for (j, y) in second.iter().enumerate() {
                assert_eq!(code(x) == code(y), code(&pair.1[i]) == code(&pair.1[j]));
            }
        }
        let p = Pair(pair.0.clone(), second);
        let m = candidate(&p, &keys, true, &[]).unwrap();
        if m.count().unwrap() == 0 {
            continue;
        }
        let r = m.analyze().unwrap();
        assert_eq!((r.total, r.forced), (1, 24));
        viable.push(flip);
        let mut edges = Set::new();
        for (i, j, _, state) in r.edges {
            if state == Forced {
                edges.insert((i, j));
                let x = value(&p.0[i]);
                let y = value(&p.1[j]);
                assert_eq!(
                    y,
                    if flip == 0 {
                        x
                    } else if x % 5 == 0 {
                        x / 5
                    } else {
                        5 * x
                    }
                );
            }
        }
        if let Some(set) = common.as_mut() {
            set.retain(|e| edges.contains(e))
        } else {
            common = Some(edges)
        }
    }
    assert_eq!(viable, [0, 32]);
    assert!(common.unwrap().is_empty());
}
