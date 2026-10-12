use std::ffi::{c_char, CStr, CString, OsString};
use std::os::unix::ffi::{OsStrExt, OsStringExt};
use std::path::Path;

fn hostname_libc() -> Option<OsString> {
    let mut buf = [0 as c_char; 256];

    // SAFETY: `buf` is a live, writable array of 256 `c_char` that outlives the
    // call. We hand the kernel `len - 1`, so the last byte stays the zero we
    // initialised it to and the buffer is NUL-terminated even in the worst case.
    let rc = unsafe { libc::gethostname(buf.as_mut_ptr(), buf.len() - 1) };
    if rc == -1 {
        return None;
    }

    // SAFETY: the call returned 0, so the kernel wrote a NUL-terminated string
    // into `buf`, and byte 255 is a NUL we placed there ourselves, so the scan
    // cannot run past the end of the array. `buf` outlives `cstr`.
    let cstr = unsafe { CStr::from_ptr(buf.as_ptr()) };

    Some(OsString::from_vec(cstr.to_bytes().to_vec()))
}

fn path_to_cstring(p: &Path) -> Result<CString, std::ffi::NulError> {
    CString::new(p.as_os_str().as_bytes())
}

fn main() {
    println!("libc: {:?}", hostname_libc());
    println!("nix : {:?}", nix::unistd::gethostname());
    println!("path: {:?}", path_to_cstring(Path::new("/tmp/mybox/rootfs")));
    println!("nul : {:?}", path_to_cstring(Path::new("ok")).is_ok());

    let bytes = b"caf\xe9\0rest";
    // SAFETY: `bytes` is a 'static array containing a NUL at index 4.
    let c = unsafe { CStr::from_ptr(bytes.as_ptr() as *const c_char) };
    println!("to_str        = {:?}", c.to_str());
    println!("to_string_lossy = {:?}", c.to_string_lossy());
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn libc_and_nix_agree() {
        assert_eq!(hostname_libc().unwrap(), nix::unistd::gethostname().unwrap());
    }

    #[test]
    fn interior_nul_is_rejected() {
        assert!(CString::new("my\0box").is_err());
    }

    #[test]
    fn non_utf8_paths_survive() {
        use std::ffi::OsStr;
        let p = Path::new(OsStr::from_bytes(b"/rootfs/\xff"));
        assert!(p.to_str().is_none());
        assert_eq!(path_to_cstring(p).unwrap().as_bytes(), b"/rootfs/\xff");
    }
}
