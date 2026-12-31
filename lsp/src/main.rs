use ontog_s0::Profile;
use std::{
    env, fs,
    io::{self, Write},
};
fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut args = env::args().skip(1);
    let help="ontog-s0 [--profile PROFILE.ontog] parse|render|stats FILE  |  restore ARCHIVE [MAX_BYTES]";
    let mut command = args.next().ok_or(help)?;
    let p = if command == "--profile" {
        let s = fs::read_to_string(args.next().ok_or(help)?)?;
        command = args.next().ok_or(help)?;
        Profile::load(&s)?
    } else {
        Profile::builtin()?
    };
    let path = args.next().ok_or(help)?;
    if command == "restore" {
        let limit = args
            .next()
            .map(|s| s.parse())
            .transpose()?
            .unwrap_or(64 * 1024 * 1024);
        if args.next().is_some() {
            return Err(help.into());
        }
        let bytes = p.restore_limited(&fs::read_to_string(path)?, limit)?;
        io::stdout().lock().write_all(&bytes)?;
        return Ok(());
    }
    if args.next().is_some() {
        return Err(help.into());
    }
    let doc = p.parse(&fs::read(path)?);
    match command.as_str() {
        "parse" => io::stdout().lock().write_all(p.export(&doc)?.as_bytes())?,
        "render" => io::stdout().lock().write_all(&p.render(&doc)?)?,
        "stats" => println!(
            concat!(
                "bytes={} pieces={} definitions={} records={} fields={} ",
                "references={} variables={} comments={} findings={}"
            ),
            doc.bytes(),
            doc.pieces().len(),
            doc.definitions.len(),
            doc.records.len(),
            doc.fields.len(),
            doc.references.len(),
            doc.variables().count(),
            doc.comments.len(),
            doc.findings.len()
        ),
        _ => return Err(help.into()),
    }
    Ok(())
}
