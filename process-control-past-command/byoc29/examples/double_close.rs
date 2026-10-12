//! A deliberate demonstration of the double-close bug.
//!
//! Nothing in this file is a pattern to copy. It exists so the failure mode is
//! something you have watched happen rather than something you were warned
//! about.
//!
//! Run it:  cargo run --example double_close

use std::io::Read;
use std::os::fd::{AsRawFd, OwnedFd};

use byoc::fd::open_cloexec;

fn main() {
    let hostname = std::path::Path::new("/etc/hostname");
    let hosts = std::path::Path::new("/etc/hosts");

    let first: OwnedFd = open_cloexec(hostname, libc::O_RDONLY).unwrap();
    let stale = first.as_raw_fd();
    println!("opened /etc/hostname as fd {stale}");

    drop(first);
    println!("closed fd {stale} — correctly, exactly once");

    // The kernel hands out the lowest free descriptor number, so the number we
    // just released is the number the next open will get.
    let mut second = std::fs::File::open(hosts).unwrap();
    println!("opened /etc/hosts as fd {}", second.as_raw_fd());
    assert_eq!(second.as_raw_fd(), stale, "expected the number to be reused");

    // BUG. This is the second close of a number this code no longer owns. In a
    // real program it is a forgotten owner firing late, or a `close` in an
    // error path that runs after the owner already dropped. The call succeeds.
    // It closes /etc/hosts.
    unsafe { libc::close(stale) };
    println!("second close of fd {stale} returned successfully");

    let mut buf = String::new();
    match second.read_to_string(&mut buf) {
        Ok(n) => println!("read {n} bytes from /etc/hosts"),
        Err(e) => println!("read from /etc/hosts failed: {e}"),
    }
}
