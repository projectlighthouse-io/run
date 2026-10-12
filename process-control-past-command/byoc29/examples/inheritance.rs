//! What survives `fork`, and what survives `exec`.
//!
//! Opens two descriptors on the same file — one with `FD_CLOEXEC`, one without
//! — then shows the fd table at two moments: inside the child after `fork`,
//! and inside the program `exec` replaced that child with.
//!
//! Run it:  cargo run --example inheritance

use std::os::fd::{AsFd, AsRawFd};
use std::os::unix::process::CommandExt;
use std::process::Command;

use byoc::fd::{describe, open_cloexec, set_cloexec};

fn list_fds(when: &str) {
    println!("--- {when} ---");
    let mut entries: Vec<_> = std::fs::read_dir("/proc/self/fd")
        .unwrap()
        .filter_map(|e| e.ok())
        .map(|e| e.path())
        .collect();
    entries.sort();

    for path in entries {
        let target = std::fs::read_link(&path)
            .map(|p| p.display().to_string())
            .unwrap_or_else(|_| "<gone>".into());
        println!("{} -> {}", path.file_name().unwrap().to_string_lossy(), target);
    }
}

fn main() {
    let path = std::path::Path::new("/etc/hostname");

    let guarded = open_cloexec(path, libc::O_RDONLY).unwrap();

    let leaked = open_cloexec(path, libc::O_RDONLY).unwrap();
    set_cloexec(leaked.as_fd(), false).unwrap();

    println!(
        "parent: fd {} is FD_CLOEXEC, fd {} is not, both -> {}",
        guarded.as_raw_fd(),
        leaked.as_raw_fd(),
        describe(&guarded).unwrap().display(),
    );

    // SAFETY: `fork` is unsafe because the child continues in a copy of this
    // address space with only the calling thread alive. This process is
    // single-threaded and the child does nothing but read /proc and exec.
    // Lesson 5 takes process creation seriously; here it is only a vantage
    // point from which to look at the fd table.
    match unsafe { libc::fork() } {
        -1 => panic!("fork failed: {}", std::io::Error::last_os_error()),
        0 => {
            list_fds("child, after fork, before exec");
            let err = Command::new("ls").arg("-l").arg("/proc/self/fd").exec();
            panic!("exec failed: {err}");
        }
        _ => {
            // SAFETY: reaping the one child this process created. Passing a
            // null status pointer tells the kernel we do not want the status.
            unsafe { libc::wait(std::ptr::null_mut()) };
        }
    }
}
