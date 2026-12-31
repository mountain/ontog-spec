//! One mode per process. No approved plan or certifier is needed to compare
//! library execution on fixed operation sequences against R0 conversion.
use ontog_r0::Schema;
use ontog_runtime::execute;
use std::{
    env, fs,
    hint::black_box,
    io::{Read, Write},
    time::Instant,
};

fn hwm() -> usize {
    let mut buf = [0u8; 16384];
    let n = fs::File::open("/proc/self/status")
        .unwrap()
        .read(&mut buf)
        .unwrap();
    std::str::from_utf8(&buf[..n])
        .unwrap()
        .lines()
        .find_map(|l| l.strip_prefix("VmHWM:"))
        .unwrap()
        .split_whitespace()
        .next()
        .unwrap()
        .parse()
        .unwrap()
}

fn measure(mut run: impl FnMut() -> Vec<u8>) -> (u128, usize, u128, usize, usize, Vec<u8>) {
    let t = Instant::now();
    let first = black_box(run());
    let first_ns = t.elapsed().as_nanos();
    let first_kib = hwm();
    drop(first);
    let mut times = [0; 127];
    let mut elapsed = 0;
    for i in 0..times.len() {
        let t = Instant::now();
        let result = black_box(run());
        times[i] = t.elapsed().as_nanos();
        elapsed += times[i];
        if elapsed >= 500_000 || i + 1 == times.len() {
            let peak = hwm();
            times[..=i].sort_unstable();
            let ns = (times[i / 2] + times[(i + 1) / 2]) / 2;
            return (first_ns, first_kib, ns, i + 1, peak, result);
        }
    }
    unreachable!()
}

fn main() {
    let args: Vec<_> = env::args().collect();
    let (mode, form, input) = (
        args[1].as_str(),
        args[2].as_str(),
        fs::read(&args[3]).unwrap(),
    );
    if mode == "brief" {
        let out = Schema::builtin()
            .unwrap()
            .convert("weather-csv", form, &input, 1, false)
            .unwrap();
        std::io::stdout().write_all(&out).unwrap();
        return;
    }
    let (ops, keep): (&[&str], bool) = match args[4].as_str() {
        "restore" => (&["read", "restore"], true),
        "canonical" => (&["read", "forget", "write"], false),
        _ => panic!("unknown workload"),
    };
    let resident = hwm();
    let t = Instant::now();
    let schema = black_box(Schema::builtin().unwrap());
    let setup = t.elapsed().as_nanos();
    let prepared = hwm();
    let direct = || {
        schema
            .convert(
                black_box(form),
                black_box(form),
                black_box(&input),
                usize::MAX,
                black_box(keep),
            )
            .unwrap()
    };
    let runtime = || execute(&schema, black_box(form), black_box(ops), black_box(&input)).unwrap();
    let (first, first_peak, warm, calls, peak, out) = match mode {
        "r0" => measure(direct),
        "runtime" => measure(runtime),
        _ => panic!("unknown mode"),
    };
    // Independent byte checks and output destruction are out of the clock.
    if keep {
        assert_eq!(out, input);
    }
    if mode == "r0" {
        assert_eq!(out, runtime())
    } else {
        assert_eq!(out, direct())
    }
    println!(
        "{resident} {setup} {prepared} {first} {first_peak} {warm} {calls} {peak} {}",
        out.len()
    );
}
