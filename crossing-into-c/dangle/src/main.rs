use std::ffi::{c_char, CString};

fn build_argv(args: &[&str]) -> Vec<*const c_char> {
    let mut v: Vec<*const c_char> = args
        .iter()
        .map(|s| {
            let owned = CString::new(*s).unwrap();
            owned.as_ptr()
        })
        .collect();
    v.push(std::ptr::null());
    v
}

fn main() {
    println!("{:?}", build_argv(&["/bin/sh", "-c", "echo hi"]));
}
