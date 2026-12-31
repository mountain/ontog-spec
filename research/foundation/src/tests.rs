use super::*;
use ontog_form::{choice::mass, schema::PROFILE as FORM};
use std::collections::BTreeSet;

#[test]
fn two_points_need_a_choice_and_two_names_need_not_be_two_cuts() {
    // Both permutations preserve the unordered pair of singleton sides.
    let cut = BTreeSet::from([vec![0], vec![1]]);
    let flip = |v: &Vec<i32>| v.iter().map(|x| 1 - x).collect::<Vec<_>>();
    assert_eq!(cut.iter().map(flip).collect::<Set<_>>(), cut);
    assert!(cut.iter().all(|side| flip(side) != *side));

    let s = Schema::builtin().unwrap();
    let changed = Schema::load(&FORM.replace(
        "    b\n    hangzhou\n    marked",
        "    b\n    hangzhou\n    unmarked",
    ))
    .unwrap();
    assert_eq!(extension(&s, "b").unwrap(), ["hangzhou"]);
    assert_eq!(extension(&s, "c").unwrap(), ["ningbo", "nanjing"]);
    assert_eq!(extension(&s, "(b)").unwrap(), extension(&s, "c").unwrap());
    assert_eq!(extension(&s, "((a)(c))").unwrap(), ["ningbo"]);
    assert_eq!(
        extension(&changed, "b").unwrap(),
        extension(&s, "c").unwrap()
    );
    assert_eq!(
        extension(&changed, "a").unwrap(),
        extension(&s, "a").unwrap()
    );
    // Three roles on two cuts, but only three realized signatures.
    let p = points(&s).unwrap();
    for (o, k) in [
        (vec!["a"], 2),
        (vec!["b", "c"], 2),
        (vec!["a", "b"], 3),
        (vec!["a", "b", "c"], 3),
    ] {
        assert_eq!(partition(&p, &o, "id").unwrap().classes, k);
    }
}

#[test]
fn f0_cannot_turn_extensional_equality_into_a_sampling_rewrite() {
    let s = Schema::builtin().unwrap();
    let goals = [
        (
            "calling-test".into(),
            parse("()()").unwrap(),
            parse("()").unwrap(),
        ),
        (
            "iteration-test".into(),
            parse("aa").unwrap(),
            parse("a").unwrap(),
        ),
    ];
    assert_eq!(s.prove(&goals).unwrap().public, 2);
    assert_eq!(extension(&s, "aa").unwrap(), extension(&s, "a").unwrap());
    let x = ["hangzhou", "hangzhou", "ningbo"];
    let y = ["hangzhou", "ningbo"];
    assert!(s.observe("membership", &x, &y).unwrap().same_value);
    assert!(!s.observe("ticket", &x, &y).unwrap().same_value);
    assert_eq!(
        mass(s.reading("ticket").unwrap(), &x, &"hangzhou").unwrap(),
        (2, 3)
    );
    assert_eq!(
        mass(s.reading("ticket").unwrap(), &y, &"hangzhou").unwrap(),
        (1, 2)
    );
}

#[test]
fn answering_a_question_is_weaker_than_recovering_an_identity() {
    let rows = cities().unwrap();
    let p = partition(&rows, &["en"], "province").unwrap();
    assert_eq!((rows.len(), p.classes), (9, 8));
    assert_eq!(
        p.conflict,
        Some(("jiangsu-suzhou", "anhui-suzhou", "jiangsu", "anhui"))
    );
    assert!(partition(&rows, &["en"], "in-zhejiang")
        .unwrap()
        .conflict
        .is_none());
    assert!(partition(&rows, &["province", "en"], "id")
        .unwrap()
        .conflict
        .is_none());
    // Reading the stable ID is additional information. A shadow copy of
    // Hangzhou has all the same descriptive readings, but a different ID.
    let mut copy = rows[0].clone();
    copy.insert("id".into(), "shadow".into());
    let doubled = [rows[0].clone(), copy];
    let p = partition(&doubled, &["en", "zh", "province"], "id").unwrap();
    assert_eq!(p.classes, 1);
    assert!(p.conflict.is_some());
}

#[test]
fn fixed_divisibility_tests_have_six_forced_thresholds() {
    let d = divisors().unwrap();
    assert_eq!(d.len(), 24);
    let count = |ks: &[i32]| {
        d.iter()
            .map(|x| ks.iter().map(|k| x % k == 0).collect::<Vec<_>>())
            .collect::<Set<_>>()
            .len()
    };
    let six = [2, 4, 8, 3, 9, 5];
    assert_eq!(count(&[2, 3, 5]), 8);
    assert_eq!(count(&six), 24);
    for (a, b) in [(1, 2), (2, 4), (4, 8), (1, 3), (3, 9), (1, 5)] {
        let separating = (1..=360)
            .filter(|k| (a % k == 0) != (b % k == 0))
            .collect::<Vec<_>>();
        assert_eq!(separating, [b]);
    }
    let report = report(PROFILE).unwrap();
    assert!(report.contains("divisors\tcode\tid\t24\t24\ttrue"));
    assert!(report.contains("extended\tpowers\tid\t25\t24\tfalse\t8\t16"));
    assert!(report.contains("signed\tpowers\tpositive\t48\t24\tfalse"));
    assert!(report.contains("signed\tpowers\tmagnitude\t48\t24\ttrue"));
}

#[test]
fn same_extension_can_hide_two_different_conditions() {
    // Even divisors of 360 are precisely those that do not divide 45.
    let ds = divisors().unwrap();
    let even = |x: i32| x % 2 == 0;
    let other = |x: i32| 45 % x != 0;
    assert!(ds.iter().all(|&d| even(d) == other(d)));
    assert_ne!(even(7), other(7));
    let standard = report(PROFILE).unwrap();
    let none = report(&PROFILE.replace("\n    even-divisor\n    even\n", "\n")).unwrap();
    assert_eq!(standard.split('#').next().unwrap(), none);
    assert!(standard.contains("# even-divisor via even: 18 of 24"));
    let variant =
        report(&PROFILE.replace("    even-divisor\n    even", "    even-divisor\n    four"))
            .unwrap();
    assert!(variant.contains("via four: 12 of 24"));
    assert_eq!(variant.split('#').next(), standard.split('#').next());
}

#[test]
fn unary_domains_do_not_determine_incidence() {
    let d = divisors().unwrap();
    let complement = d.iter().map(|&x| (x, 360 / x)).collect::<Set<_>>();
    let diagonal = d.iter().map(|&x| (x, x)).collect::<Set<_>>();
    assert_eq!(complement.len(), 24);
    assert!(complement.is_disjoint(&diagonal));
    for pairs in [&complement, &diagonal] {
        for proj in [
            pairs.iter().map(|p| p.0).collect::<Set<_>>(),
            pairs.iter().map(|p| p.1).collect::<Set<_>>(),
        ] {
            assert_eq!(proj.into_iter().collect::<Vec<_>>(), d);
        }
    }
    let mut matches = 0;
    for &x in &d {
        for &y in &d {
            assert_eq!(complement.contains(&(x, y)), x * y == 360);
            matches += usize::from(x * y == 360);
        }
    }
    assert_eq!(matches, 24);
}

#[test]
fn malformed_observations_cannot_silently_mean_false() {
    for (a, b) in [
        ("    middle\n    ((a)c)", "    middle\n    ((a)z)"),
        ("    two\n    2", "    two\n    0"),
        ("    four\n    4\n    b", "    four\n    4\n    a"),
        ("    english\n    en", "    english\n    missing"),
        ("    even-divisor\n    even", "    even-divisor\n    id"),
    ] {
        let broken = PROFILE.replacen(a, b, 1);
        assert_ne!(broken, PROFILE);
        assert!(report(&broken).is_err());
    }
}

// On four labelled points enumerate every pair of binary readings and
// every yes/no question. Independently construct each answer expressible
// by a two-input truth table, using F0 for the table's indicator.
#[test]
fn finite_factorization_is_exact_on_all_four_point_models() {
    let s = Schema::builtin().unwrap();
    let mut functions = vec![];
    let bit = |mask: u16, i: u16| mask & (1 << i) != 0;
    for table in 0..16 {
        let mut term = String::from("ε");
        for code in 0..4 {
            if bit(table, code) {
                // Neither mismatch is present.
                let x = if bit(code, 0) { "(a)" } else { "a" };
                let y = if bit(code, 1) { "(b)" } else { "b" };
                term.push_str(&format!("({x}{y})"));
            }
        }
        functions.push(parse(&term).unwrap());
    }
    let mut count = 0;
    let mut answers = 0;
    for a in 0..16 {
        for b in 0..16 {
            let mut possible = Set::new();
            for term in &functions {
                let mut mask = 0u16;
                for i in 0..4 {
                    let value = s
                        .evaluate(term, &mut |x| Some(bit(if x == b'a' { a } else { b }, i)))
                        .unwrap();
                    mask |= u16::from(value) << i;
                }
                possible.insert(mask);
            }
            for q in 0..16 {
                let rows = (0..4)
                    .map(|i| {
                        Row::from([
                            ("id".into(), i.to_string()),
                            ("a".into(), bit(a, i).to_string()),
                            ("b".into(), bit(b, i).to_string()),
                            ("q".into(), bit(q, i).to_string()),
                        ])
                    })
                    .collect::<Vec<_>>();
                let p = partition(&rows, &["a", "b"], "q").unwrap();
                assert_eq!(possible.len(), 1 << p.classes);
                assert_eq!(possible.contains(&q), p.conflict.is_none());
                count += 1;
                answers += usize::from(p.conflict.is_none());
            }
        }
    }
    assert_eq!(count, 4096);
    assert_eq!(answers, 1880);
}
