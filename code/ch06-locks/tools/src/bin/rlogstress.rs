//! rlogstress: N writer threads each write K numbered records while one
//! thread drains /dev/rlog; then checks every line that came back.
//! Usage: rlogstress WRITERS RECORDS [DEVICE]
use std::fs::OpenOptions;
use std::io::{Read, Write};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::thread;

const PAYLOAD: usize = 64;

fn main() {
    let a: Vec<String> = std::env::args().collect();
    let writers: usize = a.get(1).map_or(4, |s| s.parse().unwrap());
    let records: u64 = a.get(2).map_or(100_000, |s| s.parse().unwrap());
    let dev = a.get(3).cloned().unwrap_or("/dev/rlog".into());
    let done = Arc::new(AtomicBool::new(false));

    // Drain what is already there; the next record written gets seq base.
    let mut base = 0u64;
    let mut f = OpenOptions::new().read(true).open(&dev).unwrap();
    let mut buf = vec![0u8; 512];
    loop {
        let n = f.read(&mut buf).unwrap();
        if n == 0 {
            break;
        }
        let line = String::from_utf8_lossy(&buf[..n]).into_owned();
        let seq = line.split(' ').next().and_then(|s| s.parse::<u64>().ok());
        base = seq.map_or(base, |s| s + 1);
    }

    let d = (done.clone(), dev.clone());
    let reader = thread::spawn(move || {
        let mut f = OpenOptions::new().read(true).open(&d.1).unwrap();
        let mut lines = Vec::new();
        let mut buf = vec![0u8; 512];
        loop {
            let finished = d.0.load(Ordering::Acquire);
            let n = f.read(&mut buf).unwrap();
            if n == 0 {
                if finished {
                    break;
                }
                thread::yield_now();
                continue;
            }
            lines.push(String::from_utf8_lossy(&buf[..n]).into_owned());
        }
        lines
    });
    let ws: Vec<_> = (0..writers)
        .map(|w| {
            let dev = dev.clone();
            thread::spawn(move || {
                let mut f = OpenOptions::new().write(true).open(dev).unwrap();
                for j in 0..records {
                    let mut r = format!("w{w} {j:010} ").into_bytes();
                    r.resize(PAYLOAD, b'a' + w as u8);
                    f.write_all(&r).unwrap();
                }
            })
        })
        .collect();
    for w in ws {
        w.join().unwrap();
    }
    done.store(true, Ordering::Release);
    let lines = reader.join().unwrap();

    let (mut bad, mut gaps, mut prev_seq) = (0u64, 0u64, None::<u64>);
    let mut last = vec![None::<u64>; writers];
    for l in &lines {
        // "seq sec.nsec pid payload\n", payload "wW JJJJJJJJJJ aaaa..."
        let f: Vec<&str> = l.trim_end().splitn(4, ' ').collect();
        let ok = f.len() == 4 && l.ends_with('\n') && f[3].len() == PAYLOAD;
        let seq = f[0].parse::<u64>().ok();
        let p: Vec<&str> = f.get(3).map_or(vec![], |s| s.split(' ').collect());
        let w = p.first().and_then(|s| s[1..].parse::<usize>().ok());
        let j = p.get(1).and_then(|s| s.parse::<u64>().ok());
        let fill = w.map(|w| (b'a' + w as u8) as char);
        let all_fill = |s: &&str| s.chars().all(|c| Some(c) == fill);
        let filled = p.get(2).is_some_and(all_fill);
        match (ok && filled, seq, w, j) {
            (true, Some(s), Some(w), Some(j)) if w < writers => {
                match prev_seq {
                    Some(p) if s <= p => bad += 1,
                    Some(p) => gaps += s - p - 1,
                    None => gaps += s - base,
                }
                prev_seq = Some(s);
                if last[w].is_some_and(|x| j <= x) {
                    bad += 1;
                }
                last[w] = Some(j);
            }
            _ => bad += 1,
        }
    }
    println!(
        "writers {writers} x {records} = {} written; read {}; \
         lost (gaps in seq) {gaps}; bad or out of order {bad}",
        writers as u64 * records,
        lines.len()
    );
}
