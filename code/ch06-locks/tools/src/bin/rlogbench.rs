//! rlogbench: N threads write fixed-size records for S seconds; prints
//! writes per second and what the process cost in CPU and context switches.
//! Usage: rlogbench WRITERS SECONDS [SIZE] [DEVICE]
use std::fs::OpenOptions;
use std::io::Write;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::thread;
use std::time::{Duration, Instant};

extern "C" {
    fn getrusage(who: i32, usage: *mut [i64; 18]) -> i32;
}

/// ru_utime, ru_stime (as microseconds), ru_nvcsw, ru_nivcsw.
fn usage() -> (i64, i64, i64, i64) {
    let mut u = [0i64; 18];
    // SAFETY: struct rusage on x86-64 is two timevals and 14 longs.
    unsafe { getrusage(0, &mut u) };
    (
        u[0] * 1_000_000 + u[1],
        u[2] * 1_000_000 + u[3],
        u[16],
        u[17],
    )
}

fn main() {
    let a: Vec<String> = std::env::args().collect();
    let writers: usize = a.get(1).map_or(1, |s| s.parse().unwrap());
    let secs: u64 = a.get(2).map_or(5, |s| s.parse().unwrap());
    let size: usize = a.get(3).map_or(64, |s| s.parse().unwrap());
    let dev = a.get(4).cloned().unwrap_or("/dev/rlog".into());
    let stop = Arc::new(AtomicBool::new(false));
    let before = usage();
    let t0 = Instant::now();
    let handles: Vec<_> = (0..writers)
        .map(|i| {
            let (stop, dev) = (stop.clone(), dev.clone());
            thread::spawn(move || {
                let mut f = OpenOptions::new().write(true).open(dev).unwrap();
                let mut rec = format!("writer {i} ").into_bytes();
                rec.resize(size - 1, b'x');
                rec.push(b'\n');
                let mut n = 0u64;
                while !stop.load(Ordering::Relaxed) {
                    f.write_all(&rec).unwrap();
                    n += 1;
                }
                n
            })
        })
        .collect();
    thread::sleep(Duration::from_secs(secs));
    stop.store(true, Ordering::Relaxed);
    let total: u64 = handles.into_iter().map(|h| h.join().unwrap()).sum();
    let el = t0.elapsed().as_secs_f64();
    let after = usage();
    println!(
        "writers {writers} size {size} secs {el:.2} writes {total} \
         per_sec {:.0} user_ms {} sys_ms {} vcsw {} ivcsw {}",
        total as f64 / el,
        (after.0 - before.0) / 1000,
        (after.1 - before.1) / 1000,
        after.2 - before.2,
        after.3 - before.3
    );
}
