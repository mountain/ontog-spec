use ontog_protocol::{
    issue,
    profile::{Profile, PROFILE},
};
fn compile(src: &str) -> Result<ontog_protocol::Proposal, String> {
    let profile = Profile::load(src)?;
    issue(&profile.entries()?)
}
#[test]
fn observers_define_the_obligations() {
    let p = compile(PROFILE).unwrap();
    let lines: Vec<_> = p.obligations.lines().skip(1).collect();
    assert_eq!(lines.len(), 92);
    assert_eq!(lines.iter().filter(|s| s.ends_with("refute")).count(), 14);
    assert!(lines
        .iter()
        .any(|s| s.contains("as-draw\t") && s.ends_with("probability\tAAB\trefute")));
    assert!(lines
        .iter()
        .any(|s| s.contains("as-draw\t") && s.ends_with("members\tAAB\tpass")));
    assert!(lines
        .iter()
        .any(|s| s.contains("balanced-replay\t") && s.ends_with("probability\tAAABBB\tpass")));
    assert!(lines
        .iter()
        .any(|s| s.contains("balanced-replay\t") && s.ends_with("positions\tAAABBB\trefute")));
    assert!(lines.iter().any(
        |s| s.contains("reproduce-as-normalizer") && s.contains("stabilize\toriginal\t-\tpass")
    ));
    assert!(lines
        .iter()
        .any(|s| s.contains("reproduce-as-normalizer")
            && s.contains("coincide\toriginal\t-\trefute")));
    assert!(lines
        .iter()
        .any(|s| s.contains("normalize-as-editor") && s.contains("original\t-\trefute")));
    assert_eq!(p.database, compile(PROFILE).unwrap().database);
    assert_eq!(
        p.bindings
            .lines()
            .skip(1)
            .filter(|s| s.ends_with("\t0"))
            .count(),
        9
    );
}
#[test]
fn adding_or_removing_a_duty_changes_only_its_clients() {
    let change = PROFILE.replace("    normalizer\n    coincide\n    original\n\n", "");
    let q = compile(&change).unwrap();
    assert_eq!(q.obligations.lines().count(), 91);
    assert!(q
        .bindings
        .lines()
        .any(|s| s.starts_with("reproduce-as-normalizer\t") && s.ends_with("\t2\t0")));
    let change = PROFILE.replace(
        "    set\n    preserve\n    members\n",
        "    set\n    preserve\n    members\n\n    set\n    preserve\n    positions\n",
    );
    let q = compile(&change).unwrap();
    assert!(q
        .bindings
        .lines()
        .any(|s| s.starts_with("as-set\t") && s.ends_with("\t28\t10")));
    let change = PROFILE.replace("    calling\n", "    merge\n");
    assert_eq!(
        compile(&change).unwrap().database,
        compile(PROFILE).unwrap().database
    );
    let renamed = PROFILE.replace("functions.relation", "calculations.relation");
    assert_eq!(
        compile(&renamed).unwrap().database,
        compile(PROFILE).unwrap().database
    )
}
#[test]
fn malformed_or_ill_typed_input_never_generates_a_candidate() {
    for (a, b) in [
        (
            "    canonicalize\n    decode",
            "    canonicalize\n    canonicalize",
        ),
        (
            "    read\n\n    decode\n    forget-spelling",
            "    write\n\n    decode\n    forget-spelling",
        ),
        (
            "    wire\n    annotated\n    read",
            "    object\n    annotated\n    read",
        ),
        (
            "    normalizer\n    preserve\n    meaning",
            "    normalizer\n    preserve\n    members",
        ),
        ("    balanced.relation\n", "    nowhere.relation\n"),
        ("    AAB\n", "    AAA\n"),
        ("    AAB\n", "    ABC\n"),
        ("    normalize-weather\n", "    weather-editor\n"),
        ("    {function:f}{function:f}", "    {function:f}"),
        ("    {function:input}", "    {function:any}"),
        (
            "same-object\n    {function:f}\n    {function:f}",
            "same-object\n    {function:input}\n    {function:input}",
        ),
        ("    weather-roundtrip\n", "    unsafe $a\n"),
    ] {
        let changed = PROFILE.replacen(a, b, 1);
        assert_ne!(changed, PROFILE);
        assert!(compile(&changed).is_err(), "accepted change {a:?}");
    }
}
#[test]
fn every_named_binary_population_uses_exact_multiplicities() {
    use ontog_form::choice::{compare, mass};
    use ontog_runtime::contract;
    let mut counts = [0; 3];
    for len in 1..=6 {
        for mask in 0..(1 << len) {
            let x = (0..len)
                .map(|k| if mask & (1 << k) != 0 { b'A' } else { b'B' })
                .collect::<Vec<_>>();
            let y = contract(&x);
            let a = x.iter().filter(|&&c| c == b'A').count();
            let balanced = a == 0 || a == len || 2 * a == len;
            assert_eq!(contract(&y), y);
            let yes = compare("occurrence", &x, &y).unwrap();
            assert_eq!(yes.same_value, balanced);
            assert_eq!(
                yes.same_value,
                mass("occurrence", &x, &b'A').unwrap() == mass("occurrence", &y, &b'A').unwrap()
            );
            assert!(compare("set", &x, &y).unwrap().same_value);
            counts[0] += 1;
            counts[1] += usize::from(yes.same_value);
            counts[2] += usize::from(yes.same_trace);
        }
    }
    assert_eq!(counts, [126, 40, 4])
}
#[test]
fn no_sampling_is_triggered_and_types_are_checked_before_execution() {
    let s = Profile::load(PROFILE).unwrap();
    let rows = s.entries().unwrap();
    let r = rows.iter().find(|e| e.name == "normalize-weather").unwrap();
    assert_eq!(r.ops, ["read", "forget", "write"]);
    assert_eq!(r.goals[1].left, r.ops.repeat(2));
    assert!(r.goals[2].independent);
    assert_eq!(r.goals[2].left, r.goals[2].right);
    let mut changed = PROFILE.to_string();
    for i in 0..65 {
        let call = if i == 0 {
            "calling".to_owned()
        } else {
            format!("alias-{:02}", i - 1)
        };
        changed=changed.replace("\n}\n\n# Within each function",&format!("\n\n    alias-{i:02}\n    tickets\n    tickets\n    compose\n}}\n\n# Within each function"));
        changed = changed.replace(
            "\n}\n\n# Read a sequence",
            &format!("\n\n    alias-{i:02}\n    {call}\n}}\n\n# Read a sequence"),
        );
    }
    assert!(compile(&changed).is_err());
}

#[test]
fn a_law_requiring_two_calls_needs_a_closed_domain() {
    let open = PROFILE.replace(
        "    draw\n    preserve\n    probability",
        "    draw\n    stabilize\n    probability",
    );
    assert!(compile(&open).err().unwrap().contains("not closed"));
    let closed = open.replace("    BBBAAA\n}", "    BBBAAA\n\n    AB\n\n    BA\n}");
    assert!(compile(&closed).is_ok());
}
