use ontog_form::{
    schema::{Schema, PROFILE},
    solve::{claims, CLAIMS},
    term::*,
};

#[test]
fn changing_a_side_is_a_relational_change() {
    let s = Schema::builtin().unwrap();
    let members = |s: &Schema, x: &str| {
        s.select(&parse(x).unwrap())
            .map(|p| p.unwrap().to_string())
            .collect::<Vec<_>>()
    };
    assert_eq!(members(&s, "a"), ["hangzhou", "ningbo"]);
    assert_eq!(members(&s, "aa"), members(&s, "a"));
    assert_eq!(members(&s, "b"), ["hangzhou"]);
    assert_eq!(members(&s, "(b)"), members(&s, "c"));
    assert_eq!(members(&s, "((a)(c))"), ["ningbo"]);
    assert_eq!(members(&s, "((a)b)"), ["ningbo"]);
    let change = PROFILE.replace(
        "    b\n    hangzhou\n    marked",
        "    b\n    hangzhou\n    unmarked",
    );
    let other = Schema::load(&change).unwrap();
    assert_eq!(members(&other, "b"), members(&s, "c"));
    assert_eq!(members(&other, "a"), members(&s, "a"));
    let rename = PROFILE
        .replace("unmarked", "outside")
        .replace("marked", "inside");
    let r = Schema::load(&rename).unwrap();
    assert_eq!(r.indicate(&one()), Some("inside"));
    assert_eq!(
        r.precursors("outside").unwrap().collect::<Vec<_>>(),
        [("outside", "outside")]
    );
    assert_eq!(r.precursors("inside").unwrap().count(), 3);
    assert!(s.select(&parse("z").unwrap()).next().unwrap().is_err());
}

#[test]
fn no_unlicensed_law_or_implicit_completion() {
    for bad in [
        PROFILE.replace("    marked\n    calling", "    unmarked\n    calling"),
        PROFILE.replace("    ()\n    integrate", "    ε\n    integrate"),
        PROFILE.replace("    hangzhou\n    ningbo\n    unmarked\n", ""),
        PROFILE.replace("    b\n    hangzhou", "    b\n    missing"),
        PROFILE
            .replace("    marked\n    crossing", "    marked\n    made-up")
            .replace("    unmarked\n    crossing", "    unmarked\n    made-up"),
        PROFILE.replace("    marked\n}\n\nreadings", "    unmarked\n}\n\nreadings"),
    ] {
        assert_ne!(bad, PROFILE);
        assert!(Schema::load(&bad).is_err())
    }
    for broken in [
        "(",
        "a)",
        "{form:a",
        "{form:aa}",
        "{other:x}",
        "#",
        ")(",
        "α",
    ] {
        assert!(parse(broken).is_err())
    }
    assert!(parse(&"(".repeat(400)).is_err());
    assert!(parse(&"x".repeat(300)).is_err());
}

#[test]
fn demand_is_separate_from_binding() {
    let s = Schema::builtin().unwrap();
    assert!(s
        .evaluate(&parse("()a").unwrap(), &mut |_| panic!(
            "irrelevant branch forced"
        ))
        .unwrap());
    let mut calls = 0;
    assert!(!s
        .evaluate(&parse("aa").unwrap(), &mut |x| {
            assert_eq!(x, b'a');
            calls += 1;
            Some(false)
        })
        .unwrap());
    assert_eq!(calls, 1);
    let eq = |l: &str, r: &str| vec![("goal".into(), parse(l).unwrap(), parse(r).unwrap())];
    let p = s.prove(&eq("()abcdefghijklmnopqrstuvwxyz", "()")).unwrap();
    assert_eq!(p.stats.splits, 0);
    let err = s.prove(&eq("a", "(a)")).unwrap_err();
    assert!(err.contains("a=unmarked"));
    let other = Schema::load(&PROFILE.replace(
        "    unmarked\n\n    marked\n}\n\nreadings",
        "    marked\n\n    unmarked\n}\n\nreadings",
    ))
    .unwrap();
    assert!(other
        .prove(&eq("a", "(a)"))
        .unwrap_err()
        .contains("a=marked"));
    assert!(s.prove(&eq("a", "ab")).unwrap_err().contains("b=marked"));
    assert!(s
        .prove(&eq("(ab(ab)c)", "()"))
        .unwrap_err()
        .contains("counterexample"));
    let swap = eq("((ab)c)", "((ba)c)");
    assert!(s.prove(&swap).unwrap().stats.splits > 0);
}

#[test]
fn profile_and_choice_have_separate_trust_boundaries() {
    let s = Schema::builtin().unwrap();
    let (a, b) = (["hangzhou", "hangzhou", "ningbo"], ["hangzhou", "ningbo"]);
    assert!(s.observe("membership", &a, &b).unwrap().same_value);
    assert!(!s.observe("ticket", &a, &b).unwrap().same_value);
    let g = s.observe("by-name", &a, &b).unwrap();
    assert!(g.same_value && !g.same_trace);
    let changed =
        Schema::load(&PROFILE.replace("    ticket\n    occurrence", "    ticket\n    set"))
            .unwrap();
    assert!(changed.observe("ticket", &a, &b).unwrap().same_value);
    let goals = claims(CLAIMS).unwrap();
    let p = s.prove(&goals).unwrap();
    assert_eq!(p.public, 16);
    assert_eq!(changed.prove(&goals).unwrap().db, p.db);
    assert!(s.prove(&[("x $a eq".into(), e(), e())]).is_err());
}

// A separate string-rewriting evaluator. Enumerate every Dyck word through
// ten pairs. Different legal choices of redex must give the same answer.
fn reduce(input: &str, last: bool) -> bool {
    let mut text = input.to_owned();
    while text.len() > 2 {
        let options = [("()()", "()"), ("(())", "")];
        let (i, repl) = options
            .iter()
            .filter_map(|(a, b)| {
                let pos = if last { text.rfind(a) } else { text.find(a) };
                pos.map(|i| (i, *b))
            })
            .max_by_key(|(i, _)| if last { *i } else { usize::MAX - *i })
            .unwrap();
        text.replace_range(i..i + 4, repl);
    }
    assert!(text.is_empty() || text == "()");
    !text.is_empty()
}
#[test]
fn every_closed_form_through_ten_marks() {
    let s = Schema::builtin().unwrap();
    let mut all = vec![vec![String::new()]];
    for size in 1..=10 {
        let mut row = vec![];
        for i in 0..size {
            for a in &all[i] {
                for b in &all[size - i - 1] {
                    row.push(format!("({a}){b}"))
                }
            }
        }
        all.push(row);
    }
    let mut count = 0;
    for input in all.iter().flatten() {
        let term = parse(input).unwrap();
        let value = s.evaluate(&term, &mut |_| None).unwrap();
        assert_eq!(value, reduce(input, false));
        assert_eq!(value, reduce(input, true));
        count += 1;
    }
    assert_eq!(count, 23714);
}

#[test]
fn all_pairs_of_small_open_terms_match_their_semantics() {
    let s = Schema::builtin().unwrap();
    let terms = [
        "ε", "()", "a", "b", "(a)", "(b)", "aa", "bb", "ab", "ba", "(ab)", "(ba)", "((a))", "(a)b",
        "a(b)", "(a)a", "(b)b", "((a)(b))", "((a)b)", "(ab)b", "((b)a)",
    ];
    let values = terms
        .iter()
        .map(|x| {
            let t = parse(x).unwrap();
            (0..4)
                .map(|k| {
                    s.evaluate(&t, &mut |v| Some(k & (1 << (v - b'a')) != 0))
                        .unwrap()
                })
                .collect::<Vec<_>>()
        })
        .collect::<Vec<_>>();
    for (i, x) in terms.iter().enumerate() {
        for (j, y) in terms.iter().enumerate() {
            let result = s.prove(&[("example".into(), parse(x).unwrap(), parse(y).unwrap())]);
            assert_eq!(result.is_ok(), values[i] == values[j], "{x} against {y}");
            if let Err(why) = result {
                assert!(why.contains("counterexample"))
            }
        }
    }
}
