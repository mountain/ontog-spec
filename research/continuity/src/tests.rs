use super::*;
use fixtures::{Row, Snapshot};
use solve::At::*;

#[test]
fn agreement_of_marginals_does_not_imply_agreement_of_composite() {
    let t = ontog_form::tables::load(PROFILE).unwrap();
    let s = Schema::read(&t).unwrap();
    let data = fixtures::inputs().unwrap();
    for (route, n, base) in [("cities", 9, 7), ("divisors", 24, 0), ("forms", 3, 1)] {
        let free = solve(&s, &data, [route, "free", "carry", "none"]).unwrap();
        let reuse = solve(&s, &data, [route, "reuse", "carry", "none"]).unwrap();
        let alt = solve(&s, &data, [route, "alternate", "carry", "none"]).unwrap();
        assert_eq!(free.total(), Ok(4));
        assert_eq!(free.stats(End), (base, 2 * n - base));
        assert_eq!(reuse.maps(Middle), alt.maps(Middle));
        assert_eq!(free.maps(Middle), reuse.maps(Middle));
        // Reconstruct each second local map from its invertible prefix.
        let last = |a: &solve::Answer| {
            a.states
                .keys()
                .map(|k| {
                    let mut result = vec![0; n];
                    for (i, &j) in k.middle.as_ref().unwrap().iter().enumerate() {
                        result[j] = k.origin[i]
                    }
                    result
                })
                .collect::<Set<_>>()
        };
        assert_eq!(last(&reuse), last(&alt));
        assert_eq!(last(&reuse), last(&free));
        for a in [&reuse, &alt] {
            assert_eq!(a.total(), Ok(2));
            assert_eq!(a.stats(Middle).0, base);
            assert_eq!(a.stats(End), (n, n));
        }
        let x = reuse.states.keys().next().unwrap();
        let y = alt.states.keys().next().unwrap();
        assert_eq!(
            x.origin
                .iter()
                .zip(&y.origin)
                .filter(|(a, b)| a == b)
                .count(),
            base
        );
    }
}

#[test]
fn probe_constrains_the_machine_without_identifying_an_item() {
    let t = ontog_form::tables::load(PROFILE).unwrap();
    let s = Schema::read(&t).unwrap();
    let d = fixtures::inputs().unwrap();
    let run = |policy, bridge, log| solve(&s, &d, ["divisors", policy, bridge, log]).unwrap();
    let restored = run("free", "carry", "restored");
    let reversed = run("free", "carry", "reversed");
    assert_eq!(
        restored.edges(End),
        run("reuse", "carry", "none").edges(End)
    );
    assert_eq!(
        reversed.edges(End),
        run("alternate", "carry", "none").edges(End)
    );
    assert_eq!(restored.edges(Middle), reversed.edges(Middle));
    let witnessed = run("free", "carry", "witnessed");
    assert_eq!(witnessed.total(), Ok(1));
    assert_eq!(witnessed.states.values().next().unwrap().example, "B+ B+");
    for (i, r) in d["codes"].iter().enumerate() {
        let x = r.label.parse::<usize>().unwrap();
        let y = if x % 5 == 0 { x / 5 } else { x * 5 };
        let j = d["codes"]
            .iter()
            .position(|r| r.label == y.to_string())
            .unwrap();
        assert_eq!(witnessed.edges(Middle)[i][j], 1);
        assert_eq!(witnessed.edges(End)[i][i], 1);
        assert_eq!(reversed.edges(End)[i][j], 2);
    }
    let mixed = run("free", "open", "witnessed");
    assert_eq!(mixed.total(), Ok(4));
    assert_eq!(mixed.stats(End), (0, 24));
    assert_eq!(mixed.stats(Origin), (24, 24));
    let conflict = run("reuse", "carry", "reversed");
    assert_eq!(conflict.total(), Ok(0));
    let text = report(PROFILE, "links", Some("divisors-reuse-carry-reversed")).unwrap();
    assert_eq!(
        text.lines()
            .skip(1)
            .filter(|r| r.ends_with("\tconflict"))
            .count(),
        3 * 24 * 24
    );
}

#[test]
fn the_same_operations_support_opposite_entity_claims() {
    let t = ontog_form::tables::load(PROFILE).unwrap();
    let s = Schema::read(&t).unwrap();
    let d = fixtures::inputs().unwrap();
    for route in ["cities", "divisors", "forms"] {
        let run = |bridge| solve(&s, &d, [route, "reuse", bridge, "none"]).unwrap();
        let carry = run("carry");
        let open = run("open");
        let replace = run("replace");
        let n = carry.n;
        assert_eq!(carry.edges(Origin), replace.edges(Origin));
        assert_eq!(open.maps(Origin), carry.maps(Origin));
        assert_eq!(open.total(), Ok(8));
        assert_eq!(open.stats(End), (0, n));
        assert_eq!(carry.stats(End), (n, n));
        assert_eq!(replace.stats(End), (0, 0));
        assert_eq!(replace.total(), Ok(2));
        for (k, ev) in &open.states {
            if k.middle.is_none() {
                assert!(!k.alive);
                assert_eq!(ev.count, 2);
            }
        }
    }
}

#[test]
fn no_permanent_row_key_or_order_is_required() {
    let t = ontog_form::tables::load(PROFILE).unwrap();
    let mut s = Schema::read(&t).unwrap();
    let mut d = fixtures::inputs().unwrap();
    for route in ["cities", "divisors", "forms"] {
        let q = [route, "alternate", "carry", "none"];
        let base = solve(&s, &d, q).unwrap().edges(End);
        let n = base.len();
        let names = ["early", "in-between", "late"];
        for (i, source) in s.routes[route].iter().enumerate() {
            let mut snap = d[source].clone();
            // Permute storage order, preserving observable rank within each tie.
            snap.rotate_left((i + 1) % n);
            for r in &mut snap {
                r.label = "redacted".into()
            }
            d.insert(names[i], snap);
        }
        s.routes.insert(route, names.to_vec());
        let changed = solve(&s, &d, q).unwrap().edges(End);
        for i in 0..n {
            for j in 0..n {
                assert_eq!(changed[i][j], base[(i + 1) % n][(j + 3) % n])
            }
        }
    }
}

#[test]
fn a_rule_can_hide_the_answer_even_without_record_locators() {
    // Positive leakage control: supply a lookup table on the unique role
    // names. Replacing that table changes the outcome without new evidence.
    for (to, expected) in [
        (["a", "b", "c"], vec![0, 1, 2]),
        (["b", "c", "a"], vec![1, 2, 0]),
    ] {
        let mut text = PROFILE.replace(
            "    change-indication\n    role\n    same\n",
            "    change-indication\n    role\n    key-table\n",
        );
        let marker = "    invert\n    0\n    1\n";
        let mut rows = String::new();
        for (from, dest) in ["a", "b", "c"].into_iter().zip(to) {
            writeln!(rows, "    key-table\n    {from}\n    {dest}\n").unwrap();
        }
        text = text.replacen(marker, &format!("{rows}{marker}"), 1);
        let t = ontog_form::tables::load(&text).unwrap();
        let mut s = Schema::read(&t).unwrap();
        let d = fixtures::inputs().unwrap();
        s.routes.insert("forms", vec!["initial", "exchanged"]);
        s.machines
            .get_mut("free")
            .unwrap()
            .get_mut("start")
            .unwrap()
            .remove("B");
        let a = solve(&s, &d, ["forms", "free", "carry", "none"]).unwrap();
        assert_eq!(a.total(), Ok(1));
        assert_eq!(a.states.keys().next().unwrap().origin, expected);
    }
}

#[test]
fn arbitrary_length_uses_aggregated_counts_and_reports_overflow() {
    let t = ontog_form::tables::load(PROFILE).unwrap();
    let mut s = Schema::read(&t).unwrap();
    let d = fixtures::inputs().unwrap();
    s.routes.insert("divisors", vec!["codes"; 61]);
    let a = solve(&s, &d, ["divisors", "free", "carry", "none"]).unwrap();
    assert_eq!(a.total(), Ok(1u128 << 60));
    assert_eq!(a.peak, 4);
    assert_eq!(a.stats(End), (0, 48));
    assert_eq!(a.edges(End)[0][0], 1u128 << 59);
    assert_eq!(
        solve(&s, &d, ["divisors", "reuse", "carry", "none"])
            .unwrap()
            .stats(End),
        (24, 24)
    );
    s.routes.insert("divisors", vec!["codes"; 62]);
    assert_eq!(
        solve(&s, &d, ["divisors", "reuse", "carry", "none"])
            .unwrap()
            .stats(End),
        (0, 48)
    );
    s.routes.insert("divisors", vec!["codes"; 129]);
    assert_eq!(
        solve(&s, &d, ["divisors", "free", "carry", "none"])
            .err()
            .as_deref(),
        Some("count overflow")
    );
}

// O2 examples happen to use involutions with equal AB and BA endpoint
// maps. Check composition order on a noncommuting pair on two bits.
#[test]
fn two_noncommuting_changes_detect_reversed_composition() {
    let t = ontog_form::tables::load(PROFILE).unwrap();
    let mut s = Schema::read(&t).unwrap();
    let mut d = fixtures::inputs().unwrap();
    let bits: Snapshot = (0..4)
        .map(|x| Row {
            label: x.to_string(),
            fields: Map::from([
                ("left".into(), (x / 2).to_string()),
                ("right".into(), (x % 2).to_string()),
            ]),
        })
        .collect();
    d.insert("bits", bits);
    s.routes.insert("bits", vec!["bits"; 3]);
    s.actions.insert(
        "bits",
        Map::from([("A", "exchange"), ("B", "negate-first")]),
    );
    s.ports.insert(
        "exchange",
        vec![("left", "same", "right"), ("right", "same", "left")],
    );
    s.ports.insert(
        "negate-first",
        vec![("left", "invert", "left"), ("right", "same", "right")],
    );
    let a = solve(&s, &d, ["bits", "alternate", "carry", "none"]).unwrap();
    assert_eq!(a.total(), Ok(2));
    for (k, e) in a.states {
        match e.example.as_str() {
            "A+ B+" => assert_eq!(k.origin, [2, 0, 3, 1]),
            "B+ A+" => assert_eq!(k.origin, [1, 3, 0, 2]),
            _ => panic!("unexpected trace"),
        }
    }
}

#[test]
fn controllers_can_change_without_modifying_the_solver() {
    let text = PROFILE.replace(
        "    reuse\n    after-a\n    A\n    after-a",
        "    reuse\n    after-a\n    B\n    after-b",
    );
    let t = ontog_form::tables::load(&text).unwrap();
    let s = Schema::read(&t).unwrap();
    let d = fixtures::inputs().unwrap();
    let a = solve(&s, &d, ["divisors", "reuse", "carry", "none"]).unwrap();
    assert_eq!(a.total(), Ok(2));
    assert_eq!(a.stats(End), (0, 48));
    let text = PROFILE.replacen("    by-five\n    invert", "    unavailable\n    invert", 1);
    assert!(report(&text, "traces", Some("divisors-free-carry")).is_err());
    assert!(report(&text, "traces", Some("cities-free-carry")).is_ok());
}

#[test]
fn malformed_profiles_are_not_counterexamples() {
    for (from, to) in [
        ("    by-five\n    invert", "    id\n    invert"),
        ("    invert\n    by-five", "    mystery\n    by-five"),
        (
            "    cities\n    A\n    stable-sort",
            "    cities\n    A\n    missing",
        ),
        ("    stable-sort\n    front\n    same\n    front\n", ""),
        (
            "    witnessed\n    by-five\n    1",
            "    witnessed\n    by-five\n    9",
        ),
        ("    free\n    start\n    B", "    free\n    start\n    A"),
        ("    open\n    replace", "    open\n    magic"),
    ] {
        let text = PROFILE.replacen(from, to, 1);
        assert_ne!(text, PROFILE);
        assert!(report(&text, "cases", None).is_err(), "{from}");
    }
}

// Countermodel outside the carry/replace fragment. The device computes
// outputs as before. All material carriers survive, but any carrier may
// receive any output. Even a *known* operation log has no power to tell
// which carrier came out where in the absence of a coupling premise.
#[test]
fn conservation_of_the_batch_alone_does_not_fix_the_carriers() {
    let t = ontog_form::tables::load(PROFILE).unwrap();
    let s = Schema::read(&t).unwrap();
    let d = fixtures::inputs().unwrap();
    for route in ["cities", "divisors", "forms"] {
        let a = solve(&s, &d, [route, "reuse", "carry", "none"]).unwrap();
        let original = a
            .states
            .iter()
            .find(|(_, e)| e.example == "A+ A+")
            .unwrap()
            .0;
        let n = a.n;
        let mut possible = Set::new();
        let mut common = None::<Set<_>>;
        // n cyclic redistributions suffice as witnesses for all n² links.
        for offset in 0..n {
            let mut outputs = vec![None; n];
            let mut links = Set::new();
            for (old, &new) in original.origin.iter().enumerate() {
                let carrier = (old + offset) % n;
                // Put the new content computed from old onto carrier c.
                outputs[new] = Some((old, carrier));
                links.insert((carrier, new));
            }
            assert_eq!(links.len(), n);
            let mut labels = Set::new();
            for (new, entry) in outputs.into_iter().enumerate() {
                let (old, carrier) = entry.unwrap();
                labels.insert(carrier);
                assert_eq!(original.origin[old], new);
            }
            assert_eq!(labels.len(), n);
            possible.extend(links.iter().copied());
            if let Some(set) = common.as_mut() {
                set.retain(|e| links.contains(e))
            } else {
                common = Some(links)
            }
        }
        assert_eq!(possible.len(), n * n);
        assert!(common.unwrap().is_empty());
    }
}

#[test]
fn two_steps_on_two_places_exhaust_all_nonempty_path_constraints() {
    let t = ontog_form::tables::load(PROFILE).unwrap();
    let mut s = Schema::read(&t).unwrap();
    let mut d = fixtures::inputs().unwrap();
    let mut strict = 0;
    // Only the two Suzhou slots. Every nonempty subset of AA,AB,BA,BB
    // can be described by the permitted successors of the first event.
    let ties = d["sorted"]
        .iter()
        .filter(|r| r.fields["english"] == "Suzhou")
        .cloned()
        .collect();
    d.insert("ties", ties);
    s.routes.insert("cities", vec!["ties"; 3]);
    for mask in 1u8..16 {
        let mut machine = Map::from([("start", Map::from([("A", "a"), ("B", "b")]))]);
        let (mut first, mut second, mut composed) = (Set::new(), Set::new(), Set::new());
        for word in 0..4 {
            if mask & (1 << word) == 0 {
                continue;
            }
            let (x, y) = (word / 2, word % 2);
            machine
                .entry(["a", "b"][x])
                .or_default()
                .insert(["A", "B"][y], "done");
            first.insert(x);
            second.insert(y);
            composed.insert(x ^ y);
        }
        s.machines.insert("custom", machine);
        let r = solve(&s, &d, ["cities", "custom", "carry", "none"]).unwrap();
        assert_eq!(r.total().unwrap(), u128::from(mask.count_ones()));
        assert_eq!(r.maps(End).len(), composed.len());
        assert_eq!(r.stats(End).0, if composed.len() == 1 { 2 } else { 0 });
        if composed.len() == 1 && (first.len() > 1 || second.len() > 1) {
            strict += 1
        }
    }
    assert_eq!(strict, 2); // Exactly {AA,BB} and {AB,BA}.
}
