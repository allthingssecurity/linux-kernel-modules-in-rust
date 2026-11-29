//! pollcheck: ask poll(2) and epoll whether a device has data, with a
//! 2-second timeout. Usage: pollcheck DEVICE [end]
//! "end" seeks to the end first (for /dev/kmsg, so nothing is pending).
use std::fs::OpenOptions;
use std::io::{Error, Read};
use std::os::fd::AsRawFd;
use std::os::unix::fs::OpenOptionsExt;
use std::time::Instant;

#[repr(C)]
struct PollFd {
    fd: i32,
    events: i16,
    revents: i16,
}
#[repr(C, packed)]
struct EpollEvent {
    events: u32,
    data: u64,
}
extern "C" {
    fn poll(fds: *mut PollFd, n: u64, timeout_ms: i32) -> i32;
    fn epoll_create1(flags: i32) -> i32;
    fn epoll_ctl(ep: i32, op: i32, fd: i32, ev: *mut EpollEvent) -> i32;
    fn lseek(fd: i32, off: i64, whence: i32) -> i64;
}
const POLLIN: i16 = 0x1;
const POLLOUT: i16 = 0x4;
const EPOLL_CTL_ADD: i32 = 1;
const O_NONBLOCK: i32 = 0o4000;

fn main() {
    let dev = std::env::args().nth(1).unwrap_or("/dev/rlog".into());
    let end = std::env::args().nth(2).is_some_and(|a| a == "end");
    let mut f = OpenOptions::new()
        .read(true)
        .custom_flags(O_NONBLOCK)
        .open(&dev)
        .expect("open");
    let fd = f.as_raw_fd();
    if end {
        // SAFETY: lseek on our own descriptor; SEEK_END = 2.
        unsafe { lseek(fd, 0, 2) };
    }
    let mut p = PollFd {
        fd,
        events: POLLIN,
        revents: 0,
    };
    let t = Instant::now();
    // SAFETY: one valid pollfd.
    let r = unsafe { poll(&mut p, 1, 2000) };
    let names = [(POLLIN, "POLLIN"), (POLLOUT, "POLLOUT")];
    let set: Vec<&str> = names
        .iter()
        .filter(|(b, _)| p.revents & b != 0)
        .map(|(_, n)| *n)
        .collect();
    println!(
        "{dev}: poll = {r} after {} ms, revents {:#x} {:?}",
        t.elapsed().as_millis(),
        p.revents,
        set
    );
    let mut buf = vec![0u8; 8192];
    match f.read(&mut buf) {
        Ok(n) => println!("{dev}: read = {n}"),
        Err(e) => println!("{dev}: read = -1, {e}"),
    }
    // SAFETY: plain epoll calls on descriptors we own.
    unsafe {
        let ep = epoll_create1(0);
        let mut ev = EpollEvent {
            events: POLLIN as u32,
            data: 0,
        };
        let r = epoll_ctl(ep, EPOLL_CTL_ADD, fd, &mut ev);
        if r < 0 {
            println!("{dev}: epoll_ctl(ADD) = -1, {}", Error::last_os_error());
        } else {
            println!("{dev}: epoll_ctl(ADD) = {r}");
        }
    }
}
