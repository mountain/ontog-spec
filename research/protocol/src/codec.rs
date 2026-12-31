//! Certificate for an abstract R0 row stream. X is a whole ordered value,
//! Y and Z are spelling witnesses relative to X. There is no parser axiom.
pub const BASIS: &str = include_str!("../proofs/codec.mm");

#[derive(Clone, Copy, PartialEq, Eq)]
enum Spelling {
    Y,
    Z,
    Standard,
    Other,
}
use Spelling::*;
impl Spelling {
    fn token(self) -> &'static str {
        match self {
            Y => "pY",
            Z => "pZ",
            Standard => "pstd",
            Other => "palt",
        }
    }
    fn proof(self) -> &'static str {
        match self {
            Y => "py",
            Z => "pz",
            Standard => "p-std",
            Other => "p-alt",
        }
    }
}
#[derive(Clone, Copy, PartialEq, Eq)]
enum Output {
    Object,
    Wire(Spelling),
    Note(Spelling),
}
use Output::*;
impl Output {
    fn syntax(self) -> String {
        match self {
            Object => "px p-obj".into(),
            Wire(w) => format!("px {} p-wire", w.proof()),
            Note(w) => format!("px {} p-note", w.proof()),
        }
    }
}
struct Run {
    term: String,
    syntax: String,
    value: Output,
    proof: String,
}
fn run(domain: &str, ops: &[&str], by: &str, w: Spelling) -> Result<Run, String> {
    let (term, value, proof) = match domain {
        "wire" => (
            format!("pwire pX {}", w.token()),
            Wire(w),
            format!("px {} p-input-wire", w.proof()),
        ),
        "object" => ("pobj pX".into(), Object, "px p-input-object".to_string()),
        _ => return Err("non-codec domain".into()),
    };
    let mut r = Run {
        term,
        syntax: value.syntax(),
        value,
        proof,
    };
    let extra: &[&str] = match (domain, by) {
        ("wire", "decoded") => &["read", "forget"],
        ("wire", "bytes") | ("object", "value") => &[],
        _ => return Err("unknown projection".into()),
    };
    for &op in ops.iter().chain(extra) {
        let (next, args) = match (r.value, op) {
            (Wire(s), "read") => (Note(s), format!("px {}", s.proof())),
            (Note(s), "forget") => (Object, format!("px {}", s.proof())),
            (Note(s), "restore") => (Wire(s), format!("px {}", s.proof())),
            (Object, "write") => (Wire(Standard), "px".to_string()),
            _ => return Err("incompatible codec step".into()),
        };
        r.proof = format!("{args} {} {} p-ev-{op}", r.syntax, r.proof);
        r.syntax.push_str(&format!(" p-{op}"));
        r.term = format!("p{op} {}", r.term);
        r.value = next;
    }
    Ok(r)
}
pub fn certify(
    label: &str,
    domain: &str,
    by: &str,
    independent: bool,
    left: &[&str],
    right: &[&str],
) -> Result<(bool, String), String> {
    let f = |s| run(domain, left, by, s);
    let g = |s| run(domain, right, by, s);
    let (a, b) = (f(Y)?, g(if independent { Z } else { Y })?);
    if a.value == b.value {
        return Ok((
            true,
            format!(
                "{label} $p peq {} {} $= {} {} {} {} {} p-same $.\n",
                a.term,
                b.term,
                a.syntax,
                b.syntax,
                a.value.syntax(),
                a.proof,
                b.proof
            ),
        ));
    }
    // Use one actual contrast instead of claiming all inputs differ.
    let a = f(if independent && b.value == Wire(Z) {
        Standard
    } else {
        Other
    })?;
    let b = g(Other)?;
    let direct = |a: &Run, b: &Run| {
        format!(
            "px {} {} {} {} p-separate",
            a.syntax, b.syntax, a.proof, b.proof
        )
    };
    let proof = match (a.value, b.value) {
        (Wire(Standard), Wire(Other)) => direct(&a, &b),
        (Wire(Other), Wire(Standard)) => {
            format!("{} {} {} p-swap", b.syntax, a.syntax, direct(&b, &a))
        }
        _ => return Err("missing distinct spellings".into()),
    };
    Ok((
        false,
        format!("{label} $p papart {} {} $= {proof} $.\n", a.term, b.term),
    ))
}
