use nix::errno::Errno;
use std::ffi::CString;

// The buggy version, verbatim as it appears in the exercise.
fn write_all_buggy(fd: i32, buf: &[u8]) -> Result<(), Errno> {
    Errno::clear();
    let n = unsafe { libc::write(fd, buf.as_ptr().cast(), buf.len()) };
    if Errno::last() != Errno::UnknownErrno {
        return Err(Errno::last());
    }
    assert_eq!(n as usize, buf.len());
    Ok(())
}

fn main() {
    // Poison errno with a failure that has nothing to do with the write.
    let path = CString::new("/no/such/file").unwrap();
    unsafe { libc::open(path.as_ptr(), libc::O_RDONLY) };
    println!("errno after the unrelated open = {:?}", Errno::last());

    // Now a write that genuinely succeeds.
    let mut fds = [0i32; 2];
    assert_eq!(unsafe { libc::pipe(fds.as_mut_ptr()) }, 0);
    let n = unsafe { libc::write(fds[1], b"hello".as_ptr().cast(), 5) };
    println!("write() -> {}, errno is still {:?}", n, Errno::last());

    // And the buggy checker, with errno cleared first, on a successful write.
    println!("write_all_buggy on a good fd  = {:?}", write_all_buggy(fds[1], b"hi"));

    // Same function, but the fd is a *read* end: write fails with EBADF.
    println!("write_all_buggy on a read fd  = {:?}", write_all_buggy(fds[0], b"hi"));

    // What Errno::last() is when errno == 0.
    Errno::clear();
    println!("Errno::last() when errno == 0 = {:?}", Errno::last());

    // The close() hazard, stated as code.
    let rc = unsafe { libc::close(fds[1]) };
    println!("close() -> {}", rc);
    let rc = unsafe { libc::close(fds[1]) };
    println!("close() again on the same number -> {}, {:?}", rc, Errno::result(rc).err());
}
