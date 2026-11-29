//! vecio: one writev(2) with two segments, then lseek(2), on /dev/rlog.
//! Usage: vecio [DEVICE]
use std::fs::OpenOptions;
use std::io::{Error, IoSlice, Read, Write};
use std::os::fd::AsRawFd;

extern "C" {
    fn lseek(fd: i32, off: i64, whence: i32) -> i64;
}

fn main() {
    let dev = std::env::args().nth(1).unwrap_or("/dev/rlog".into());
    let mut f = OpenOptions::new()
        .read(true)
        .write(true)
        .open(&dev)
        .expect("open");
    let parts = [IoSlice::new(b"two segments, "), IoSlice::new(b"one record\n")];
    let n = f.write_vectored(&parts).expect("writev");
    println!("writev of 2 segments = {n}");
    let mut buf = vec![0u8; 4096];
    let n = f.read(&mut buf).expect("read");
    print!("read = {n}: {}", String::from_utf8_lossy(&buf[..n]));
    // SAFETY: lseek on a file descriptor we own.
    let r = unsafe { lseek(f.as_raw_fd(), 0, 0) };
    if r < 0 {
        println!("lseek = -1, {}", Error::last_os_error());
    } else {
        println!("lseek = {r}");
    }
}
