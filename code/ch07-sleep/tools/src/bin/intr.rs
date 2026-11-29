//! intr: block in read(2) on an empty /dev/rlog and let SIGALRM arrive after
//! one second, once with SA_RESTART and once without.
//! Usage: intr restart|norestart [DEVICE]
use std::fs::File;
use std::io::Read;
use std::time::Instant;

extern "C" {
    fn signal(sig: i32, handler: extern "C" fn(i32)) -> usize;
    fn siginterrupt(sig: i32, flag: i32) -> i32;
    fn alarm(secs: u32) -> u32;
}
const SIGALRM: i32 = 14;

extern "C" fn on_alarm(_: i32) {
    // Only async-signal-safe work here: a write(2) through std would lock.
    let msg = b"  (SIGALRM handler ran)\n";
    extern "C" {
        fn write(fd: i32, buf: *const u8, n: usize) -> isize;
    }
    // SAFETY: write(2) is async-signal-safe; msg is a valid buffer.
    unsafe { write(2, msg.as_ptr(), msg.len()) };
}

fn main() {
    let mode = std::env::args().nth(1).unwrap_or("norestart".into());
    let dev = std::env::args().nth(2).unwrap_or("/dev/rlog".into());
    // SAFETY: installing a handler that only calls write(2).
    unsafe {
        signal(SIGALRM, on_alarm); // glibc's signal() sets SA_RESTART
        if mode == "norestart" {
            siginterrupt(SIGALRM, 1); // clears SA_RESTART
        }
        alarm(1);
    }
    let mut f = File::open(&dev).expect("open");
    let mut buf = vec![0u8; 512];
    let t = Instant::now();
    let r = f.read(&mut buf);
    let ms = t.elapsed().as_millis();
    match r {
        Ok(n) => print!(
            "{mode}: read = {n} after {ms} ms: {}",
            String::from_utf8_lossy(&buf[..n])
        ),
        Err(e) => println!("{mode}: read = -1 after {ms} ms, {e}"),
    }
}
