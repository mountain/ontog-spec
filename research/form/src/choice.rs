//! Observe the same finite list as a set, uniform occurrences, or uniform
//! groups followed by uniform occurrences. No equality test consumes a draw.
use ontog_r0::choose::choose;
use std::collections::BTreeMap;

#[derive(Debug, Eq, PartialEq)]
pub struct Comparison {
    /// Set membership, or the exact distribution of output keys.
    pub same_value: bool,
    /// Also preserve every draw bound, eligible position and key.
    /// Sets expose only membership, so there is no additional trace.
    pub same_trace: bool,
}

fn validate(reading: &str, n: usize) -> Result<(), String> {
    match reading {
        "set" => Ok(()),
        "occurrence" | "group" if n == 0 => Err("empty sample space".into()),
        "occurrence" | "group" => Ok(()),
        _ => Err(format!("unknown observation {reading}")),
    }
}

/// Probability of one output key. In the set interpretation give the
/// membership indicator instead. Fractions are reduced and never rounded.
pub fn mass<T: Ord>(reading: &str, keys: &[T], key: &T) -> Result<(usize, usize), String> {
    validate(reading, keys.len())?;
    match reading {
        "set" => Ok((usize::from(keys.contains(key)), 1)),
        "group" => {
            let groups = keys.iter().collect::<std::collections::BTreeSet<_>>();
            Ok(if groups.contains(key) {
                (1, groups.len())
            } else {
                (0, 1)
            })
        }
        _ => {
            let n = keys.iter().filter(|k| *k == key).count();
            let (mut a, mut b) = (n, keys.len());
            while b != 0 {
                (a, b) = (b, a % b);
            }
            Ok((n / a, keys.len() / a))
        }
    }
}

/// Check a proposed rewrite without expanding any alternatives or drawing
/// samples. For grouping, keys are exactly what the observer can see.
pub fn compare<T: Ord>(reading: &str, left: &[T], right: &[T]) -> Result<Comparison, String> {
    validate(reading, left.len())?;
    validate(reading, right.len())?;
    if left == right {
        return Ok(Comparison {
            same_value: true,
            same_trace: true,
        });
    }
    let mut counts = BTreeMap::new();
    for k in left {
        counts.entry(k).or_insert((0usize, 0usize)).0 += 1;
    }
    for k in right {
        counts.entry(k).or_insert((0usize, 0usize)).1 += 1;
    }
    let same_value = counts.values().all(|&(a, b)| match reading {
        // usize is at most 64 bits on supported targets.
        "occurrence" => (a as u128) * right.len() as u128 == (b as u128) * left.len() as u128,
        _ => a > 0 && b > 0,
    });
    Ok(Comparison {
        same_value,
        same_trace: reading == "set" && same_value,
    })
}

/// Select one original position. Never apply Calling to the input first.
/// The caller controls eligibility, order, and the state of the generator.
pub fn sample<T: Ord>(
    reading: &str,
    keys: &[T],
    draw: impl FnMut(usize) -> usize,
) -> Result<usize, String> {
    validate(reading, keys.len())?;
    if reading == "set" {
        return Err("a membership test has no random draw".into());
    }
    choose(keys, reading, draw)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn calling_is_relative_to_the_observation() {
        let (xs, ys) = (b"AAB", b"AB");
        assert_eq!(
            compare("set", xs, ys).unwrap(),
            Comparison {
                same_value: true,
                same_trace: true
            }
        );
        assert_eq!(
            compare("occurrence", xs, ys).unwrap(),
            Comparison {
                same_value: false,
                same_trace: false
            }
        );
        assert_eq!(mass("occurrence", xs, &b'A').unwrap(), (2, 3));
        assert_eq!(mass("occurrence", ys, &b'A').unwrap(), (1, 2));
        assert_eq!(mass("set", xs, &b'A').unwrap(), (1, 1));
        assert_eq!(mass("group", xs, &b'A').unwrap(), (1, 2));
        for (mode, l, r) in [
            ("group", &xs[..], &ys[..]),
            ("occurrence", b"AA", b"A"),
            ("occurrence", b"ABAB", b"AB"),
            ("occurrence", b"AB", b"BA"),
        ] {
            assert_eq!(
                compare(mode, l, r).unwrap(),
                Comparison {
                    same_value: true,
                    same_trace: false
                }
            );
        }
        assert!(!compare("set", b"AA", b"AB").unwrap().same_value);
        assert!(!compare("group", b"AA", b"AB").unwrap().same_value);
    }

    #[test]
    fn group_trace_keeps_singleton_draw_and_original_position() {
        for (key, rank, bound, position) in [(0, 0, 2, 0), (0, 1, 2, 2), (1, 0, 1, 1)] {
            let mut expected = [(2, key), (bound, rank)].into_iter();
            let actual = sample("group", b"ABA", |n| {
                let (size, i) = expected.next().unwrap();
                assert_eq!(n, size);
                i
            })
            .unwrap();
            assert_eq!(actual, position);
            assert_eq!(expected.next(), None);
        }
        for mode in ["set", "unknown"] {
            assert!(sample(mode, b"AB", |_| panic!()).is_err());
        }
        assert!(compare("set", b"", b"").unwrap().same_value);
        for mode in ["group", "occurrence", "unknown"] {
            assert!(compare(mode, b"", b"").is_err());
            assert!(mass(mode, b"", &b'A').is_err());
        }
    }

    #[test]
    fn every_binary_population_of_length_one_through_six() {
        let mut words = Vec::new();
        for len in 1..=6 {
            for bits in 0..(1 << len) {
                words.push(
                    (0..len)
                        .map(|i| ((bits >> i) & 1) as u8)
                        .collect::<Vec<_>>(),
                );
            }
        }
        for a in &words {
            for b in &words {
                for mode in ["set", "occurrence", "group"] {
                    let c = compare(mode, a, b).unwrap();
                    let eq = [0, 1]
                        .iter()
                        .all(|v| mass(mode, a, v).unwrap() == mass(mode, b, v).unwrap());
                    assert_eq!(c.same_value, eq);
                    assert_eq!(c.same_trace, if mode == "set" { eq } else { a == b });
                }
            }
        }
    }
}
