use std::ffi::c_char;
// compiles only if c_char == i8
const _: c_char = -1i8;
fn main(){}
