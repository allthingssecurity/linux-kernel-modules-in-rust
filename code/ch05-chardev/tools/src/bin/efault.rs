//! efault: hand /dev/rlog bad buffers and print what read(2) returns.
//! Usage: efault [DEVICE]
use std::ffi::c_void;
use std::fs::OpenOptions;
use std::io::{Error, Write};
use std::os::fd::AsRawFd;

extern "C" {
    fn read(fd: i32, buf: *mut c_void, count: usize) -> isize;
    fn mmap(a: *mut c_void, l: usize, p: i32, f: i32, fd: i32, o: i64)
        -> *mut c_void;
    fn munmap(addr: *mut c_void, len: usize) -> i32;
}
const PROT_RW: i32 = 0x1 | 0x2;
const MAP_PRIVATE_ANON: i32 = 0x02 | 0x20;
const PAGE: usize = 4096;

fn show(what: &str, fd: i32, buf: *mut u8, len: usize) -> isize {
    // SAFETY: the kernel checks buf; bad pointers are the point here.
    let n = unsafe { read(fd, buf.cast(), len) };
    if n < 0 {
        println!("{what}: read = -1, {}", Error::last_os_error());
    } else {
        println!("{what}: read = {n}");
    }
    n
}

fn main() {
    let dev = std::env::args().nth(1).unwrap_or("/dev/rlog".into());
    let mut f = OpenOptions::new().read(true).write(true).open(&dev)
        .expect("open");
    let fd = f.as_raw_fd();
    f.write_all(b"one record for the efault test\n").expect("write");

    // 1. A pointer into the unmapped first page of the address space.
    show("buffer at 0x10", fd, 0x10 as *mut u8, PAGE);

    // 2. A buffer whose first 16 bytes are mapped and the rest is not.
    // SAFETY: a fresh anonymous mapping of two pages; we unmap the second.
    let base = unsafe { mmap(std::ptr::null_mut(), 2 * PAGE, PROT_RW,
                             MAP_PRIVATE_ANON, -1, 0) } as *mut u8;
    assert!(!base.is_null() && base as isize != -1, "mmap");
    // SAFETY: base + PAGE is inside the mapping we just made.
    unsafe { munmap(base.add(PAGE).cast(), PAGE) };
    // SAFETY: base + PAGE - 16 is in the first, still mapped page.
    let edge = unsafe { base.add(PAGE - 16) };
    show("16 mapped bytes, then a hole", fd, edge, PAGE);
    // SAFETY: the 16 bytes before the hole are ours to read.
    let got = unsafe { std::slice::from_raw_parts(edge, 16) };
    println!("  the first 16 bytes now hold {:?}",
             String::from_utf8_lossy(got));

    // 3. A good buffer: is the record still there?
    let mut buf = vec![0u8; PAGE];
    let n = show("good buffer", fd, buf.as_mut_ptr(), buf.len());
    if n > 0 {
        print!("  {}", String::from_utf8_lossy(&buf[..n as usize]));
    }
    show("good buffer again", fd, buf.as_mut_ptr(), buf.len());
}
