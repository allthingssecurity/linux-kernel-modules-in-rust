//! Ask binderfs for a new Binder device, then ask that device which
//! Binder protocol version it speaks. Works with the C and the Rust
//! driver alike: both implement the same uapi (linux/android/binder*.h).
use std::{env, fs::OpenOptions, io, os::fd::AsRawFd};

extern "C" {
    fn ioctl(fd: i32, request: u64, ...) -> i32;
}

const fn iowr(nr: u64, size: usize) -> u64 {
    // _IOWR('b', nr, size): direction 3 in bits 30-31, size in 16-29.
    (3 << 30) | ((size as u64) << 16) | ((b'b' as u64) << 8) | nr
}

#[repr(C)]
struct BinderfsDevice {
    name: [u8; 256], // BINDERFS_MAX_NAME + 1
    major: u32,
    minor: u32,
}

const BINDER_CTL_ADD: u64 = iowr(1, size_of::<BinderfsDevice>());
const BINDER_VERSION: u64 = iowr(9, size_of::<i32>());

fn check(ret: i32, what: &str) -> io::Result<()> {
    if ret < 0 {
        let e = io::Error::last_os_error();
        return Err(io::Error::new(e.kind(), format!("{what}: {e}")));
    }
    Ok(())
}

fn main() -> io::Result<()> {
    let mnt = env::args().nth(1).unwrap_or("/dev/binderfs".into());
    let name = env::args().nth(2).unwrap_or("kmodbook".into());
    let ctl = OpenOptions::new()
        .read(true)
        .write(true)
        .open(format!("{mnt}/binder-control"))?;
    let mut dev = BinderfsDevice { name: [0; 256], major: 0, minor: 0 };
    dev.name[..name.len()].copy_from_slice(name.as_bytes());
    // SAFETY: `dev` is a live, correctly sized binderfs_device.
    check(unsafe { ioctl(ctl.as_raw_fd(), BINDER_CTL_ADD, &mut dev) },
          "BINDER_CTL_ADD")?;
    println!("added {mnt}/{name}: char {}:{}", dev.major, dev.minor);

    let b = OpenOptions::new()
        .read(true)
        .write(true)
        .open(format!("{mnt}/{name}"))?;
    let mut version: i32 = -1;
    // SAFETY: `version` is a live i32, the size BINDER_VERSION encodes.
    check(unsafe { ioctl(b.as_raw_fd(), BINDER_VERSION, &mut version) },
          "BINDER_VERSION")?;
    println!("{mnt}/{name}: protocol version {version}");
    Ok(())
}
