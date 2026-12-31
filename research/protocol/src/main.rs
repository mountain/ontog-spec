use ontog_protocol::{issue, profile::Profile};
use std::{env, fs, path::Path};
fn run() -> Result<(), String> {
    let args: Vec<_> = env::args().skip(1).collect();
    let [mode, source, rest @ ..] = args.as_slice() else {
        return Err("inspect PROFILE | issue PROFILE NEW-DIR".into());
    };
    let text = fs::read_to_string(source).map_err(|e| e.to_string())?;
    // Static listing reads the table structure alone. No function expansion,
    // proof search, verifier, or execution of the input program.
    if mode == "inspect" && rest.is_empty() {
        let d = ontog_s0::Profile::builtin()?.parse(text.as_bytes());
        for def in &d.definitions {
            println!(
                "{}.{}",
                &text[def.name.0..def.name.1],
                &text[def.kind.0..def.kind.1]
            )
        }
        println!("{} records, {} findings", d.records.len(), d.findings.len());
        return Ok(());
    }
    if mode != "issue" || rest.len() != 1 {
        return Err("inspect PROFILE | issue PROFILE NEW-DIR".into());
    }
    let profile = Profile::load(&text)?;
    let entries = profile.entries()?;
    let proposal = issue(&entries)?;
    let dir = Path::new(&rest[0]);
    fs::create_dir(dir).map_err(|e| e.to_string())?;
    for (name, content) in proposal.files() {
        fs::write(dir.join(name), content).map_err(|e| e.to_string())?
    }
    print!("{}", proposal.bindings);
    Ok(())
}
fn main() {
    if let Err(e) = run() {
        eprintln!("{e}");
        std::process::exit(1)
    }
}
