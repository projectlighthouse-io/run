//! A child process in its own UTS namespace.
//!
//! Chapter 0, lesson 5. The capstone of the chapter: `fork`, `unshare`,
//! `sethostname`, `execvp`, `waitpid`, and a `CLOEXEC` pipe that carries the
//! child's failure back to the parent when there is no `Result` to return.

use std::ffi::CString;
use std::fmt;
use std::mem::MaybeUninit;
use std::os::fd::{AsRawFd, RawFd};

use nix::errno::Errno;
use nix::fcntl::OFlag;
use nix::sys::wait::{waitpid, WaitStatus};
use nix::unistd::{fork, pipe2, ForkResult, Pid};

use crate::syscall::{retry_on_eintr, SyscallContext, SyscallError};

/// Exit status the child uses when it dies before `exec`. The number is only a
/// hint; the reason travels over the error pipe.
pub const CHILD_FAILED: i32 = 127;

const STAGE_UNSHARE: i32 = 1;
const STAGE_SETHOSTNAME: i32 = 2;
const STAGE_UNAME: i32 = 3;
const STAGE_EXEC: i32 = 4;

fn stage_name(stage: i32) -> &'static str {
    match stage {
        STAGE_UNSHARE => "unshare",
        STAGE_SETHOSTNAME => "sethostname",
        STAGE_UNAME => "uname",
        STAGE_EXEC => "execv",
        _ => "unknown",
    }
}

#[derive(Debug)]
pub struct Contained {
    pub pid: Pid,
    pub status: WaitStatus,
    /// The hostname the child read back *after* it entered the namespace.
    pub hostname_inside: String,
}

#[derive(Debug)]
pub enum SpawnError {
    /// A syscall failed in the parent, before the child existed.
    Parent(SyscallError),
    /// The child failed between `fork` and `exec` and told us over the pipe.
    Child(SyscallError),
    /// An argv element contained an interior NUL byte.
    Argv(String),
    /// `argv[0]` was not an absolute path. `execvp`'s `PATH` search is not on
    /// POSIX's async-signal-safe list, so resolution belongs in the parent.
    NotAbsolute(String),
}

impl fmt::Display for SpawnError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            SpawnError::Parent(e) => write!(f, "parent: {e}"),
            SpawnError::Child(e) => write!(f, "child, before exec: {e}"),
            SpawnError::Argv(a) => write!(f, "argv element contains a NUL: {a:?}"),
            SpawnError::NotAbsolute(a) => write!(f, "argv[0] must be absolute: {a:?}"),
        }
    }
}

impl std::error::Error for SpawnError {}

impl SpawnError {
    /// The first failure most readers hit, and what to do about it.
    pub fn advice(&self) -> Option<&'static str> {
        match self {
            SpawnError::Child(e) if e.call == "unshare" && e.errno == Errno::EPERM => {
                Some(concat!(
                    "creating a UTS namespace needs CAP_SYS_ADMIN in the current user namespace.\n",
                    "fixes, in order of least effort:\n",
                    "  docker run --privileged ...          grants CAP_SYS_ADMIN\n",
                    "  sudo -E cargo test                   root on a native Linux host\n",
                    "  unshare(CLONE_NEWUSER|CLONE_NEWUTS)  rootless; chapter 6 covers it",
                ))
            }
            _ => None,
        }
    }
}

/// Fork a child, move it into a fresh UTS namespace, set the hostname there,
/// and `exec` `argv` inside it.
pub fn run_in_uts_namespace(hostname: &str, argv: &[&str]) -> Result<Contained, SpawnError> {
    assert!(!argv.is_empty(), "argv must name a program");
    if !argv[0].starts_with('/') {
        return Err(SpawnError::NotAbsolute(argv[0].to_string()));
    }

    // Everything the child touches is allocated here, in the parent, before the
    // fork. Nothing past the fork may allocate.
    let host_bytes = hostname.as_bytes().to_vec();
    let argv_owned = argv
        .iter()
        .map(|a| CString::new(*a).map_err(|_| SpawnError::Argv((*a).to_string())))
        .collect::<Result<Vec<_>, _>>()?;
    let mut argv_ptrs: Vec<*const libc::c_char> = argv_owned.iter().map(|c| c.as_ptr()).collect();
    argv_ptrs.push(std::ptr::null());

    // Two pipes, both close-on-exec (lesson 4). `err` carries a failure the
    // child cannot return; a successful `exec` closes it, and that silence is
    // the success signal. `rep` carries the hostname the child observed.
    let (err_r, err_w) = pipe2(OFlag::O_CLOEXEC)
        .context("pipe2")
        .map_err(SpawnError::Parent)?;
    let (rep_r, rep_w) = pipe2(OFlag::O_CLOEXEC)
        .context("pipe2")
        .map_err(SpawnError::Parent)?;

    let err_w_raw = err_w.as_raw_fd();
    let rep_w_raw = rep_w.as_raw_fd();

    // SAFETY: the child branch below calls only raw syscalls on buffers that
    // already exist, and ends in `execvp` or `_exit`. It allocates nothing,
    // takes no lock, and runs no destructor, so a lock another thread held at
    // the instant of the fork cannot deadlock it.
    let forked = unsafe { fork() }.context("fork").map_err(SpawnError::Parent)?;

    match forked {
        // SAFETY: as above. Diverges; control never returns to Rust here.
        ForkResult::Child => unsafe { child(&host_bytes, &argv_ptrs, err_w_raw, rep_w_raw) },

        ForkResult::Parent { child } => {
            // Our copies of the write ends have to go, or the reads below never
            // see EOF. `OwnedFd` (lesson 4) closes each exactly once, here.
            drop(err_w);
            drop(rep_w);

            let report = read_to_end(rep_r.as_raw_fd()).map_err(SpawnError::Parent)?;
            let failure = read_to_end(err_r.as_raw_fd()).map_err(SpawnError::Parent)?;

            let status = retry_on_eintr(|| waitpid(child, None))
                .context("waitpid")
                .map_err(SpawnError::Parent)?;

            if failure.len() >= 8 {
                let stage = i32::from_ne_bytes(failure[0..4].try_into().unwrap());
                let raw = i32::from_ne_bytes(failure[4..8].try_into().unwrap());
                return Err(SpawnError::Child(SyscallError::new(
                    stage_name(stage),
                    Errno::from_raw(raw),
                )));
            }

            Ok(Contained {
                pid: child,
                status,
                hostname_inside: String::from_utf8_lossy(&report).into_owned(),
            })
        }
    }
}

/// Drain a pipe to EOF.
///
/// `libc::read` rather than `nix::unistd::read` because nix has changed that
/// function's descriptor parameter across releases; the raw call has not
/// changed shape in decades.
fn read_to_end(fd: RawFd) -> Result<Vec<u8>, SyscallError> {
    let mut out = Vec::new();
    let mut buf = [0u8; 256];
    loop {
        // SAFETY: `buf` is a live local of exactly `buf.len()` bytes.
        let n = retry_on_eintr(|| {
            Errno::result(unsafe { libc::read(fd, buf.as_mut_ptr().cast(), buf.len()) })
        })
        .context("read")?;

        if n == 0 {
            return Ok(out);
        }
        out.extend_from_slice(&buf[..n as usize]);
    }
}

/// The child, from `fork` to `exec`.
///
/// # Safety
///
/// Every operation in here must be async-signal-safe. No allocation, no
/// `println!`, no locks, no destructors. Raw syscalls and stack buffers only.
unsafe fn child(
    hostname: &[u8],
    argv: &[*const libc::c_char],
    err_w: RawFd,
    rep_w: RawFd,
) -> ! {
    if libc::unshare(libc::CLONE_NEWUTS) != 0 {
        fail(err_w, STAGE_UNSHARE);
    }
    if libc::sethostname(hostname.as_ptr().cast(), hostname.len()) != 0 {
        fail(err_w, STAGE_SETHOSTNAME);
    }

    // `uname` fills a caller-provided struct. No allocation, unlike
    // `nix::unistd::gethostname`, which returns an `OsString`.
    let mut uts = MaybeUninit::<libc::utsname>::uninit();
    if libc::uname(uts.as_mut_ptr()) != 0 {
        fail(err_w, STAGE_UNAME);
    }
    let uts = uts.assume_init();

    let mut len = 0usize;
    while len < uts.nodename.len() && uts.nodename[len] != 0 {
        len += 1;
    }
    write_all(rep_w, uts.nodename.as_ptr().cast::<u8>(), len);
    libc::close(rep_w);

    // `execv`, not `execvp`: POSIX lists `execv` as async-signal-safe and
    // `execvp` as not, because `execvp` searches `PATH`. Resolution happened in
    // the parent, where allocating is allowed.
    libc::execv(argv[0], argv.as_ptr());
    fail(err_w, STAGE_EXEC);
}

/// Report `(stage, errno)` over the error pipe and leave.
///
/// # Safety
///
/// Child-side. Reads errno before anything else, because `write` clobbers it.
/// `_exit` rather than `exit`: no atexit handlers, no flushed buffers, no
/// destructors — none of which belong to this process.
unsafe fn fail(fd: RawFd, stage: i32) -> ! {
    let raw = Errno::last_raw();
    let mut msg = [0u8; 8];
    msg[0..4].copy_from_slice(&stage.to_ne_bytes());
    msg[4..8].copy_from_slice(&raw.to_ne_bytes());
    write_all(fd, msg.as_ptr(), msg.len());
    libc::_exit(CHILD_FAILED);
}

/// # Safety
///
/// Child-side. `buf` must be valid for `len` bytes. The `EINTR` retry is
/// written out by hand because lesson 3's helper takes a closure, and a closure
/// is a thing this side of the fork should not have to reason about.
unsafe fn write_all(fd: RawFd, buf: *const u8, len: usize) {
    let mut off = 0usize;
    while off < len {
        let n = libc::write(fd, buf.add(off).cast(), len - off);
        if n < 0 {
            if Errno::last_raw() == libc::EINTR {
                continue;
            }
            return;
        }
        if n == 0 {
            return;
        }
        off += n as usize;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn run(hostname: &str, argv: &[&str]) -> Contained {
        match run_in_uts_namespace(hostname, argv) {
            Ok(c) => c,
            Err(e) => match e.advice() {
                Some(help) => panic!("{e}\n\n{help}"),
                None => panic!("{e}"),
            },
        }
    }

    #[test]
    fn child_sees_its_own_hostname_and_the_host_does_not() {
        let before = nix::unistd::gethostname().expect("gethostname");

        let c = run("byoc-uts", &["/bin/hostname"]);

        assert_eq!(c.hostname_inside, "byoc-uts");
        assert!(
            matches!(c.status, WaitStatus::Exited(_, 0)),
            "child status was {:?}",
            c.status
        );

        let after = nix::unistd::gethostname().expect("gethostname");
        assert_eq!(before, after, "the host's hostname changed");
        assert_ne!(after.to_string_lossy(), "byoc-uts");
    }

    #[test]
    fn exec_failure_crosses_the_fork_boundary() {
        let err = run_in_uts_namespace("byoc-nope", &["/definitely/not/here"]).unwrap_err();

        match err {
            SpawnError::Child(e) => {
                assert_eq!(e.call, "execv");
                assert_eq!(e.errno, Errno::ENOENT);
                assert_eq!(e.to_string(), "execv: No such file or directory");
            }
            other => panic!("expected a child-side ENOENT, got {other}"),
        }
    }

    #[test]
    fn a_relative_program_is_rejected_in_the_parent() {
        let err = run_in_uts_namespace("byoc-rel", &["hostname"]).unwrap_err();
        assert!(matches!(err, SpawnError::NotAbsolute(_)), "{err}");
    }

    #[test]
    fn a_child_killed_by_a_signal_is_not_a_child_that_exited() {
        let c = run("byoc-sig", &["/bin/sh", "-c", "kill -SEGV $$"]);

        match c.status {
            WaitStatus::Signaled(_, sig, _) => {
                assert_eq!(sig, nix::sys::signal::Signal::SIGSEGV)
            }
            other => panic!("expected Signaled, got {other:?}"),
        }
    }
}
