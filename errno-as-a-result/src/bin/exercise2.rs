use nix::errno::Errno;
use std::ffi::CString;

fn set_container_hostname(name: &str) -> Result<(), Errno> {
    let c = CString::new(name).unwrap();
    unsafe { libc::sethostname(c.as_ptr(), c.as_bytes().len()) };
    match Errno::last() {
        Errno::UnknownErrno => Ok(()),
        e => Err(e),
    }
}

fn main() {
    println!("uid = {}", unsafe { libc::getuid() });
    let rc = unsafe { libc::unshare(libc::CLONE_NEWUTS) };
    println!("unshare(CLONE_NEWUTS) -> {}, {:?}", rc, Errno::result(rc).err());

    Errno::clear();
    println!("clean errno: set_container_hostname -> {:?}", set_container_hostname("mybox"));
    println!("hostname is now {:?}", nix::unistd::gethostname().unwrap());

    // Anything at all that failed earlier in the process poisons the check.
    let p = CString::new("/etc/hostname.d/does-not-exist").unwrap();
    unsafe { libc::open(p.as_ptr(), libc::O_RDONLY) };
    println!("stale errno: set_container_hostname -> {:?}", set_container_hostname("mybox2"));
    println!("hostname is now {:?}", nix::unistd::gethostname().unwrap());
}
