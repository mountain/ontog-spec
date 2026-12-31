use super::*;
fn load() -> Profile {
    Profile::read(PROFILE, ontog_transformation::PROFILE).unwrap()
}
fn solver<'a>(p: &'a Profile, scope: &str) -> Solver<'a> {
    Solver::new(p, p.base.scopes.iter().find(|s| s.name == scope).unwrap()).unwrap()
}
fn run(p: &Profile, args: &str) -> String {
    report(
        p,
        "run",
        &args
            .split_whitespace()
            .map(str::to_owned)
            .collect::<Vec<_>>(),
    )
    .unwrap()
    .trim()
    .to_owned()
}
#[test]
fn three_domains_distinguish_two_policies_with_the_same_quotient() {
    let p = load();
    for scope in &p.base.scopes {
        let mut m = Solver::new(&p, scope).unwrap();
        let r = m.get("reuse-name").unwrap();
        let d = m.get("change-name").unwrap();
        let s = &m.space;
        assert!(r.same(&d, Observe::Substitutions, s).unwrap());
        assert!(!r.same(&d, Observe::Pairs, s).unwrap());
        let w = r.language.witness(&d.language).unwrap().unwrap();
        assert_eq!(w, [0, 0]);
        assert!(r.language.accepts(&w) && !d.language.accepts(&w));
        let a = r.combine(Op::Both, &r).unwrap();
        let b = d.combine(Op::Both, &r).unwrap();
        assert!(a.same(&r, Observe::Language, s).unwrap());
        assert_eq!(
            a.same(&b, Observe::Substitutions, s).unwrap(),
            scope.name == "sign-pair"
        );
    }
    for (scope, x, a, reading) in [
        ("city-service", "苏州", "reverse-ties", "Suzhou"),
        ("signed", "8", "negate", "8"),
        ("valuations", "10", "repeat-b", "1"),
    ] {
        for (name, v) in [
            ("reuse-name", format!("ok({reading})")),
            ("change-name", "rejected".into()),
        ] {
            assert_eq!(run(&p, &format!("{scope} {name} {x} {a} {a}")), v);
        }
    }
}

#[test]
fn unbounded_contexts_also_expose_the_lost_information() {
    let p = load();
    for (scope, with, f, g, h) in [
        (
            "city-service",
            "reuse-effect",
            "preserve-order",
            "reverse-twice",
            "capital",
        ),
        (
            "signed",
            "reuse-observation",
            "keep-sign",
            "magnitude",
            "negate",
        ),
        (
            "valuations",
            "reuse-effect",
            "read-b",
            "repeat-b",
            "copy-b-to-c",
        ),
    ] {
        let mut m = solver(&p, scope);
        let extra = m.get(with).unwrap();
        let a = m
            .get("reuse-name")
            .unwrap()
            .combine(Op::Either, &extra)
            .unwrap();
        let b = m
            .get("change-name")
            .unwrap()
            .combine(Op::Either, &extra)
            .unwrap();
        let s = &m.space;
        let i = |k: &str| s.names.iter().position(|n| n == k).unwrap();
        let (f, g, h) = (i(f), i(g), i(h));
        assert!(a.substitutions(s)[f][g]);
        assert!(!b.substitutions(s)[f][g]);
        assert!(!b.language.accepts(&[f, f, h]));
        assert!(b.language.accepts(&[f, g, h]));
        assert!(a.language.accepts(&[f; 99]) && b.language.accepts(&[f; 99]));
    }
}
#[test]
fn pair_permissions_can_miss_the_third_and_fourth_call() {
    let p = load();
    let mut m = solver(&p, "signed");
    let free = m.get("free").unwrap();
    for (name, n) in [("either-name", 3), ("either-order", 4)] {
        let policy = m.get(name).unwrap();
        assert_eq!(policy.pairs(), free.pairs());
        let w = free.language.witness(&policy.language).unwrap().unwrap();
        assert_eq!(w.len(), n);
        if n == 4 {
            assert_eq!(free.substitutions(&m.space), policy.substitutions(&m.space));
        }
    }
    assert_eq!(
        run(&p, "signed free 8 keep-sign keep-sign negate negate"),
        "ok(8)"
    );
    assert_eq!(
        run(
            &p,
            "signed either-order 8 keep-sign keep-sign negate negate"
        ),
        "rejected"
    );
}
#[test]
fn sign_probe_has_no_nontrivial_substitutions() {
    let p = load();
    let mut m = solver(&p, "sign-pair");
    assert_eq!(m.space.inputs.len(), 24);
    for name in &p.names {
        let a = m.get(name).unwrap();
        assert_eq!(a.substitutions(&m.space), &[[true, false], [false, true]]);
        assert!(a.language.accepts(&[0]) && a.language.accepts(&[1]));
    }
}

#[test]
fn a_handoff_forgets_control_but_preserves_data() {
    let p = load();
    for (sample, answer) in [
        (
            "city-service two-steps 苏州 reverse-ties capital",
            "ok(Hefei)",
        ),
        (
            "city-service two-steps 苏州 preserve-order capital",
            "ok(Nanjing)",
        ),
        ("signed two-steps 8 negate keep-sign", "ok(-8)"),
        ("signed two-steps 8 negate magnitude", "ok(8)"),
        ("valuations two-steps 10 copy-b-to-c opposite-c", "ok(0)"),
        ("valuations two-steps 10 copy-b-to-c read-b", "ok(1)"),
        ("signed two-steps 8", "ok(8)"),
        ("signed two-steps 8 negate negate negate", "rejected"),
        (
            "signed reuse-then-change 8 keep-sign keep-sign negate",
            "ok(-8)",
        ),
        (
            "signed change-then-reuse 8 keep-sign keep-sign negate",
            "rejected",
        ),
    ] {
        assert_eq!(run(&p, sample), answer, "{sample}");
    }
}
#[test]
fn composition_is_selected_by_the_schema() {
    let other = PROFILE
        .replace("composition.relation {", "alternate.relation {")
        .replace("    composition.relation\n", "    alternate.relation\n")
        .replace(
            "    either\n    whole\n    any",
            "    either\n    whole\n    all",
        )
        .replace("    trace\n    language", "    trace\n    two-calls");
    let p = Profile::read(&other, ontog_transformation::PROFILE).unwrap();
    assert_eq!(run(&p, "signed either-name 8 negate negate"), "rejected");
    assert_eq!(run(&load(), "signed either-name 8 negate negate"), "ok(8)");
    let mut m = solver(&p, "signed");
    assert!(m
        .get("free")
        .unwrap()
        .same(
            m.get("either-order").unwrap().as_ref(),
            p.laws[0].by,
            &m.space
        )
        .unwrap());
    assert!(!m
        .get("free")
        .unwrap()
        .same(
            m.get("either-order").unwrap().as_ref(),
            Observe::Language,
            &m.space
        )
        .unwrap());
}
#[test]
fn only_selected_scopes_and_dependencies_are_compiled() {
    let bad = ontog_transformation::PROFILE.replace("{capital}", "{missing}");
    let p = Profile::read(PROFILE, &bad).unwrap();
    assert!(Solver::new(&p, &p.base.scopes[1]).is_err());
    let mut m = solver(&p, "signed");
    assert!(m.policies.is_empty());
    m.get("two-steps").unwrap();
    assert_eq!(m.policies.len(), 4);
    assert!(m.known.is_empty());
    assert!(m.policies.values().all(|p| p.substitution.get().is_none()));
    assert!(m.get("bogus").is_err());
}
#[test]
fn invalid_names_cycles_shapes_and_unimplemented_operations_fail_closed() {
    for src in [
        PROFILE.replace("    one-step\n    then\n    one-step","    two-steps\n    then\n    one-step"),
        PROFILE.replace("    first\n    both\n    second","    common\n    both\n    second"),
        PROFILE.replace("    split\n    all","    split\n    any"),
        PROFILE.replace("    menus.relation\n","    missing.relation\n"),
        PROFILE.replace("    name\n    declaration","    name\n    bogus"),
        PROFILE.replace("    signed\n    negate","    signed\n    keep-sign"),
        PROFILE.replace("    signed\n    negate","    signed\n    capital"),
        PROFILE.replace("    reuse-name\n    then\n    change-name","    ghost\n    then\n    change-name"),
        PROFILE.replace("{protocol:right}","{identity:right}"),
        PROFILE.replace("    reuse\n    name","    reuse\n    name\n\n    reuse\n    name"),
        format!("{PROFILE}\nfree.protocol {{\n    {{law:between}}｜{{identity:by}}\n\n    free\n    name\n}}\n"),
        format!("{{unsafe.ontog}}\n{PROFILE}"),
    ] {assert!(Profile::read(&src,ontog_transformation::PROFILE).is_err(),"{}",src.lines().take(2).collect::<String>());}
}

#[test]
fn all_small_binary_laws_match_direct_testing_of_every_cut() {
    let atoms: Vec<_> = (0..16)
        .map(|mask| {
            Language::local(
                &(0..2)
                    .map(|i| (0..2).map(|j| mask & (1 << (2 * i + j)) != 0).collect())
                    .collect(),
            )
        })
        .collect();
    for l in &atoms {
        for r in &atoms {
            let both = l.combine(Op::Both, r).unwrap();
            let either = l.combine(Op::Either, r).unwrap();
            let then = l.combine(Op::Then, r).unwrap();
            for bits in 1usize..512 {
                let v = (0..bits.ilog2())
                    .map(|k| (bits >> k) & 1)
                    .collect::<Vec<_>>();
                let (a, b) = (l.accepts(&v), r.accepts(&v));
                assert_eq!(both.accepts(&v), a && b);
                assert_eq!(either.accepts(&v), a || b);
                assert_eq!(
                    then.accepts(&v),
                    (0..=v.len()).any(|i| l.accepts(&v[..i]) && r.accepts(&v[i..]))
                );
            }
        }
    }
}
#[test]
fn no_fixed_trace_length_is_assumed() {
    let one = Language::local(&vec![vec![false]]);
    let mut limit = Language::local(&vec![vec![false]]);
    let free = Language::local(&vec![vec![true]]);
    for _ in 1..80 {
        limit = limit.combine(Op::Then, &one).unwrap();
    }
    let shortest = limit.witness(&free).unwrap().unwrap();
    assert_eq!(shortest.len(), 81);
    assert!(limit.accepts(&shortest[..80]) && !limit.accepts(&shortest));
}
#[test]
fn equality_is_preserved_in_every_catalog_context_on_either_side() {
    let p = load();
    let mut distinct = 0;
    for scope in &p.base.scopes {
        let mut m = Solver::new(&p, scope).unwrap();
        let all = p
            .names
            .iter()
            .map(|k| m.get(k).unwrap())
            .collect::<Vec<_>>();
        for (i, a) in all.iter().enumerate() {
            for b in all.iter().skip(i + 1) {
                if !a.same(b, Observe::Language, &m.space).unwrap() {
                    continue;
                }
                assert!(!a.same(b, Observe::Name, &m.space).unwrap());
                assert_eq!(a.substitutions(&m.space), b.substitutions(&m.space));
                distinct += 1;
                for c in &all {
                    for op in [Op::Both, Op::Either, Op::Then] {
                        let l = a.combine(op, c).unwrap();
                        let r = b.combine(op, c).unwrap();
                        assert!(l.same(&r, Observe::Language, &m.space).unwrap());
                        let l = c.combine(op, a).unwrap();
                        let r = c.combine(op, b).unwrap();
                        assert!(l.same(&r, Observe::Language, &m.space).unwrap());
                    }
                }
            }
        }
    }
    assert_eq!(distinct, 54);
}
#[test]
fn generated_relation_has_every_ordered_pair_and_reflexive_entry() {
    let p = load();
    let text = report(&p, "relation", &[]).unwrap();
    let t = ontog_form::tables::load(&text).unwrap();
    let facts = t
        .rows("equivalences.relation", ["within", "by", "left", "right"])
        .unwrap();
    let count = facts.len();
    let facts = Set::from_iter(facts);
    assert_eq!(facts.len(), count);
    for area in &p.base.scopes {
        let mut m = Solver::new(&p, area).unwrap();
        for (key, by) in &p.identities {
            for a in &p.names {
                for b in &p.names {
                    let (l, r) = (m.get(a).unwrap(), m.get(b).unwrap());
                    assert_eq!(
                        facts.contains(&[area.name.as_str(), key.as_str(), a.as_str(), b.as_str()]),
                        l.same(&r, *by, &m.space).unwrap()
                    );
                }
            }
        }
    }
}
