use nix::errno::Errno;
use std::fmt;

/// Run `f` until it returns something other than `EINTR`.
///
/// A signal that arrives while the calling thread is blocked in a slow syscall
/// makes the kernel abandon the call and return `EINTR`. The operation did not
/// happen; the correct response is to make it again.
///
/// # Correctness
///
/// Only wrap calls that are **atomic in their failure**: when they report
/// `EINTR` they must have performed no part of their work. `read`, `write` on a
/// blocking fd with no bytes transferred, `waitpid`, `poll`, `nanosleep`,
/// `accept`, and `connect` on a blocking socket all qualify.
///
/// Do **not** wrap `close`. On Linux the descriptor is released before `close`
/// can report `EINTR`, so retrying closes whatever descriptor now occupies that
/// number — possibly one another thread just opened. Treat `close` returning
/// `EINTR` as success.
///
/// Do **not** wrap a partial-progress loop with it either. If `write` already
/// moved 400 of 1000 bytes and was then interrupted, it returns 400, not
/// `EINTR`; the caller has to advance the buffer itself.
pub fn retry_on_eintr<T, F>(mut f: F) -> nix::Result<T>
where
    F: FnMut() -> nix::Result<T>,
{
    loop {
        match f() {
            Err(Errno::EINTR) => continue,
            other => return other,
        }
    }
}

/// A failed syscall, plus enough context to name it in a log line.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SyscallError {
    /// The syscall as it appears in section 2 of the manual: `"unshare"`.
    pub call: &'static str,
    /// What it was called on: a path, a pid, a flag set.
    pub arg: Option<String>,
    pub errno: Errno,
}

impl SyscallError {
    pub fn new(call: &'static str, errno: Errno) -> Self {
        Self { call, arg: None, errno }
    }

    pub fn with_arg(call: &'static str, arg: impl Into<String>, errno: Errno) -> Self {
        Self { call, arg: Some(arg.into()), errno }
    }
}

impl fmt::Display for SyscallError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match &self.arg {
            Some(arg) => write!(f, "{}({}): {}", self.call, arg, self.errno.desc()),
            None => write!(f, "{}: {}", self.call, self.errno.desc()),
        }
    }
}

impl std::error::Error for SyscallError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        Some(&self.errno)
    }
}

/// Attach the syscall name to a `nix::Result` at the call site.
pub trait SyscallContext<T> {
    fn context(self, call: &'static str) -> Result<T, SyscallError>;
    fn context_arg(self, call: &'static str, arg: impl Into<String>) -> Result<T, SyscallError>;
}

impl<T> SyscallContext<T> for nix::Result<T> {
    fn context(self, call: &'static str) -> Result<T, SyscallError> {
        self.map_err(|errno| SyscallError::new(call, errno))
    }

    fn context_arg(self, call: &'static str, arg: impl Into<String>) -> Result<T, SyscallError> {
        self.map_err(|errno| SyscallError::with_arg(call, arg, errno))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::Cell;

    #[test]
    fn retries_until_the_call_stops_being_interrupted() {
        let calls = Cell::new(0);
        let out = retry_on_eintr(|| {
            calls.set(calls.get() + 1);
            if calls.get() < 3 {
                Err(Errno::EINTR)
            } else {
                Ok(42)
            }
        });
        assert_eq!(out, Ok(42));
        assert_eq!(calls.get(), 3);
    }

    #[test]
    fn passes_every_other_errno_straight_through() {
        let calls = Cell::new(0);
        let out: nix::Result<()> = retry_on_eintr(|| {
            calls.set(calls.get() + 1);
            Err(Errno::EPERM)
        });
        assert_eq!(out, Err(Errno::EPERM));
        assert_eq!(calls.get(), 1);
    }

    #[test]
    fn does_not_call_again_on_success() {
        let calls = Cell::new(0);
        let out = retry_on_eintr(|| {
            calls.set(calls.get() + 1);
            Ok(())
        });
        assert_eq!(out, Ok(()));
        assert_eq!(calls.get(), 1);
    }

    #[test]
    fn error_display_names_the_call_and_the_argument() {
        let e = SyscallError::with_arg("unshare", "CLONE_NEWUTS", Errno::EPERM);
        assert_eq!(e.to_string(), "unshare(CLONE_NEWUTS): Operation not permitted");
    }

    #[test]
    fn context_wraps_a_nix_result() {
        let r: nix::Result<i32> = Err(Errno::ENOENT);
        let e = r.context_arg("execve", "/bin/does-not-exist").unwrap_err();
        assert_eq!(e.errno, Errno::ENOENT);
        assert_eq!(e.call, "execve");
    }
}
