//! One isolated phase per process, orchestrated by tools/bench.py.
//! Timings on stderr. Verify the last result after stopping the clock.
use ontog_r0::Schema;
use std::{env, fs, hint::black_box, io::Read, time::Instant};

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

fn main() {
    let args = env::args().collect::<Vec<_>>();
    let phase = args[1].as_str();
    if phase == "startup" {
        let before = memory();
        let start = Instant::now();
        let p = black_box(Schema::builtin().unwrap());
        report(start.elapsed().as_nanos() as u64, 1, before, memory());
        drop(p);
        return;
    }
    let input = fs::read(&args[2]).unwrap();
    let (from, to) = (&args[3], &args[4]);
    if phase == "s0" {
        let p = ontog_s0::Profile::builtin().unwrap();
        let output = warm(|| p.render(&p.parse(black_box(&input))).unwrap());
        assert_eq!(output, input);
        return;
    }
    let p = Schema::builtin().unwrap();
    let input = black_box(&input);
    match phase {
        "first" | "visit" => {
            let max = if phase == "first" { 1 } else { usize::MAX };
            let consumed = warm(|| {
                p.visit(from, input, max, |row| {
                    black_box(row);
                    Ok(())
                })
                .unwrap()
            });
            if max != 1 {
                assert_eq!(consumed, input.len());
            } else {
                assert!(consumed <= input.len());
            }
        }
        "read" => {
            let rows = warm(|| p.read(from, input).unwrap());
            assert_eq!(&p.write(from, &rows, true).unwrap(), input);
        }
        "write" => {
            let rows = p.read(from, input).unwrap();
            let output = warm(|| p.write(from, black_box(&rows), true).unwrap());
            assert_eq!(&output, input);
        }
        "project" => {
            let rows = p.read(from, input).unwrap();
            let output = warm(|| p.write(to, black_box(&rows), false).unwrap());
            assert_eq!(p.read(to, &output).unwrap(), rows);
        }
        "roundtrip" => {
            let output = warm(|| p.convert(from, from, input, usize::MAX, true).unwrap());
            assert_eq!(&output, input);
        }
        "convert" => {
            let output = warm(|| p.convert(from, to, input, usize::MAX, false).unwrap());
            assert_eq!(
                &p.convert(to, from, &output, usize::MAX, false).unwrap(),
                input
            );
        }
        _ => panic!("unknown phase"),
    }
}
