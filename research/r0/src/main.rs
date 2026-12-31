use ontog_r0::Schema;
use std::{
    env, fs,
    io::{self, Write},
};
fn main() -> Result<(), Box<dyn std::error::Error>> {
    let usage = "ontog-r0 [--schema PATH] convert FROM TO FILE [--limit ROWS] [--canonical]";
    let mut args = env::args().skip(1).peekable();
    let schema = if args.peek().is_some_and(|s| s == "--schema") {
        args.next();
        Schema::load(&fs::read_to_string(args.next().ok_or(usage)?)?)?
    } else {
        Schema::builtin()?
    };
    if args.next().as_deref() != Some("convert") {
        return Err(usage.into());
    }
    let from = args.next().ok_or(usage)?;
    let to = args.next().ok_or(usage)?;
    let file = args.next().ok_or(usage)?;
    let mut limit = usize::MAX;
    let mut preserve = true;
    while let Some(arg) = args.next() {
        match arg.as_str() {
            "--limit" => limit = args.next().ok_or(usage)?.parse()?,
            "--canonical" => preserve = false,
            _ => return Err(usage.into()),
        }
    }
    let bytes = schema.convert(&from, &to, &fs::read(file)?, limit, preserve)?;
    io::stdout().lock().write_all(&bytes)?;
    Ok(())
}
