//! Sampling is explicit. Reading and writing never call this function.
use std::collections::BTreeMap;

/// Return the selected position in the *eligible* rows, in input order.
/// The caller supplies uniform draws below each bound, including bound 1.
/// Group mode retains one representative and a count per distinct key.
/// It visits the chosen group's positions again, without expanding any rows.
pub fn choose<T: Ord>(
    keys: &[T],
    mode: &str,
    mut draw: impl FnMut(usize) -> usize,
) -> Result<usize, String> {
    if keys.is_empty() {
        return Err("no eligible occurrence".into());
    }
    let mut pick = |n| {
        let i = draw(n);
        (i < n)
            .then_some(i)
            .ok_or_else(|| format!("draw {i} outside 0..{n}"))
    };
    match mode {
        "occurrence" => pick(keys.len()),
        "group" => {
            let mut index = BTreeMap::new();
            let mut groups = Vec::new();
            for (i, key) in keys.iter().enumerate() {
                let j = index.entry(key).or_insert_with(|| {
                    groups.push((i, 0usize));
                    groups.len() - 1
                });
                groups[*j].1 += 1;
            }
            let (first, count) = groups[pick(groups.len())?];
            let mut rank = pick(count)?;
            if rank == 0 {
                return Ok(first);
            }
            for i in first + 1..keys.len() {
                if keys[i] == keys[first] {
                    rank -= 1;
                    if rank == 0 {
                        return Ok(i);
                    }
                }
            }
            Err("inconsistent key ordering".into())
        }
        _ => Err(format!("unknown choice {mode}")),
    }
}

#[cfg(test)]
mod tests {
    use super::choose;

    #[test]
    fn first_appearance_and_interleaved_duplicates() {
        let keys = ["z", "a", "z", "b", "a"];
        for (position, group, rank, size) in [
            (0, 0, 0, 2),
            (1, 1, 0, 2),
            (2, 0, 1, 2),
            (3, 2, 0, 1),
            (4, 1, 1, 2),
        ] {
            let mut choices = [(3, group), (size, rank)].into_iter();
            let i = choose(&keys, "group", |n| {
                let (expected, i) = choices.next().unwrap();
                assert_eq!(n, expected);
                i
            });
            assert!(choices.next().is_none());
            assert_eq!(i, Ok(position));
            assert_eq!(
                choose(&keys, "occurrence", |n| {
                    assert_eq!(n, keys.len());
                    position
                }),
                Ok(position)
            );
        }
    }

    #[test]
    fn no_retry_and_no_implicit_draws() {
        assert!(choose::<u8>(&[], "group", |_| panic!()).is_err());
        assert!(choose(&[1], "unknown", |_| panic!()).is_err());
        for mode in ["group", "occurrence"] {
            let mut calls = 0;
            assert!(choose(&[1], mode, |bound| {
                calls += 1;
                bound
            })
            .is_err());
            assert_eq!(calls, 1);
            let mut bounds = vec![];
            assert_eq!(
                choose(&[1], mode, |n| {
                    bounds.push(n);
                    0
                }),
                Ok(0)
            );
            assert_eq!(bounds, vec![1; if mode == "group" { 2 } else { 1 }]);
        }
    }
}
