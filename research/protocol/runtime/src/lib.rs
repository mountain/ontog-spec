//! P0 execution only. The caller supplies an approved sequence, never a proof.
//! Wire and object adapters use the same R0 form on entry and exit.
use ontog_r0::Schema;
use std::borrow::Cow;

enum Port {
    Wire,
    Annotated,
    Object,
}

/// A ticket is one byte. Keep first positions in input order, without a draw.
pub fn contract(keys: &[u8]) -> Vec<u8> {
    let mut seen = [false; 256];
    let mut out = Vec::new();
    for &key in keys {
        if !std::mem::replace(&mut seen[usize::from(key)], true) {
            out.push(key);
        }
    }
    out
}

/// Execute a list operation without initializing the R0 profile.
pub fn execute_tickets(ops: &[&str], input: &[u8]) -> Result<Vec<u8>, String> {
    let mut data = Cow::Borrowed(input);
    for &op in ops {
        if op != "contract" {
            return Err(format!("unknown ticket operation {op}"));
        }
        data = Cow::Owned(contract(&data));
    }
    Ok(data.into_owned())
}

/// Exact comparison, including all whitespace. Empty fields and wildcards
/// denote no input. The approved plan lists complete ASCII populations.
pub fn listed(allowed: &str, input: &[u8]) -> bool {
    !input.is_empty()
        && input.is_ascii()
        && !input.contains(&b'*')
        && allowed.split(',').any(|field| field.as_bytes() == input)
}

/// Execute on one resident byte slice. Leading `write` accepts an object
/// encoded in the given form. Empty operations are byte identity. For
/// tickets, select form `-`. No generator or proof machinery is involved.
pub fn execute(s: &Schema, form: &str, ops: &[&str], input: &[u8]) -> Result<Vec<u8>, String> {
    if form == "-" {
        return execute_tickets(ops, input);
    }
    let mut data = Cow::Borrowed(input);

    // An R0 row stream can stay deferred until its sole consumer. The port
    // determines whether exceptional spellings are still accessible. This
    // lets read/restore and read/forget/write run one record at a time.
    use Port::*;
    let mut port = if ops.first() == Some(&"write") {
        Object
    } else {
        Wire
    };
    for &op in ops {
        port = match (port, op) {
            (Wire, "read") => Annotated,
            (Annotated, "forget") => Object,
            (Object, "write") | (Annotated, "restore") => {
                data = Cow::Owned(s.convert(form, form, &data, usize::MAX, op == "restore")?);
                Wire
            }
            _ => return Err(format!("unexpected operation {op}")),
        };
    }
    match port {
        Wire => Ok(data.into_owned()),
        Annotated => s.convert(form, form, &data, usize::MAX, true),
        Object => s.convert(form, form, &data, usize::MAX, false),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ticket_filter_compares_entire_input() {
        let allowed = "AAABBB,AABB,AB";
        for b in [b"AAABBB".as_slice(), b"AABB", b"AB"] {
            assert!(listed(allowed, b));
        }
        for b in [
            b"A".as_slice(),
            b"AAB",
            b"AB\n",
            b" AB",
            b"AB,",
            b"",
            b"AB\0",
            b"\xff",
        ] {
            assert!(!listed(allowed, b));
        }
        assert!(!listed("*", b"AAB"));
        assert!(!listed("*", b"*"));
    }

    #[test]
    fn byte_identity_and_ticket_order() {
        let s = Schema::builtin().unwrap();
        assert_eq!(execute(&s, "source", &[], b"\xff").unwrap(), b"\xff");
        for (input, expected) in [
            (b"AAB".as_slice(), b"AB".as_slice()),
            (b"BABA", b"BA"),
            (b"", b""),
        ] {
            assert_eq!(execute(&s, "-", &[], input).unwrap(), input);
            assert_eq!(execute(&s, "-", &["contract"], input).unwrap(), expected);
            assert_eq!(
                execute(&s, "-", &["contract", "contract"], input).unwrap(),
                expected
            );
        }
    }

    #[test]
    fn forgotten_spelling_cannot_be_restored() {
        let s = Schema::builtin().unwrap();
        for ops in [
            &["restore"][..],
            &["read", "write"],
            &["read", "forget", "restore"],
            &["read", "forget", "forget"],
            &["read", "restore", "write"],
            &["read", "read"],
            &["contract"],
            &["guess"],
        ] {
            assert!(execute(&s, "source", ops, b"abc").is_err());
        }
        assert!(execute(&s, "-", &["read"], b"AB").is_err());
        assert!(execute(&s, "weather-csv", &["read"], b"broken").is_err());
    }
}
