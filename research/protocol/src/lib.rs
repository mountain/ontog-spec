//! Compile relations into obligations. This crate produces proposals, never
//! authorization. Only the separate checked build selects runtime entries.
mod codec;
mod mass;
pub mod profile;
use ontog_form::{
    schema::Schema as Forms,
    term::{parse, T},
};
use ontog_r0::Schema;
use ontog_runtime::{execute, execute_tickets};
use profile::{Entry, Goal};
use std::fmt::Write;
pub const PREFIX: &str = include_str!("../proofs/forms.mm");
pub type Result<T> = std::result::Result<T, String>;

pub struct Proposal {
    pub obligations: String,
    pub bindings: String,
    pub database: String,
    pub examples: String,
}
impl Proposal {
    pub fn files(&self) -> [(&'static str, &str); 4] {
        [
            ("obligations.tsv", &self.obligations),
            ("bindings.tsv", &self.bindings),
            ("protocol.mm", &self.database),
            ("examples.tsv", &self.examples),
        ]
    }
}

fn trials(s: &Schema, form: &str) -> Result<Vec<Vec<u8>>> {
    let weather = include_bytes!("../../r0/examples/weather.csv");
    let places = include_bytes!("../../r0/examples/places.csv");
    let variants = include_bytes!("../../r0/examples/variants.csv");
    Ok(match form {
        "weather-csv" => vec![
            variants.to_vec(),
            weather.to_vec(),
            b"hangzhou,clear,0,23".to_vec(),
            vec![],
        ],
        "places-csv" => vec![places.to_vec(), b"p,\"x,y\",zh,en\r\n".to_vec()],
        "brief-zh" => weather
            .split_inclusive(|b| *b == 10)
            .map(|line| s.convert("weather-csv", "brief-zh", line, 1, false))
            .collect::<Result<Vec<_>>>()?,
        "source" => vec![
            include_bytes!("../../../lsp/fixtures/unfinished-table.ontog").to_vec(),
            b"\xef\xbb\xbf# hi\r\n\xff{unfinished:".to_vec(),
            vec![],
        ],
        _ => return Err("no R0 fixtures".into()),
    })
}
// Executable bridge for selected real forms. Compare object fields by R0 row
// equality, which deliberately does not compare lexeme annotations.
fn replay(s: &Schema, e: &Entry, g: &Goal, label: &str, out: &mut String) -> Result<bool> {
    let mut same = true;
    for (i, input) in trials(s, e.form)?.iter().enumerate() {
        let canonical = s.convert(e.form, e.form, input, usize::MAX, false)?;
        let original = s.read(e.form, input)?;
        if original != s.read(e.form, &canonical)? {
            return Err("R0 fixture lost data".into());
        }
        let left_input = if g.independent || e.kind == "object" {
            &canonical
        } else {
            input
        };
        let right_input = if e.kind == "object" {
            &canonical
        } else {
            input
        };
        let mut pairs = vec![(left_input, right_input)];
        if g.independent {
            pairs.push((right_input, left_input));
            pairs.push((input, input));
        }
        for (j, (a, b)) in pairs.into_iter().enumerate() {
            let l = execute(s, e.form, &g.left, a)?;
            let r = execute(s, e.form, &g.right, b)?;
            let object = s.read(e.form, &l)? == s.read(e.form, &r)?;
            let surface = l == r;
            same &= if g.by == "bytes" { surface } else { object };
            writeln!(
                out,
                "{label}\t{}\t{i}\t{j}\t{}\t{}\t{object}\t{surface}",
                e.form,
                l.len(),
                r.len()
            )
            .unwrap();
        }
    }
    Ok(same)
}
fn form(xs: &str) -> Result<T> {
    parse(&xs.to_ascii_lowercase())
}

pub fn issue(entries: &[Entry]) -> Result<Proposal> {
    let s = Schema::builtin()?;
    let mut goals = vec![];
    let mut certificates = String::new();
    let mut obligations =
        "label\tentry\tdomain\tfunction\tprotocol\tlaw\tobservation\tcase\tresult\n".to_string();
    let mut bindings = "entry\tfunction\tprotocol\tdomain\tops\tobligations\tfailed\n".to_string();
    let mut fixtures =
        "label\tform\tfixture\tpair\tleft_bytes\tright_bytes\tfields_equal\tbytes_equal\n"
            .to_string();
    let mut index = 0;
    for e in entries {
        let start = index;
        let mut failed = 0;
        for g in &e.goals {
            for &case in &e.samples {
                index += 1;
                let label = format!("o{index}");
                let valid = if e.kind == "tickets" {
                    // A law may apply the entry again only on its declared domain.
                    if g.left.len().max(g.right.len()) > e.ops.len() {
                        let next = execute_tickets(&e.ops, case.as_bytes())?;
                        if !e.samples.iter().any(|s| s.as_bytes() == next) {
                            return Err(format!("{} is not closed under {}", e.domain, e.function));
                        }
                    }
                    let l = String::from_utf8(execute_tickets(&g.left, case.as_bytes())?)
                        .map_err(|e| e.to_string())?;
                    let r = String::from_utf8(execute_tickets(&g.right, case.as_bytes())?)
                        .map_err(|e| e.to_string())?;
                    if g.by == "set" {
                        goals.push((label.clone(), form(&l)?, form(&r)?));
                        if !ontog_form::choice::compare("set", l.as_bytes(), r.as_bytes())?
                            .same_value
                        {
                            return Err("membership failure".into());
                        }
                        true
                    } else {
                        let (ok, proof) = mass::certify(&label, g.by, &l, &r)?;
                        let c =
                            ontog_form::choice::compare("occurrence", l.as_bytes(), r.as_bytes())?;
                        if (if g.by == "mass" {
                            c.same_value
                        } else {
                            c.same_trace
                        }) != ok
                        {
                            return Err("F0 discrepancy".into());
                        }
                        certificates.push_str(&proof);
                        ok
                    }
                } else {
                    let (ok, proof) =
                        codec::certify(&label, e.kind, g.by, g.independent, &g.left, &g.right)?;
                    let real = replay(&s, e, g, &label, &mut fixtures)?;
                    if ok != real {
                        return Err(format!(
                            "unresolved abstract / concrete contrast at {label}"
                        ));
                    }
                    certificates.push_str(&proof);
                    ok
                };
                if !valid {
                    failed += 1
                }
                writeln!(
                    obligations,
                    "{label}\t{}\t{}\t{}\t{}\t{}\t{}\t{case}\t{}",
                    e.name,
                    e.domain,
                    e.function,
                    e.protocol,
                    g.law,
                    g.observation,
                    if valid { "pass" } else { "refute" }
                )
                .unwrap()
            }
        }
        if start == index {
            return Err("no obligations".into());
        }
        writeln!(
            bindings,
            "{}\t{}\t{}\t{}\t{}\t{}\t{failed}",
            e.name,
            e.function,
            e.protocol,
            e.domain,
            e.ops.join(" "),
            index - start
        )
        .unwrap()
    }
    let mut db = [PREFIX, codec::BASIS, mass::BASIS].concat();
    if !goals.is_empty() {
        let f0 = Forms::builtin()?.prove(&goals)?;
        db.push_str(
            f0.db
                .strip_prefix(PREFIX)
                .ok_or("unrecognized F0 foundation")?,
        );
    }
    db.push_str(&certificates);
    Ok(Proposal {
        obligations,
        bindings,
        database: db,
        examples: fixtures,
    })
}
