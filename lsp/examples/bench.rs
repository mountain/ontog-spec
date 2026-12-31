//! One isolated phase per process, orchestrated by tools/bench.py.
//! stderr is a measurement row. stdout is the result for independent checks.
use ontog_s0::{Document, Profile};
use std::{
    env, fs,
    hint::black_box,
    io::{self, Read, Write},
    time::Instant,
};

// Linux status is sampled outside clocks. Use a fixed buffer to avoid
// allocating a String that would itself affect the heap high-water mark.
fn memory() -> (u64, u64) {
    let mut bytes = [0; 16384];
    let n = fs::File::open("/proc/self/status")
        .unwrap()
        .read(&mut bytes)
        .unwrap();
    let raw = std::str::from_utf8(&bytes[..n]).unwrap();
    let kib = |name: &str| {
        let line = raw.lines().find_map(|s| s.strip_prefix(name)).unwrap();
        let mut fields = line.split_whitespace();
        let value = fields.next().unwrap().parse().unwrap();
        assert_eq!(fields.next(), Some("kB"));
        value
    };
    (kib("VmRSS:"), kib("VmHWM:"))
}

fn report(ns: u64, calls: usize, before: (u64, u64), held: (u64, u64)) {
    eprintln!(
        "{ns} {calls} {} {} {} {}",
        before.0, before.1, held.0, held.1
    );
}

fn warm<T>(mut operation: impl FnMut() -> T) -> T {
    let mut times = [0u64; 127];
    // Take memory readings around the first result. Subsequent repetitions
    // would otherwise reflect allocator reuse or fragmentation.
    let before = memory();
    let first = black_box(operation());
    let held = memory();
    drop(first);
    let mut elapsed = 0;
    for i in 0..times.len() {
        let start = Instant::now();
        let output = black_box(operation());
        times[i] = start.elapsed().as_nanos() as u64;
        elapsed += times[i];
        if elapsed >= 500_000 || i + 1 == times.len() {
            times[..=i].sort_unstable();
            let mid = (times[i / 2] + times[(i + 1) / 2]) / 2;
            report(mid, i + 1, before, held);
            return output;
        }
        // Destructors stay outside the next interval. Only one result lives at a time.
    }
    unreachable!()
}

fn main() -> io::Result<()> {
    let mut args = env::args().skip(1);
    let phase = args
        .next()
        .expect("profile | parse | render | export | restore");
    if phase == "profile" {
        let before = memory();
        let start = Instant::now();
        let profile = black_box(Profile::builtin().unwrap());
        let ns = start.elapsed().as_nanos() as u64;
        report(ns, 1, before, memory());
        drop(profile);
        return Ok(());
    }
    let path = args.next().expect("input file");
    let p = Profile::builtin().unwrap();
    if phase == "restore" {
        // This worker never receives the input file or a Document.
        let archive = fs::read_to_string(path)?;
        let out: Vec<u8> = warm(|| p.restore(black_box(&archive)).unwrap());
        return io::stdout().lock().write_all(&out);
    }
    let input = fs::read(path)?;
    if phase == "parse" {
        let doc: Document = warm(|| p.parse(black_box(&input)));
        drop(doc);
        return Ok(());
    }
    let doc: Document = p.parse(&input);
    match phase.as_str() {
        "render" => {
            let out: Vec<u8> = warm(|| p.render(black_box(&doc)).unwrap());
            io::stdout().lock().write_all(&out)
        }
        "export" => {
            let archive: String = warm(|| p.export(black_box(&doc)).unwrap());
            io::stdout().lock().write_all(archive.as_bytes())
        }
        _ => panic!("unknown measurement phase {phase}"),
    }
}
