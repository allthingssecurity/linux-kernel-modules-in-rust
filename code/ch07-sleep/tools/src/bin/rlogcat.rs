//! rlogcat: print rlog's records. Without -f it drains what is there and
//! stops (O_NONBLOCK, EAGAIN means done); with -f it follows like tail -f.
//! Gaps in the sequence numbers are printed as lost records.
//! Usage: rlogcat [-f] [DEVICE]
use std::fs::OpenOptions;
use std::io::{ErrorKind, Read};
use std::os::unix::fs::OpenOptionsExt;

const O_NONBLOCK: i32 = 0o4000;

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let follow = args.iter().any(|a| a == "-f");
    let dev = args.iter().find(|a| *a != "-f").cloned();
    let dev = dev.unwrap_or("/dev/rlog".into());
    let flags = if follow { 0 } else { O_NONBLOCK };
    let mut f = OpenOptions::new()
        .read(true)
        .custom_flags(flags)
        .open(&dev)
        .expect("open");
    let mut buf = vec![0u8; 512];
    let mut next: Option<u64> = None;
    loop {
        let n = match f.read(&mut buf) {
            Ok(0) => break,
            Ok(n) => n,
            Err(e) if e.kind() == ErrorKind::WouldBlock => break,
            Err(e) if e.kind() == ErrorKind::Interrupted => continue,
            Err(e) => panic!("read: {e}"),
        };
        let line = String::from_utf8_lossy(&buf[..n]);
        let seq = line.split(' ').next().and_then(|s| s.parse::<u64>().ok());
        if let (Some(want), Some(got)) = (next, seq) {
            if got > want {
                println!("-- {} records lost --", got - want);
            }
        }
        next = seq.map(|s| s + 1);
        print!("{line}");
    }
}
