//! Only names from the compile-time plan are exposed as commands.
use ontog_r0::Schema;
use ontog_runtime::{execute, execute_tickets, listed};
use std::{
    env, fs,
    io::{self, Write},
};

const APPROVED: &str = include_str!(env!("ONTOG_PLAN"));

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut args = env::args_os().skip(1);
    let (Some(name), Some(path), None) = (args.next(), args.next(), args.next()) else {
        return Err("usage: ontog-run NAME FILE".into());
    };
    let name = name.to_str().ok_or("expected a UTF-8 operation name")?;
    let mut entries = APPROVED.lines().filter_map(|line| {
        let (key, recipe) = line.split_once('\t')?;
        (key == name).then_some(recipe)
    });
    let entry = entries.next().ok_or("unknown operation")?;
    if entries.next().is_some() {
        return Err("duplicate operation name".into());
    }
    let mut fields = entry.split('\t');
    let (Some(domain), Some(form), Some(sequence), None) =
        (fields.next(), fields.next(), fields.next(), fields.next())
    else {
        return Err("malformed embedded plan".into());
    };
    let ops: Vec<_> = sequence.split_ascii_whitespace().collect();
    let output = if domain == "tickets" {
        let input = fs::read(path)?;
        if !listed(form, &input) {
            return Err("unlisted ticket population".into());
        }
        execute_tickets(&ops, &input)?
    } else {
        // The CLI transports objects as canonical bytes, including object identity.
        let ops: &[&str] = match (domain, form, ops.first().copied()) {
            (_, "-", _) => return Err("missing R0 form".into()),
            ("object", _, None) => &["write"],
            ("object", _, Some("write")) | ("wire", _, None | Some("read")) => &ops,
            _ => return Err("unexpected input domain".into()),
        };
        let input = fs::read(path)?;
        execute(&Schema::builtin()?, form, ops, &input)?
    };
    io::stdout().lock().write_all(&output)?;
    Ok(())
}
