use ontog_form::{
    choice,
    schema::Schema,
    solve::{claims, CLAIMS},
    term::parse,
};
use std::{
    env, fs,
    io::{self, Write},
};
fn run() -> Result<(), String> {
    let mut args = env::args().skip(1).peekable();
    let read = |p: String| fs::read_to_string(p).map_err(|e| e.to_string());
    let s = if args.peek().is_some_and(|x| x == "--schema") {
        args.next();
        Schema::load(&read(args.next().ok_or("expected profile")?)?)?
    } else {
        Schema::builtin()?
    };
    let args = args.collect::<Vec<_>>();
    let args = args.iter().map(|x| x.as_str()).collect::<Vec<_>>();
    let input=match args.as_slice(){
        ["prove"]=>claims(CLAIMS)?,
        ["prove",file]=>claims(&read((*file).into())?)?,
        ["equal",a,b]=>vec![("requested".into(),parse(a)?,parse(b)?)],
        ["select",src]=>{for point in s.select(&parse(src)?){println!("{}",point?)}return Ok(())},
        ["value",src]=>{println!("{}",s.label(s.evaluate(&parse(src)?,&mut |_|None)?));return Ok(())},
        ["reverse",name]=>{for (l,r) in s.precursors(name)?{println!("{l} {r}")}return Ok(())},
        ["observe",name,a,b,key]=>{
            let left=a.split(',').collect::<Vec<_>>();let right=b.split(',').collect::<Vec<_>>();
            let m=s.reading(name)?;let c=s.observe(name,&left,&right)?;
            let (x,y)=choice::mass(m,&left,key)?;let (p,q)=choice::mass(m,&right,key)?;
            println!("{} {key} {x}/{y} -> {p}/{q} same_value={} same_trace={}",m,c.same_value,c.same_trace);
            return Ok(())
        },
        _=>return Err("ontog-form [--schema PATH] value FORM | select FORM | reverse STATE | equal LEFT RIGHT | prove [CLAIMS] | observe OBSERVER LEFT RIGHT KEY".into())
    };
    let cert = s.prove(&input)?;
    eprintln!(
        "public={} goals={} splits={} hits={} bytes={}",
        cert.public,
        cert.stats.goals,
        cert.stats.splits,
        cert.stats.hits,
        cert.db.len()
    );
    io::stdout()
        .lock()
        .write_all(cert.db.as_bytes())
        .map_err(|e| e.to_string())
}
fn main() {
    if let Err(e) = run() {
        eprintln!("{e}");
        std::process::exit(1)
    }
}
