use std::ffi::CString;
use std::io;
use std::os::unix::process::CommandExt;
use std::process::{Command, Output};

/// Run `program` in a fresh UTS namespace with `hostname` set, using
/// `std::process::Command`'s escape hatch.
///
/// Everything the child needs is built here, in the parent, before the fork.
pub fn uts_via_command(hostname: &str, program: &str) -> io::Result<Output> {
    let name = CString::new(hostname)
        .map_err(|_| io::Error::new(io::ErrorKind::InvalidInput, "hostname contains a NUL"))?;

    let mut cmd = Command::new(program);

    // SAFETY: the closure runs in the child between fork and exec, where only
    // async-signal-safe operations are legal. It performs two raw syscalls and
    // constructs `io::Error` from a raw errno. It allocates nothing, takes no
    // lock, and calls into no library that might. `name` was allocated in the
    // parent and is only read here.
    unsafe {
        cmd.pre_exec(move || {
            if libc::unshare(libc::CLONE_NEWUTS) != 0 {
                return Err(io::Error::last_os_error());
            }
            let bytes = name.as_bytes();
            if libc::sethostname(bytes.as_ptr().cast(), bytes.len()) != 0 {
                return Err(io::Error::last_os_error());
            }
            Ok(())
        });
    }

    cmd.output()
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::ffi::OsString;

    #[test]
    fn pre_exec_gives_the_child_its_own_hostname() {
        let out = match uts_via_command("byoc-preexec", "/bin/hostname") {
            Ok(o) => o,
            Err(e) if e.raw_os_error() == Some(libc::EPERM) => {
                panic!("unshare(CLONE_NEWUTS) returned EPERM — run under `docker run --privileged`");
            }
            Err(e) => panic!("spawn failed: {e}"),
        };

        assert_eq!(String::from_utf8_lossy(&out.stdout).trim(), "byoc-preexec");
        assert_ne!(
            nix::unistd::gethostname().unwrap(),
            OsString::from("byoc-preexec"),
            "the host's hostname changed — the namespace did not contain the write"
        );
    }
}
