use std::ffi::{c_char, c_int};

extern "C" {
    // deliberately wrong: the real second parameter is size_t (64-bit),
    // not c_int (32-bit). nothing here checks that.
    fn gethostname(name: *mut c_char, len: c_int) -> c_int;
}

#[no_mangle]
pub extern "C" fn byoc_add(a: c_int, b: c_int) -> c_int {
    a + b
}

fn main() {
    let mut buf = [0 as c_char; 64];
    // SAFETY: demonstration only.
    let rc = unsafe { gethostname(buf.as_mut_ptr(), 63) };
    println!("rc={rc} add={}", byoc_add(1, 2));
}
