//! File descriptors as owned resources.
//!
//! Chapter 0, lesson 4. Everything here exists so that the rest of the runtime
//! never handles a bare `RawFd` whose owner is ambiguous, and never hands a
//! host descriptor to a process running inside the container.

use std::ffi::CString;
use std::os::fd::{AsFd, AsRawFd, BorrowedFd, FromRawFd, OwnedFd};
use std::os::unix::ffi::OsStrExt;
use std::path::{Path, PathBuf};

use nix::errno::Errno;

use crate::syscall::{retry_on_eintr, SyscallContext, SyscallError};

/// Open `path` with `O_CLOEXEC` already set, and return an owner for it.
///
/// `O_CLOEXEC` is part of the `open` call rather than a follow-up `fcntl`
/// because a second step leaves a window in which another thread can `fork`
/// and `exec`, handing this descriptor to a process that should never see it.
pub fn open_cloexec(path: &Path, flags: libc::c_int) -> Result<OwnedFd, SyscallError> {
    // A path with an interior NUL cannot be expressed as a C string, and the
    // kernel would only see the truncated prefix. Reject it here.
    let c_path = CString::new(path.as_os_str().as_bytes())
        .map_err(|_| SyscallError::with_arg("open", path.display().to_string(), Errno::EINVAL))?;

    let raw = retry_on_eintr(|| {
        // SAFETY: `c_path` outlives the call, so the pointer is valid and
        // NUL-terminated for its duration. `open` reads the variadic `mode`
        // argument only when `O_CREAT` or `O_TMPFILE` is set, and this wrapper
        // accepts neither, so omitting it is correct.
        Errno::result(unsafe { libc::open(c_path.as_ptr(), flags | libc::O_CLOEXEC) })
    })
    .context_arg("open", path.display().to_string())?;

    // SAFETY: `open` returned a fresh descriptor. The number has not been
    // shared with anything else, so this `OwnedFd` is its only owner and the
    // only thing that will ever close it.
    Ok(unsafe { OwnedFd::from_raw_fd(raw) })
}

/// Report whether `FD_CLOEXEC` is set on `fd`.
pub fn is_cloexec(fd: BorrowedFd<'_>) -> Result<bool, SyscallError> {
    // SAFETY: `BorrowedFd<'fd>` guarantees the descriptor stays open for the
    // borrow, so the number is valid for the duration of this call.
    let flags = Errno::result(unsafe { libc::fcntl(fd.as_raw_fd(), libc::F_GETFD) })
        .context("fcntl(F_GETFD)")?;

    Ok(flags & libc::FD_CLOEXEC != 0)
}

/// Set or clear `FD_CLOEXEC` on `fd`.
///
/// Read-modify-write, because `F_SETFD` replaces the whole flag word.
/// `FD_CLOEXEC` is the only descriptor flag Linux defines today, but writing
/// the word blindly is a habit that ages badly.
pub fn set_cloexec(fd: BorrowedFd<'_>, on: bool) -> Result<(), SyscallError> {
    // SAFETY: the borrow keeps the descriptor open for both calls.
    let current = Errno::result(unsafe { libc::fcntl(fd.as_raw_fd(), libc::F_GETFD) })
        .context("fcntl(F_GETFD)")?;

    let next = if on {
        current | libc::FD_CLOEXEC
    } else {
        current & !libc::FD_CLOEXEC
    };

    // SAFETY: as above.
    Errno::result(unsafe { libc::fcntl(fd.as_raw_fd(), libc::F_SETFD, next) })
        .context("fcntl(F_SETFD)")?;

    Ok(())
}

/// Duplicate `fd`, returning a new owner with `FD_CLOEXEC` set.
///
/// `F_DUPFD_CLOEXEC` sets the flag as part of the duplication. A descriptor
/// produced by `dup` or `dup2` always has `FD_CLOEXEC` clear, whatever the
/// original had.
pub fn dup_cloexec(fd: BorrowedFd<'_>) -> Result<OwnedFd, SyscallError> {
    // SAFETY: the borrow keeps `fd` open. The third argument is the lowest
    // descriptor number the kernel may return; 0 means "any free one".
    let raw = Errno::result(unsafe { libc::fcntl(fd.as_raw_fd(), libc::F_DUPFD_CLOEXEC, 0) })
        .context("fcntl(F_DUPFD_CLOEXEC)")?;

    // SAFETY: `F_DUPFD_CLOEXEC` returned a fresh descriptor number that no
    // other owner holds.
    Ok(unsafe { OwnedFd::from_raw_fd(raw) })
}

/// Resolve what a descriptor currently refers to, via `/proc/self/fd`.
///
/// Takes `impl AsFd` so callers can pass a `File`, an `OwnedFd`, a
/// `BorrowedFd`, a `TcpStream` — anything that can prove it holds a live
/// descriptor — without this function being able to close any of them.
pub fn describe(fd: impl AsFd) -> std::io::Result<PathBuf> {
    std::fs::read_link(format!("/proc/self/fd/{}", fd.as_fd().as_raw_fd()))
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Write;
    use std::process::Command;

    fn temp_file(name: &str) -> PathBuf {
        let path = std::env::temp_dir().join(name);
        let mut f = std::fs::File::create(&path).unwrap();
        f.write_all(b"byoc\n").unwrap();
        path
    }

    #[test]
    fn open_cloexec_sets_the_flag() {
        let path = temp_file("byoc-cloexec-flag");
        let fd = open_cloexec(&path, libc::O_RDONLY).unwrap();

        assert!(is_cloexec(fd.as_fd()).unwrap());
    }

    #[test]
    fn set_cloexec_round_trips() {
        let path = temp_file("byoc-cloexec-roundtrip");
        let fd = open_cloexec(&path, libc::O_RDONLY).unwrap();

        set_cloexec(fd.as_fd(), false).unwrap();
        assert!(!is_cloexec(fd.as_fd()).unwrap());

        set_cloexec(fd.as_fd(), true).unwrap();
        assert!(is_cloexec(fd.as_fd()).unwrap());
    }

    #[test]
    fn std_fs_file_is_cloexec_by_default() {
        let path = temp_file("byoc-std-default");
        let f = std::fs::File::open(&path).unwrap();

        assert!(is_cloexec(f.as_fd()).unwrap());
    }

    #[test]
    fn open_names_the_path_when_it_fails() {
        let err = open_cloexec(Path::new("/nonexistent/byoc"), libc::O_RDONLY).unwrap_err();

        assert_eq!(err.errno, Errno::ENOENT);
        assert_eq!(
            err.to_string(),
            "open(/nonexistent/byoc): No such file or directory"
        );
    }

    #[test]
    fn dup_cloexec_keeps_the_flag_dup2_does_not() {
        let path = temp_file("byoc-dup");
        let fd = open_cloexec(&path, libc::O_RDONLY).unwrap();

        let duped = dup_cloexec(fd.as_fd()).unwrap();
        assert!(is_cloexec(duped.as_fd()).unwrap());

        // SAFETY: 200 is not in use in this test process, and the descriptor
        // `dup2` installs there is adopted by an `OwnedFd` on the next line.
        let raw = unsafe { libc::dup2(fd.as_raw_fd(), 200) };
        let plain = unsafe { OwnedFd::from_raw_fd(Errno::result(raw).unwrap()) };

        assert!(!is_cloexec(plain.as_fd()).unwrap());
    }

    #[test]
    fn describe_resolves_to_the_opened_path() {
        let path = temp_file("byoc-describe");
        let fd = open_cloexec(&path, libc::O_RDONLY).unwrap();

        assert_eq!(describe(&fd).unwrap(), path);
    }

    /// The observable difference between the two states of one bit: a
    /// descriptor without `FD_CLOEXEC` is still open in the exec'd program;
    /// one with it is gone before that program's `main` runs.
    #[test]
    fn cloexec_decides_what_survives_exec() {
        let leaked_path = temp_file("byoc-leaked");
        let guarded_path = temp_file("byoc-guarded");

        let leaked = open_cloexec(&leaked_path, libc::O_RDONLY).unwrap();
        set_cloexec(leaked.as_fd(), false).unwrap();

        let _guarded = open_cloexec(&guarded_path, libc::O_RDONLY).unwrap();

        // `Command` forks and execs. It rewires stdio and nothing else; every
        // other descriptor is left to the `FD_CLOEXEC` bit to decide.
        let out = Command::new("ls")
            .arg("-l")
            .arg("/proc/self/fd")
            .output()
            .unwrap();
        let listing = String::from_utf8_lossy(&out.stdout);

        assert!(
            listing.contains(leaked_path.to_str().unwrap()),
            "descriptor without FD_CLOEXEC should have been inherited:\n{listing}"
        );
        assert!(
            !listing.contains(guarded_path.to_str().unwrap()),
            "descriptor with FD_CLOEXEC should have been closed by execve:\n{listing}"
        );
    }
}
