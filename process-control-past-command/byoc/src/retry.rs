use nix::errno::Errno;

/// Lesson 3's helper. `EINTR` is not a failure; it is the kernel telling us the
/// call was interrupted before it did anything, and we should ask again.
pub fn retry_eintr<T, F>(mut f: F) -> Result<T, Errno>
where
    F: FnMut() -> Result<T, Errno>,
{
    loop {
        match f() {
            Err(Errno::EINTR) => continue,
            other => return other,
        }
    }
}
