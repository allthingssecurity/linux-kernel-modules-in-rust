//! rlogop: one thread alternates a write and a read on /dev/rlog for S
//! seconds and times each system call. Prints the rate of each kind (calls
//! per second of time spent in that call) and its latency percentiles.
//! Usage: rlogop SECONDS [SIZE] [DEVICE]
use std::fs::OpenOptions;
use std::io::{Read, Write};
use std::time::{Duration, Instant};

/// Latencies in 10 ns buckets up to 100 us; the last bucket is "more".
struct Hist {
    b: Vec<u64>,
    n: u64,
    sum_ns: u64,
    max_ns: u64,
}

impl Hist {
    fn new() -> Hist {
        Hist { b: vec![0; 10_001], n: 0, sum_ns: 0, max_ns: 0 }
    }
    fn add(&mut self, d: Duration) {
        let ns = d.as_nanos() as u64;
        self.b[((ns / 10) as usize).min(10_000)] += 1;
        self.n += 1;
        self.sum_ns += ns;
        self.max_ns = self.max_ns.max(ns);
    }
    /// Upper edge of the bucket holding the q-th quantile, in ns.
    fn q(&self, q: f64) -> u64 {
        let want = (self.n as f64 * q).ceil() as u64;
        let mut seen = 0;
        for (i, c) in self.b.iter().enumerate() {
            seen += c;
            if seen >= want {
                return (i as u64 + 1) * 10;
            }
        }
        self.max_ns
    }
    fn show(&self, name: &str) -> String {
        format!(
            "{name}_per_sec {:.0} {name}_mean_ns {:.0} {name}_p50_ns {} \
             {name}_p99_ns {} {name}_p999_ns {} {name}_max_ns {}",
            self.n as f64 * 1e9 / self.sum_ns as f64,
            self.sum_ns as f64 / self.n as f64,
            self.q(0.5),
            self.q(0.99),
            self.q(0.999),
            self.max_ns
        )
    }
}

fn main() {
    let a: Vec<String> = std::env::args().collect();
    let secs: u64 = a.get(1).map_or(5, |s| s.parse().unwrap());
    let size: usize = a.get(2).map_or(64, |s| s.parse().unwrap());
    let dev = a.get(3).cloned().unwrap_or("/dev/rlog".into());
    let mut f = OpenOptions::new().read(true).write(true).open(dev).unwrap();
    let mut rec = b"rlogop ".to_vec();
    rec.resize(size - 1, b'x');
    rec.push(b'\n');
    let mut line = [0u8; 512];
    let (mut w, mut r) = (Hist::new(), Hist::new());
    let end = Instant::now() + Duration::from_secs(secs);
    loop {
        let t0 = Instant::now();
        if t0 >= end {
            break;
        }
        f.write_all(&rec).unwrap();
        let t1 = Instant::now();
        let n = f.read(&mut line).unwrap();
        let t2 = Instant::now();
        // /dev/null reads 0 bytes; /dev/rlog must return the record.
        assert!(n == 0 || line[n - 1] == b'\n');
        w.add(t1 - t0);
        r.add(t2 - t1);
    }
    println!("size {size} pairs {} {} {}", w.n, w.show("write"), r.show("read"));
}
