use std::ffi::{c_char, c_int, CStr, CString};
use std::mem::{align_of, offset_of, size_of};

extern "C" {
    fn gethostname(name: *mut c_char, len: libc::size_t) -> c_int;
}

#[allow(dead_code)]
struct RustLayout {
    a: u8,
    b: u64,
    c: u8,
}

#[repr(C)]
#[allow(dead_code)]
struct CLayout {
    a: u8,
    b: u64,
    c: u8,
}

#[no_mangle]
pub extern "C" fn byoc_add(a: c_int, b: c_int) -> c_int {
    a + b
}

fn hostname_raw() -> Option<String> {
    let mut buf = [0 as c_char; 256];

    // SAFETY: `buf` is a live, writable array of 256 c_char that outlives the
    // call. We pass len - 1, leaving the final byte as the zero we initialised
    // it to, so the buffer is NUL-terminated even if the kernel fills every
    // byte it was offered.
    let rc = unsafe { gethostname(buf.as_mut_ptr(), buf.len() - 1) };

    if rc == -1 {
        return None;
    }

    // SAFETY: the call returned 0, so the kernel wrote a NUL-terminated string
    // into `buf`; and byte 255 is a NUL we placed there ourselves, so the scan
    // for a terminator cannot run off the end. `buf` is alive for the whole of
    // this function body, which is the only place `cstr` is used.
    let cstr = unsafe { CStr::from_ptr(buf.as_ptr()) };

    Some(cstr.to_string_lossy().into_owned())
}

fn main() {
    println!("target        = {}", std::env::consts::ARCH);
    println!("c_char        = {}", std::any::type_name::<c_char>());
    println!("c_int         = {}", std::any::type_name::<c_int>());
    println!("c_long        = {}", std::any::type_name::<libc::c_long>());
    println!("size_t        = {}", std::any::type_name::<libc::size_t>());
    println!("ssize_t       = {}", std::any::type_name::<libc::ssize_t>());
    println!("pid_t         = {}", std::any::type_name::<libc::pid_t>());
    println!("mode_t        = {}", std::any::type_name::<libc::mode_t>());
    println!();

    println!(
        "RustLayout  size={} align={} offsets a={} b={} c={}",
        size_of::<RustLayout>(),
        align_of::<RustLayout>(),
        offset_of!(RustLayout, a),
        offset_of!(RustLayout, b),
        offset_of!(RustLayout, c),
    );
    println!(
        "CLayout     size={} align={} offsets a={} b={} c={}",
        size_of::<CLayout>(),
        align_of::<CLayout>(),
        offset_of!(CLayout, a),
        offset_of!(CLayout, b),
        offset_of!(CLayout, c),
    );
    println!();

    println!("byoc_add(2, 3)             = {}", byoc_add(2, 3));
    println!("hostname_raw()             = {:?}", hostname_raw());
    println!(
        "nix::unistd::gethostname() = {:?}",
        nix::unistd::gethostname().unwrap()
    );
    println!();

    let owned = CString::new("mybox").unwrap();
    println!("as_bytes()          = {:?}", owned.as_bytes());
    println!("as_bytes_with_nul() = {:?}", owned.as_bytes_with_nul());
    println!("interior NUL        = {:?}", CString::new("my\0box"));
    println!();

    use std::ffi::OsStr;
    use std::os::unix::ffi::OsStrExt;
    use std::path::Path;

    let p = Path::new("/tmp/mybox/rootfs");
    println!(
        "path -> CString     = {:?}",
        CString::new(p.as_os_str().as_bytes()).unwrap()
    );

    let weird = Path::new(OsStr::from_bytes(b"/tmp/roo\xfftfs"));
    println!("weird.to_str()      = {:?}", weird.to_str());
    println!(
        "weird -> CString ok = {:?}",
        CString::new(weird.as_os_str().as_bytes()).is_ok()
    );
}
