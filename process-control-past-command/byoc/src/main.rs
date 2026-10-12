use byoc::uts::run_in_uts_namespace;

fn main() {
    let host_before = nix::unistd::gethostname().expect("gethostname");

    match run_in_uts_namespace("byoc", &["/bin/hostname"]) {
        Ok(c) => {
            println!("child pid       : {}", c.pid);
            println!("child status    : {:?}", c.status);
            println!("hostname inside : {}", c.hostname_inside);
            println!("hostname outside: {}", host_before.to_string_lossy());
        }
        Err(e) => {
            eprintln!("byoc: {e:?}");
            if let Some(help) = e.advice() {
                eprintln!("\n{help}");
            }
            std::process::exit(1);
        }
    }
}
