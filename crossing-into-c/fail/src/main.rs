fn main() {
    let _f: fn(&std::ffi::OsStr) -> nix::Result<()> = nix::unistd::sethostname;
    let _g: fn() -> nix::Result<std::ffi::OsString> = nix::unistd::gethostname;
    println!("ok");
}
