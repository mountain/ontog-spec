use super::*;
use context::{adjacency, replay, Adjacency};
use program::{Protocol, Scope};
fn setup<'a>(
    p: &'a Program,
    area: &str,
    rule: &str,
) -> (&'a Scope, &'a Protocol, Space, Adjacency) {
    let scope = p.scopes.iter().find(|s| s.name == area).unwrap();
    let policy = p.protocols.iter().find(|s| s.name == rule).unwrap();
    let space = Space::build(p, scope).unwrap();
    let edges = adjacency(&space, &p.protocols, policy, &mut Map::new());
    (scope, policy, space, edges)
}

#[test]
fn english_name_hides_province_until_a_lookup() {
    let p = Program::read(PROFILE).unwrap();
    for (area, can) in [("city-names", true), ("city-service", false)] {
        let (_, _, s, e) = setup(&p, area, "free");
        assert_eq!(s.inputs.len(), 9);
        assert!(s.same(Compare::InitialReading, 0, 1));
        assert!(!s.same(Compare::ReachableState, 0, 1));
        assert!(s.same(Compare::ReachableState, 0, 2));
        let m = Machine::build(&s, &e);
        assert_eq!(m.relation()[0][1], can);
        if !can {
            let w = m.witness(0, 1).unwrap();
            assert!(w.before.is_empty());
            assert_eq!(actions(&s, &w.after), "capital");
            assert_eq!(s.labels[w.input], "苏州");
            assert_eq!(output(&s, w.left), "ok(Nanjing)");
            assert_eq!(output(&s, w.right), "ok(Hefei)");
            let differences = s
                .inputs
                .iter()
                .filter(|&&x| {
                    s.reading[s.maps[3][s.maps[0][x]]] != s.reading[s.maps[3][s.maps[1][x]]]
                })
                .count();
            assert_eq!(differences, 2);
        }
    }
}

#[test]
fn one_prefix_expands_the_input_domain() {
    let p = Program::read(PROFILE).unwrap();
    let (_, _, s, e) = setup(&p, "positive", "free");
    assert_eq!(s.labels.len(), 24);
    assert!(Machine::build(&s, &e).relation()[0][1]);
    let (_, _, s, e) = setup(&p, "signed", "free");
    assert_eq!(s.labels.len(), 48);
    assert!(s.same(Compare::InitialState, 0, 1));
    assert!(!s.same(Compare::ReachableState, 0, 1));
    let w = Machine::build(&s, &e).witness(0, 1).unwrap();
    assert_eq!(actions(&s, &w.before), "negate");
    assert!(w.after.is_empty());
    for &x in &s.inputs {
        let keep = replay(&s, &e, x, &[2, 0]).unwrap();
        let abs = replay(&s, &e, x, &[2, 1]).unwrap();
        assert_eq!(s.labels[keep], format!("-{}", s.labels[x]));
        assert_eq!(abs, x);
    }
    // Some policies prevent the prefix from reaching either call.
    let (_, _, s, e) = setup(&p, "signed", "reuse-observation");
    assert!(Machine::build(&s, &e).relation()[0][1]);
    assert!(!e[2][0] && !e[2][1]);
}

#[test]
fn formulas_can_be_equal_only_under_a_binding_assumption() {
    let p = Program::read(PROFILE).unwrap();
    let (_, _, s, e) = setup(&p, "indications", "free");
    assert_eq!(s.labels, ["10", "01"]);
    assert!(Machine::build(&s, &e).relation()[0][2]);
    let (_, _, s, e) = setup(&p, "valuations", "free");
    assert_eq!(s.labels.len(), 4);
    let m = Machine::build(&s, &e);
    assert!(s.same(Compare::InitialReading, 0, 2));
    assert_eq!(actions(&s, &m.witness(0, 2).unwrap().before), "copy-b-to-c");
    assert!(m.relation()[0][1]);
    assert!(!m.relation()[0][2]);
    assert_eq!(s.maps[0], s.maps[1]);
    let f = ontog_form::schema::Schema::builtin().unwrap();
    let parse = ontog_form::term::parse;
    assert!(f
        .prove(&[(
            "iteration".into(),
            parse("b").unwrap(),
            parse("bb").unwrap()
        )])
        .is_ok());
    assert!(f
        .prove(&[("local".into(), parse("b").unwrap(), parse("(c)").unwrap())])
        .err()
        .unwrap()
        .contains("counterexample"));
}

#[test]
fn nominal_reuse_and_nonvacuous_replacement() {
    let p = Program::read(PROFILE).unwrap();
    for (protocol, expect) in [
        ("reuse-name", [true, false]),
        ("change-name", [false, true]),
        ("free", [true, true]),
        ("reuse-effect", [true, true]),
        ("change-effect", [false, false]),
        ("reuse-context", [true, true]),
    ] {
        let (_, _, s, e) = setup(&p, "valuations", protocol);
        assert_eq!([e[0][0], e[0][1]], expect);
        assert_eq!(
            Machine::build(&s, &e).relation()[0][1],
            expect[0] == expect[1]
        );
    }
    let (_, _, s, e) = setup(&p, "valuations", "change-observation");
    assert!(e.iter().flatten().all(|x| !*x));
    assert!(Machine::build(&s, &e)
        .relation()
        .iter()
        .flatten()
        .all(|x| *x));
}

#[test]
fn substitution_is_an_equivalence_and_can_feed_the_next_protocol() {
    let p = Program::read(PROFILE).unwrap();
    for scope in &p.scopes {
        let s = Space::build(&p, scope).unwrap();
        let mut known = Map::new();
        for policy in p.protocols.iter().rev() {
            let e = adjacency(&s, &p.protocols, policy, &mut known);
            let m = Machine::build(&s, &e);
            let r = m.relation();
            let n = s.names.len();
            for i in 0..n {
                assert!(r[i][i]);
                for j in 0..n {
                    assert_eq!(r[i][j], r[j][i]);
                    if r[i][j] {
                        assert_eq!(r[i], r[j]);
                        assert_eq!(e[i], e[j]);
                        assert!((0..n).all(|k| e[k][i] == e[k][j]));
                    }
                    if policy.name.ends_with("-context") {
                        let free = &known["free"];
                        assert_eq!(e[i][j], free[i][j] == (policy.name == "reuse-context"));
                        assert_eq!(r[i][j], free[i][j]);
                    }
                }
            }
        }
    }
}

#[test]
fn every_witness_replays_and_has_minimum_context_length() {
    let p = Program::read(PROFILE).unwrap();
    let (mut ok, mut bad) = (0, 0);
    for scope in &p.scopes {
        let s = Space::build(&p, scope).unwrap();
        for policy in &p.protocols {
            let allowed = adjacency(&s, &p.protocols, policy, &mut Map::new());
            let m = Machine::build(&s, &allowed);
            let r = m.relation();
            for i in 0..s.names.len() {
                for j in i + 1..s.names.len() {
                    let Some(w) = m.witness(i, j) else {
                        assert!(r[i][j]);
                        ok += 1;
                        continue;
                    };
                    bad += 1;
                    assert!(!r[i][j]);
                    let apply = |x, pre: &[usize], op, post: &[usize]| {
                        replay(&s, &allowed, x, &[pre, &[op], post].concat())
                    };
                    assert_eq!(apply(w.input, &w.before, i, &w.after), w.left);
                    assert_eq!(apply(w.input, &w.before, j, &w.after), w.right);
                    assert_ne!(output(&s, w.left), output(&s, w.right));
                    for len in 0..w.before.len() + w.after.len() {
                        for mut index in 0..s.names.len().pow(len as u32) {
                            let context = (0..len)
                                .map(|_| {
                                    let a = index % s.names.len();
                                    index /= s.names.len();
                                    a
                                })
                                .collect::<Vec<_>>();
                            for cut in 0..=len {
                                let (pre, post) = context.split_at(cut);
                                for &x in &s.inputs {
                                    assert_eq!(
                                        output(&s, apply(x, pre, i, post)),
                                        output(&s, apply(x, pre, j, post))
                                    )
                                }
                            }
                        }
                    }
                }
            }
        }
    }
    assert_eq!((ok, bad), (67, 131));
}

#[test]
fn reports_are_closed_ordinary_relations() {
    let p = Program::read(PROFILE).unwrap();
    for (mode, name, left, right) in [
        ("relation", "substitutions.relation", "left", "right"),
        ("successors", "successors.relation", "previous", "next"),
    ] {
        let text = report(&p, mode, &[]).unwrap();
        let tables = ontog_form::tables::load(&text).unwrap();
        let rows = tables.rows(name, ["within", "under", left, right]).unwrap();
        let set = rows.iter().copied().collect::<Set<_>>();
        assert_eq!(rows.len(), set.len());
        let mut size = 0;
        for scope in &p.scopes {
            let s = Space::build(&p, scope).unwrap();
            for policy in &p.protocols {
                let e = adjacency(&s, &p.protocols, policy, &mut Map::new());
                let pairs = if mode == "relation" {
                    Machine::build(&s, &e).relation()
                } else {
                    e
                };
                for (i, a) in s.names.iter().enumerate() {
                    for (j, b) in s.names.iter().enumerate() {
                        assert_eq!(
                            set.contains(&[scope.name.as_str(), &policy.name, a, b]),
                            pairs[i][j]
                        );
                        size += usize::from(pairs[i][j])
                    }
                }
            }
        }
        assert_eq!(rows.len(), size);
    }
}

#[test]
fn a_long_suffix_is_recovered_even_after_an_arbitrarily_long_equal_prefix() {
    // Increasing n delays the first visible difference by n-2 steps.
    // A test limited to the three examples' one-step extensions would pass.
    for n in 3..=24 {
        let buttons = vec![
            vec![0; n],
            vec![1; n],
            (0..n).map(|i| (i + 1).min(n - 1)).collect(),
        ];
        let s = Space {
            names: vec!["zero".into(), "one".into(), "advance".into()],
            inputs: vec![0],
            labels: (0..n).map(|i| i.to_string()).collect(),
            reading: (0..n).map(|i| (i == n - 1).to_string()).collect(),
            maps: buttons,
        };
        let edges = vec![vec![true; 3]; 3];
        let m = Machine::build(&s, &edges);
        let w = m.witness(0, 1).unwrap();
        assert_eq!(w.after, vec![2; n - 2]);
        assert!(w.before.is_empty());
        assert_eq!((w.left, w.right), (Some(n - 2), Some(n - 1)));
    }
}

#[test]
fn all_small_free_quotients_are_stable_when_reused_as_keys() {
    let p = Program::read(PROFILE).unwrap();
    let functions = (0..27)
        .map(|x: usize| vec![x % 3, (x / 3) % 3, x / 9])
        .collect::<Vec<_>>();
    let mut tested = 0;
    for f in &functions {
        for g in &functions {
            for mask in 0..8 {
                let s = Space {
                    names: vec!["first".into(), "second".into()],
                    inputs: vec![0],
                    labels: vec!["0".into(), "1".into(), "2".into()],
                    reading: (0..3).map(|i| ((mask >> i) & 1).to_string()).collect(),
                    maps: vec![f.clone(), g.clone()],
                };
                let mut known = Map::new();
                for protocol in p.protocols.iter().filter(|p| p.name.ends_with("-context")) {
                    let a = adjacency(&s, &p.protocols, protocol, &mut known);
                    let m = Machine::build(&s, &a);
                    assert_eq!(m.relation(), known["free"]);
                }
                tested += 1;
            }
        }
    }
    assert_eq!(tested, 5832);
}

#[test]
fn changing_the_profile_changes_the_solver_without_new_code() {
    let text = PROFILE.replace(
        "    city-service\n    city\n    english",
        "    city-service\n    city\n    province",
    );
    let p = Program::read(&text).unwrap();
    let (_, _, s, _) = setup(&p, "city-service", "free");
    assert!(!s.same(Compare::InitialReading, 0, 1));
    let text = PROFILE.replace(
        "    same-transformation\n    allow\n    reject",
        "    same-transformation\n    allow\n    allow",
    );
    let p = Program::read(&text).unwrap();
    let (_, _, s, e) = setup(&p, "valuations", "reuse-name");
    assert!(Machine::build(&s, &e).relation()[0][1]);
    // Reverse two noncommuting calls. Only the outer declaration is
    // submitted to the caller's adjacency protocol.
    let make = |first: &str, second: &str| {
        let source=PROFILE.replace("    valuations\n    copy-b-to-c\n}",&format!("    valuations\n    copy-b-to-c\n\n    valuations\n    combined\n}}\n\ncombined.transformation {{\n    {{transformation:step}}\n\n    {first}\n\n    {second}\n}}"));
        let p = Program::read(&source).unwrap();
        report(
            &p,
            "run",
            &["valuations", "reuse-name", "10", "combined"].map(String::from),
        )
        .unwrap()
    };
    assert_eq!(make("opposite-c", "copy-b-to-c"), "ok(1)\n");
    assert_eq!(make("copy-b-to-c", "opposite-c"), "ok(0)\n");
}

#[test]
fn circular_unknown_and_ill_typed_premises_fail_closed() {
    for (old, new) in [
        (
            "    context\n    free\n    substitution",
            "    context\n    reuse-context\n    substitution",
        ),
        (
            "    context\n    free\n    substitution",
            "    context\n    missing\n    substitution",
        ),
        (
            "    free\n    free\n    name",
            "    free\n    free\n    context",
        ),
        (
            "    reverse-ties\n\n    reverse-ties",
            "    reverse-twice\n\n    reverse-ties",
        ),
        (
            "    reverse-ties\n\n    reverse-ties",
            "    unknown\n\n    reverse-ties",
        ),
        (
            "    city-names\n    reverse-ties",
            "    city-names\n    keep-sign",
        ),
        (
            "    city-names\n    reverse-ties",
            "    city-names\n    preserve-order",
        ),
        ("    {capital}", "    {english}"),
        ("    {capital}", "    {not-a-field}"),
        ("    bb\n    c", "    z\n    c"),
        ("    bb\n    c", "    b\n    c\n\n    b\n    c"),
        (
            "    any-transformation\n    allow",
            "    any-transformation\n    guess",
        ),
    ] {
        let source = PROFILE.replacen(old, new, 1);
        assert_ne!(source, PROFILE);
        assert!(
            Program::read(&source)
                .and_then(|p| report(&p, "compare", &[]))
                .is_err(),
            "accepted {new}"
        );
    }
}

#[test]
fn selected_scope_does_not_evaluate_another_scopes_unavailable_fields() {
    let p = Program::read(&PROFILE.replace("{capital}", "{missing}")).unwrap();
    assert!(report(&p, "compare", &["city-service".into()]).is_err());
    assert!(report(&p, "compare", &["city-names".into()]).is_ok());
    let args = ["signed", "free", "8", "negate", "magnitude"].map(String::from);
    assert_eq!(report(&p, "run", &args).unwrap(), "ok(8)\n");
    assert!(report(
        &p,
        "run",
        &["signed", "free", "-8", "magnitude"].map(String::from)
    )
    .is_err());
}

#[test]
fn equal_steps_do_not_collapse_sampling_occurrences() {
    use ontog_form::choice::{compare, mass};
    // Two tickets have equivalent effects and both remain in the draw.
    let three = ["same", "same", "other"];
    let two = ["same", "other"];
    assert!(compare("set", &three, &two).unwrap().same_value);
    assert_eq!(mass("occurrence", &three, &"same").unwrap(), (2, 3));
    assert_eq!(mass("occurrence", &two, &"same").unwrap(), (1, 2));
    assert!(!compare("occurrence", &three, &two).unwrap().same_trace);
}
