mod syscall;

use nix::errno::Errno;
use std::ffi::{c_char, c_int, CStr, CString, OsString};
use std::os::unix::ffi::OsStringExt;

use syscall::{retry_on_eintr, SyscallContext};

// ---------------------------------------------------------------------------
// 1. errno is stale after a successful call
// ---------------------------------------------------------------------------

fn demo_stale_errno() {
    println!("== stale errno ==");

    Errno::clear();
    let path = CString::new("/no/such/file").unwrap();
    let fd = unsafe { libc::open(path.as_ptr(), libc::O_RDONLY) };
    println!("open(\"/no/such/file\") -> {}, errno = {}", fd, Errno::last_raw());

    let pid = unsafe { libc::getpid() };
    println!("getpid()              -> {}, errno = {}", pid, Errno::last_raw());
    println!("Errno::last()          = {:?}", Errno::last());
}

// ---------------------------------------------------------------------------
// 2. the hand-rolled wrapper: -1 + errno  ->  Result
// ---------------------------------------------------------------------------

fn hostname_std() -> std::io::Result<OsString> {
    let mut buf = [0u8; 256];

    // SAFETY: buf is live and writable for 256 bytes for the whole call. We pass
    // 255 so the last byte stays the zero we initialised it to.
    let rc = unsafe { libc::gethostname(buf.as_mut_ptr().cast::<c_char>(), buf.len() - 1) };

    if rc == -1 {
        return Err(std::io::Error::last_os_error());
    }

    // SAFETY: rc == 0, so the kernel wrote a NUL-terminated string into buf.
    let cstr = unsafe { CStr::from_ptr(buf.as_ptr().cast::<c_char>()) };
    Ok(OsString::from_vec(cstr.to_bytes().to_vec()))
}

fn hostname_nix() -> nix::Result<OsString> {
    let mut buf = [0u8; 256];

    // SAFETY: same as above.
    let rc = unsafe { libc::gethostname(buf.as_mut_ptr().cast::<c_char>(), buf.len() - 1) };

    Errno::result(rc)?;

    // SAFETY: Errno::result returned Ok, so rc != -1 and buf holds a C string.
    let cstr = unsafe { CStr::from_ptr(buf.as_ptr().cast::<c_char>()) };
    Ok(OsString::from_vec(cstr.to_bytes().to_vec()))
}

fn demo_wrappers() {
    println!("\n== wrappers ==");
    println!("hostname_std() = {:?}", hostname_std());
    println!("hostname_nix() = {:?}", hostname_nix());
    println!("nix::unistd::gethostname() = {:?}", nix::unistd::gethostname());

    let err = std::io::Error::from_raw_os_error(libc::EPERM);
    println!("io::Error EPERM: kind = {:?}, raw = {:?}", err.kind(), err.raw_os_error());
    println!("io::Error EPERM display: {}", err);
    println!("Errno::EPERM as i32 = {}", Errno::EPERM as i32);
    println!("Errno::EPERM display: {}", Errno::EPERM);
    println!("Errno::from_raw(1) = {:?}", Errno::from_raw(1));
    println!(
        "EAGAIN = {}, EWOULDBLOCK = {}, same = {}",
        Errno::EAGAIN as i32,
        Errno::EWOULDBLOCK as i32,
        Errno::EAGAIN == Errno::EWOULDBLOCK
    );
}

// ---------------------------------------------------------------------------
// 3. EPERM vs EACCES
// ---------------------------------------------------------------------------

fn demo_eperm_eacces() {
    println!("\n== EPERM vs EACCES ==");

    let rc = unsafe { libc::unshare(libc::CLONE_NEWUTS) };
    println!("unshare(CLONE_NEWUTS) -> {}, {:?}", rc, Errno::result(rc).err());

    let name = CString::new("mybox").unwrap();
    let rc = unsafe { libc::sethostname(name.as_ptr(), 5) };
    println!("sethostname(\"mybox\")  -> {}, {:?}", rc, Errno::result(rc).err());

    let path = CString::new("/etc/shadow").unwrap();
    let fd = unsafe { libc::open(path.as_ptr(), libc::O_RDONLY) };
    println!("open(\"/etc/shadow\")   -> {}, {:?}", fd, Errno::result(fd).err());
    if fd >= 0 {
        unsafe { libc::close(fd) };
    }

    println!("uid = {}", unsafe { libc::getuid() });
}

// ---------------------------------------------------------------------------
// 4. ENOENT for a missing interpreter
// ---------------------------------------------------------------------------

fn demo_enoent_interpreter() {
    println!("\n== ENOENT ==");

    std::fs::write("/tmp/byoc-entry.sh", "#!/no/such/interp\necho hi\n").unwrap();
    let mode = CString::new("/tmp/byoc-entry.sh").unwrap();
    unsafe { libc::chmod(mode.as_ptr(), 0o755) };

    println!(
        "the file exists: {}",
        std::path::Path::new("/tmp/byoc-entry.sh").exists()
    );

    let err = std::process::Command::new("/tmp/byoc-entry.sh")
        .status()
        .unwrap_err();
    println!(
        "execve(\"/tmp/byoc-entry.sh\") -> raw_os_error = {:?} ({})",
        err.raw_os_error(),
        err
    );

    let missing = std::process::Command::new("/bin/definitely-not-here")
        .status()
        .unwrap_err();
    println!(
        "execve(\"/bin/definitely-not-here\") -> raw_os_error = {:?}",
        missing.raw_os_error()
    );
}

// ---------------------------------------------------------------------------
// 5. ESRCH / ECHILD
// ---------------------------------------------------------------------------

fn demo_esrch_echild() {
    println!("\n== ESRCH / ECHILD ==");

    let rc = unsafe { libc::kill(0x3FFF_FFFF, 0) };
    println!("kill(1073741823, 0) -> {}, {:?}", rc, Errno::result(rc).err());

    let mut status: c_int = 0;
    let rc = unsafe { libc::waitpid(-1, &mut status, 0) };
    println!("waitpid(-1) with no children -> {}, {:?}", rc, Errno::result(rc).err());
}

// ---------------------------------------------------------------------------
// 6. EINTR
// ---------------------------------------------------------------------------

extern "C" fn on_alarm(_sig: c_int) {}

fn install_alarm_handler(restart: bool) {
    use nix::sys::signal::{sigaction, SaFlags, SigAction, SigHandler, SigSet, Signal};

    let flags = if restart { SaFlags::SA_RESTART } else { SaFlags::empty() };
    let action = SigAction::new(SigHandler::Handler(on_alarm), flags, SigSet::empty());

    // SAFETY: on_alarm does nothing at all, so it is trivially async-signal-safe.
    unsafe { sigaction(Signal::SIGALRM, &action).unwrap() };
}

fn make_pipe() -> (c_int, c_int) {
    let mut fds = [0 as c_int; 2];
    let rc = unsafe { libc::pipe(fds.as_mut_ptr()) };
    assert_eq!(rc, 0);
    (fds[0], fds[1])
}

fn demo_eintr_read() {
    println!("\n== EINTR: read without SA_RESTART ==");
    install_alarm_handler(false);
    let (r, w) = make_pipe();

    unsafe { libc::alarm(1) };
    let mut byte = [0u8; 1];
    let rc = unsafe { libc::read(r, byte.as_mut_ptr().cast(), 1) };
    println!("read() -> {}, {:?}", rc, Errno::result(rc).err());

    unsafe {
        libc::close(r);
        libc::close(w);
    }
}

fn demo_eintr_poll_with_sa_restart() {
    println!("\n== EINTR: poll WITH SA_RESTART ==");
    install_alarm_handler(true);
    let (r, w) = make_pipe();

    let mut pfd = libc::pollfd { fd: r, events: libc::POLLIN, revents: 0 };
    unsafe { libc::alarm(1) };
    let rc = unsafe { libc::poll(&mut pfd, 1, -1) };
    println!("poll(-1) -> {}, {:?}", rc, Errno::result(rc).err());

    unsafe {
        libc::close(r);
        libc::close(w);
    }
}

fn demo_eintr_read_with_sa_restart() {
    println!("\n== EINTR: read WITH SA_RESTART ==");
    install_alarm_handler(true);
    let (r, w) = make_pipe();

    // A second thread writes after the alarm has already fired, so if the kernel
    // restarts the read we still terminate.
    std::thread::spawn(move || {
        std::thread::sleep(std::time::Duration::from_secs(2));
        unsafe { libc::write(w, b"x".as_ptr().cast(), 1) };
    });

    unsafe { libc::alarm(1) };
    let mut byte = [0u8; 1];
    let rc = unsafe { libc::read(r, byte.as_mut_ptr().cast(), 1) };
    println!("read() -> {}, {:?}", rc, Errno::result(rc).err());

    unsafe { libc::close(r) };
}

fn demo_eintr_retry_helper() {
    println!("\n== EINTR: retry helper ==");
    install_alarm_handler(false);
    let (r, w) = make_pipe();

    std::thread::spawn(move || {
        std::thread::sleep(std::time::Duration::from_secs(2));
        unsafe { libc::write(w, b"x".as_ptr().cast(), 1) };
    });

    let attempts = std::cell::Cell::new(0);
    unsafe { libc::alarm(1) };
    let mut byte = [0u8; 1];
    let out = retry_on_eintr(|| {
        attempts.set(attempts.get() + 1);
        let rc = unsafe { libc::read(r, byte.as_mut_ptr().cast(), 1) };
        Errno::result(rc)
    });
    println!("retry_on_eintr(read) -> {:?} after {} attempts", out, attempts.get());

    unsafe { libc::close(r) };
}

// ---------------------------------------------------------------------------
// 7. contextual errors
// ---------------------------------------------------------------------------

fn enter_uts_namespace() -> Result<(), syscall::SyscallError> {
    let rc = unsafe { libc::unshare(libc::CLONE_NEWUTS) };
    Errno::result(rc).context_arg("unshare", "CLONE_NEWUTS")?;
    Ok(())
}

fn demo_error_type() {
    println!("\n== contextual errors ==");
    match enter_uts_namespace() {
        Ok(()) => println!("entered a UTS namespace"),
        Err(e) => {
            println!("bare errno:  {}", e.errno);
            println!("with context: {}", e);
            println!("debug:        {:?}", e);
            let src: Option<&dyn std::error::Error> = std::error::Error::source(&e);
            println!("source:       {:?}", src.map(|s| s.to_string()));
        }
    }
}

fn main() {
    demo_stale_errno();
    demo_wrappers();
    demo_eperm_eacces();
    demo_enoent_interpreter();
    demo_esrch_echild();
    demo_eintr_read();
    demo_eintr_poll_with_sa_restart();
    demo_eintr_read_with_sa_restart();
    demo_eintr_retry_helper();
    demo_error_type();
}
