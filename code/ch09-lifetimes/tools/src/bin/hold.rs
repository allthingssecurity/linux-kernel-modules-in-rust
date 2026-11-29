//! hold: open a file, wait until /tmp/go exists, then (unless told to only
//! close) read it once and close it. One process, no dup and no fork, so
//! the kernel log shows which single call touches the module.
//! Usage: hold PATH [read|close]
use std::fs::File;
use std::io::Read;
use std::os::fd::AsRawFd;
use std::path::Path;
use std::time::Duration;

fn main() {
    let path = std::env::args()
        .nth(1)
        .expect("usage: hold PATH [read|close]");
    let read = std::env::args().nth(2).as_deref() != Some("close");
    let mut f = File::open(&path).expect("open");
    println!("hold: {path} is open as fd {}", f.as_raw_fd());
    while !Path::new("/tmp/go").exists() {
        std::thread::sleep(Duration::from_millis(20));
    }
    if read {
        println!("hold: reading");
        let mut buf = [0u8; 512];
        match f.read(&mut buf) {
            Ok(n) => print!(
                "hold: read = {n}: {}",
                String::from_utf8_lossy(&buf[..n])
            ),
            Err(e) => println!("hold: read failed: {e}"),
        }
    }
    println!("hold: closing");
    drop(f);
    println!("hold: closed");
}
