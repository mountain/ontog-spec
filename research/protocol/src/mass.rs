//! Proof generation for uniform positions over two-letter populations.
//! The emitted statements name the input lists. All arithmetic witnesses
//! must be reconstructed by the verifier from recursive rules in BASIS.
pub const BASIS: &str = include_str!("../proofs/mass.mm");

fn count(xs: &[u8]) -> usize {
    xs.iter().filter(|&&x| x == b'A').count()
}

fn decision(equal: bool) -> &'static str {
    if equal {
        "q-same "
    } else {
        "q-different "
    }
}

fn seq(out: &mut String, xs: &[u8]) {
    out.push_str("q-empty ");
    for &x in xs.iter().rev() {
        out.push_str(if x == b'A' { "q-a " } else { "q-b " });
    }
}

fn nums(out: &mut String, values: &[usize]) {
    for &n in values {
        out.push_str("q-zero ");
        for _ in 0..n {
            out.push_str("q-succ ");
        }
    }
}

fn counting(out: &mut String, xs: &[u8]) {
    if let Some((&head, tail)) = xs.split_first() {
        seq(out, tail);
        nums(out, &[count(tail), tail.len()]);
        counting(out, tail);
        out.push_str(if head == b'A' {
            "q-count-a "
        } else {
            "q-count-b "
        });
    } else {
        out.push_str("q-count-empty ");
    }
}

fn plus(out: &mut String, m: usize, n: usize) {
    if m == 0 {
        nums(out, &[n]);
        out.push_str("q-add-zero ");
    } else {
        nums(out, &[m - 1, n, (m - 1) + n]);
        plus(out, m - 1, n);
        out.push_str("q-add-succ ");
    }
}

fn times(out: &mut String, m: usize, n: usize) {
    if m == 0 {
        nums(out, &[n]);
        out.push_str("q-mul-zero ");
    } else {
        let prev = (m - 1) * n;
        nums(out, &[m - 1, n, prev, m * n]);
        times(out, m - 1, n);
        plus(out, n, prev);
        out.push_str("q-mul-succ ");
    }
}

fn compare(out: &mut String, m: usize, n: usize) {
    match (m, n) {
        (0, 0) => out.push_str("q-equal-zero "),
        (0, n) => {
            nums(out, &[n - 1]);
            out.push_str("q-less ");
        }
        (m, 0) => {
            nums(out, &[m - 1]);
            out.push_str("q-more ");
        }
        _ => {
            nums(out, &[m - 1, n - 1]);
            out.push_str(decision(m == n));
            compare(out, m - 1, n - 1);
            out.push_str("q-cancel ");
        }
    }
}

fn order(out: &mut String, xs: &[u8], ys: &[u8]) {
    let (x, y) = (xs.split_first(), ys.split_first());
    if let Some((_, tail)) = x {
        seq(out, tail);
    }
    if let Some((_, tail)) = y {
        seq(out, tail);
    }
    let label = match (x, y) {
        (None, None) => "q-order-empty ",
        (Some((&b'A', _)), None) => "q-order-a0 ",
        (Some(_), None) => "q-order-b0 ",
        (None, Some((&b'A', _))) => "q-order-0a ",
        (None, Some(_)) => "q-order-0b ",
        (Some((&a, p)), Some((&b, q))) => {
            if a == b {
                out.push_str(decision(p == q));
                order(out, p, q);
                if a == b'A' {
                    "q-order-aa "
                } else {
                    "q-order-bb "
                }
            } else if a == b'A' {
                "q-order-ab "
            } else {
                "q-order-ba "
            }
        }
    };
    out.push_str(label);
}

/// Certify an exact mass or positional comparison. A trace is the ordered
/// label sequence with multiplicity. It does not identify an RNG algorithm.
pub fn certify(
    label: &str,
    observer: &str,
    left: &str,
    right: &str,
) -> Result<(bool, String), String> {
    if label.is_empty()
        || !label
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b"._-".contains(&b))
    {
        return Err("invalid theorem label".into());
    }
    let (x, y) = (left.as_bytes(), right.as_bytes());
    for xs in [x, y] {
        if !(1..=6).contains(&xs.len()) || !xs.iter().all(|c| matches!(c, b'A' | b'B')) {
            return Err("expected one to six labels A or B".into());
        }
    }
    let (m, n, o, p) = (count(x), x.len(), count(y), y.len());
    let (l, r) = (m * p, o * n);
    let equal = match observer {
        "mass" => l == r,
        "trace" => x == y,
        _ => return Err("expected mass or trace".into()),
    };
    let flag = if equal { "qsame" } else { "qdifferent" };
    let mut out = format!("{label} $p q{observer} {flag} ");
    for xs in [x, y] {
        for &b in xs {
            out.push_str(if b == b'A' { "qA " } else { "qB " });
        }
        out.push_str("qnil ");
    }
    out.push_str("$= ");
    seq(&mut out, x);
    seq(&mut out, y);
    nums(&mut out, &[m, n - 1, o, p - 1]);
    if observer == "mass" {
        nums(&mut out, &[l, r]);
    }
    out.push_str(decision(equal));
    counting(&mut out, x);
    counting(&mut out, y);
    if observer == "mass" {
        times(&mut out, m, p);
        times(&mut out, o, n);
        compare(&mut out, l, r);
        out.push_str("q-by-mass $.\n");
    } else {
        order(&mut out, x, y);
        out.push_str("q-by-trace $.\n");
    }
    Ok((equal, out))
}

#[cfg(test)]
mod tests {
    use super::certify;

    #[test]
    fn different_observations() {
        for (x, y, law, positions) in [
            ("AB", "BA", true, false),
            ("AAB", "AB", false, false),
            ("AAB", "AAAABB", true, false),
            ("BAA", "BAA", true, true),
            ("BB", "B", true, false),
            ("A", "B", false, false),
        ] {
            for (obs, expected) in [("mass", law), ("trace", positions)] {
                let (yes, text) = certify("example", obs, x, y).unwrap();
                assert_eq!(yes, expected);
                assert!(text.starts_with(&format!("example $p q{obs} ")));
                assert_eq!(text.matches("$p ").count(), 1);
            }
        }
        for bad in ["", "ABC", "BAAAAAA", "A B"] {
            assert!(certify("example", "mass", bad, "A").is_err());
        }
        assert!(certify("x $a", "mass", "AB", "BA").is_err());
        assert!(certify("x", "other", "AB", "BA").is_err());
    }
}
