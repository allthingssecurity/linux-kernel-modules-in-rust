//! rlogctl: rlog's control plane from user space, through ioctl(2).
//! Usage: rlogctl stats | clear | limit N | badcmd | badptr | ro-clear
//! The ioctl numbers and the struct repeat rlog/rlog_uapi.rs.
use std::fs::{File, OpenOptions};
use std::io::Error;
use std::os::fd::AsRawFd;

#[repr(C)]
#[derive(Default, Debug)]
struct RlogStats {
    written: u64,
    overwritten: u64,
    cleared: u64,
    in_ring: u32,
    limit: u32,
    slots: u32,
    readers_waiting: u32,
}
const _: () = assert!(std::mem::size_of::<RlogStats>() == 40);

// The kernel's _IOC encoding (asm-generic/ioctl.h): nr in bits 0-7, type
// in bits 8-15, size in bits 16-29, direction in bits 30-31.
const fn ioc(dir: u64, nr: u64, size: usize) -> u64 {
    (dir << 30) | ((size as u64) << 16) | (0xC1 << 8) | nr
}
const NONE: u64 = 0;
const WRITE: u64 = 1; // user space writes, the kernel reads
const READ: u64 = 2; // the kernel writes, user space reads
const RLOG_IOC_CLEAR: u64 = ioc(NONE, 1, 0);
const RLOG_IOC_STATS: u64 = ioc(READ, 2, std::mem::size_of::<RlogStats>());
const RLOG_IOC_SET_LIMIT: u64 = ioc(WRITE, 3, 4);

extern "C" {
    fn ioctl(fd: i32, request: u64, ...) -> i32;
}

/// Runs one ioctl and prints its result the way strace would.
fn run(f: &File, name: &str, req: u64, arg: usize) -> i32 {
    // SAFETY: every request we send takes no argument or a pointer to a
    // live value of the size encoded in the request (or a bad pointer on
    // purpose, which the kernel must reject with EFAULT).
    let r = unsafe { ioctl(f.as_raw_fd(), req, arg) };
    if r < 0 {
        println!("{name} ({req:#010x}) = -1, {}", Error::last_os_error());
    } else {
        println!("{name} ({req:#010x}) = {r}");
    }
    r
}

fn open(write: bool) -> File {
    let dev = std::env::var("RLOG").unwrap_or("/dev/rlog".into());
    OpenOptions::new()
        .read(true)
        .write(write)
        .open(dev)
        .expect("open")
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let cmd = args.first().map(String::as_str).unwrap_or("stats");
    match cmd {
        "stats" => {
            let mut s = RlogStats::default();
            let f = open(false);
            if run(
                &f,
                "RLOG_IOC_STATS",
                RLOG_IOC_STATS,
                &mut s as *mut _ as usize,
            ) == 0
            {
                println!("{s:?}");
            }
        }
        "clear" => {
            run(&open(true), "RLOG_IOC_CLEAR", RLOG_IOC_CLEAR, 0);
        }
        "ro-clear" => {
            run(&open(false), "RLOG_IOC_CLEAR", RLOG_IOC_CLEAR, 0);
        }
        "limit" => {
            let n: u32 =
                args.get(1).and_then(|a| a.parse().ok()).expect("limit N");
            run(
                &open(true),
                "RLOG_IOC_SET_LIMIT",
                RLOG_IOC_SET_LIMIT,
                &n as *const _ as usize,
            );
        }
        "badptr" => {
            run(&open(false), "RLOG_IOC_STATS", RLOG_IOC_STATS, 0x10);
        }
        "badcmd" => {
            let f = open(true);
            // Same type and number as STATS, but a 32-byte struct: an old
            // program built against a smaller RlogStats.
            run(&f, "STATS, size 32", ioc(READ, 2, 32), 0);
            run(&f, "TCGETS", 0x5401, 0);
        }
        _ => eprintln!(
            "usage: rlogctl stats|clear|limit N|badcmd|badptr|ro-clear"
        ),
    }
}
