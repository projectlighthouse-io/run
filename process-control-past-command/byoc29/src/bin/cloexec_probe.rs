// Probe: what actually changes when the error pipe is NOT O_CLOEXEC?
use std::ffi::CString;
use std::os::fd::{AsRawFd, RawFd};
use std::time::Instant;

use nix::errno::Errno;
use nix::fcntl::OFlag;
use nix::sys::wait::waitpid;
use nix::unistd::{fork, pipe2, ForkResult};

fn probe(cloexec: bool, argv: &[&str]) {
    let owned: Vec<CString> = argv.iter().map(|a| CString::new(*a).unwrap()).collect();
    let mut ptrs: Vec<*const libc::c_char> = owned.iter().map(|c| c.as_ptr()).collect();
    ptrs.push(std::ptr::null());

    let flags = if cloexec { OFlag::O_CLOEXEC } else { OFlag::empty() };
    let (r, w) = pipe2(flags).unwrap();
    let w_raw = w.as_raw_fd();

    let t = Instant::now();
    match unsafe { fork() }.unwrap() {
        ForkResult::Child => unsafe {
            libc::execvp(ptrs[0], ptrs.as_ptr());
            let e = Errno::last_raw();
            let msg = e.to_ne_bytes();
            libc::write(w_raw, msg.as_ptr().cast(), msg.len());
            libc::_exit(127);
        },
        ForkResult::Parent { child } => {
            drop(w);
            let mut buf = [0u8; 64];
            let n = read_all(r.as_raw_fd(), &mut buf);
            let elapsed = t.elapsed();
            let st = waitpid(child, None).unwrap();
            println!(
                "cloexec={:<5} argv={:<28} bytes_from_pipe={} read_returned_after={:?} status={:?}",
                cloexec,
                argv.join(" "),
                n,
                elapsed,
                st
            );
        }
    }
}

fn read_all(fd: RawFd, buf: &mut [u8]) -> usize {
    let mut total = 0;
    loop {
        let n = unsafe {
            libc::read(fd, buf[total..].as_mut_ptr().cast(), buf.len() - total)
        };
        match Errno::result(n) {
            Ok(0) => return total,
            Ok(n) => total += n as usize,
            Err(Errno::EINTR) => continue,
            Err(e) => panic!("{e}"),
        }
    }
}

fn main() {
    probe(true, &["/bin/sleep", "1"]);
    probe(false, &["/bin/sleep", "1"]);
    probe(true, &["/definitely/not/here"]);
    probe(false, &["/definitely/not/here"]);
}
